"""Read-only views of the native deterministic CST (garns.cst.v2).

These helpers expose authored nodes. They neither execute expressions nor build
an old-parser compatibility AST. Values and frontend adapters keep their owners.
"""
from dataclasses import dataclass
from collections.abc import Mapping


class CSTError(ValueError):
    def __init__(self, message, syntax):
        super().__init__(message)
        self.syntax = syntax


def children(node, kind=None):
    return [item for item in node.get('children', ()) if 'node' in item and
            (kind is None or item['node'] == kind)]


def tokens(node):
    if 'token' in node:
        return [node['text']]
    return [text for item in node.get('children', ()) for text in tokens(item)]


def name(node):
    """Name spelling, preserving case; also accepts the soft-keyword atom."""
    values = tokens(node)
    return values[0] if values else ''


_CHAINS = {'boolean_sequence': 'boolean_tail', 'argument_boolean': 'argument_boolean_tail'}


def boolean_chain(node):
    """Return raw operands and operator texts, or None for a non-chain node.

    This flattens only the grammar's right-recursive tail. It does not choose
    precedence, evaluate operands, or enter an exists WHERE operand.
    """
    if node.get('node') not in _CHAINS:
        return None
    operands, operators = [], []
    current = node
    while True:
        parts = children(current)
        if len(parts) != 2 or parts[1]['node'] != _CHAINS[current['node']]:
            raise CSTError('malformed Boolean syntax chain', current)
        operands.append(parts[0])
        tail = children(parts[1])
        if not tail:
            return tuple(operands), tuple(operators)
        if len(tail) != 2 or tail[0]['node'] != 'boolean_operator' or tail[1]['node'] not in {*_CHAINS, 'exists_expr', 'argument_exists'}:
            raise CSTError('malformed Boolean syntax tail', parts[1])
        operator = name(tail[0])
        if operator not in {'and', 'or', 'implies'}:
            raise CSTError('unknown Boolean syntax operator', tail[0])
        operators.append(operator)
        current = tail[1]
        if current['node'] not in _CHAINS:
            operands.append(current)
            return tuple(operands), tuple(operators)


def scalar(node):
    """Expose a sole operand without constructing or mutating syntax.

    Named argument labels remain available on their original argument node;
    scalar(argument) denotes its RHS, as in a positional argument.
    """
    while isinstance(node, Mapping) and 'node' in node:
        chain = boolean_chain(node)
        if chain is not None and not chain[1]:
            node = chain[0][0]
            continue
        parts = children(node)
        if node['node'] == 'argument' and parts:
            node = parts[-1]
            continue
        if node['node'] in {'type_ref', 'type_expr', 'argument_type_expr'} and len(parts) == 1:
            node = parts[0]
            continue
        return node
    return node


unwrap = scalar


@dataclass(frozen=True)
class ReferenceStep:
    kind: str
    syntax: dict
    name: str | None = None
    arguments: tuple = ()
    expression: dict | None = None
    fields: tuple = ()


@dataclass(frozen=True)
class ReferenceSpine:
    syntax: dict
    root: dict
    name: str | None
    steps: tuple

    @property
    def head_name(self):
        return self.name


@dataclass(frozen=True)
class CallArgument:
    name: str | None
    value: dict
    syntax: dict

    @property
    def expression(self):
        return self.value


def _step(syntax):
    parts = children(syntax)
    texts = [item['text'] for item in syntax.get('children', ()) if 'token' in item]
    arguments = next((part for part in parts if part['node'] == 'type_arguments'), None)
    if arguments is not None:
        return ReferenceStep('application', syntax, arguments=tuple(children(arguments)))
    if texts[:1] == ['.'] and len(parts) == 1 and parts[0]['node'] == 'name':
        return ReferenceStep('member', syntax, name=name(parts[0]))
    if texts[:1] == ['(']:
        return ReferenceStep('call', syntax, arguments=tuple(parts))
    if texts[:1] == ['['] and len(parts) == 1:
        return ReferenceStep('index', syntax, expression=parts[0])
    if texts[:1] == ['without']:
        names = next((part for part in parts if part['node'] == 'name_list'), None)
        return ReferenceStep('without', syntax,
                             fields=tuple(name(part) for part in children(names or {})))
    raise CSTError('unknown reference suffix', syntax)


def reference_spine(node):
    original = node
    node = scalar(node)
    kind = node.get('node')
    if kind in {'name', 'identifier'}:
        return ReferenceSpine(original, node, name(node), ())
    if kind not in {'path', 'postfix'}:
        return None
    parts = children(node)
    if not parts:
        raise CSTError('missing reference receiver', node)
    root = parts[0]
    steps = []
    for part in parts[1:]:
        if part['node'] != 'postfix_part':
            raise CSTError('unexpected reference syntax child', part)
        steps.append(_step(part))
    return ReferenceSpine(original, root, name(root) if root['node'] == 'name' else None, tuple(steps))


def reference_steps(node):
    view = reference_spine(node)
    return view.steps if view is not None else None


def static_names(node):
    """Return a plain dotted name path; applications/calls/indices stay distinct."""
    view = reference_spine(node)
    if view is None or view.name is None or any(step.kind != 'member' for step in view.steps):
        return None
    return (view.name, *(step.name for step in view.steps))


reference_names = static_names


def call_arguments(value):
    """Describe call arguments without losing their labels or authored nodes."""
    arguments = value.arguments if isinstance(value, ReferenceStep) else tuple(children(value, 'argument'))
    result = []
    for argument in arguments:
        parts = children(argument)
        if argument.get('node') != 'argument' or not parts:
            raise CSTError('invalid call argument', argument)
        named = len(parts) == 2 and parts[0]['node'] == 'name'
        result.append(CallArgument(name(parts[0]) if named else None, parts[-1], argument))
    return tuple(result)


def after_token(node, spelling):
    found = False
    for item in node.get('children', ()):
        if found and 'node' in item:
            return item
        if item.get('text') == spelling:
            found = True
    return None


def declared_syntax(node):
    return after_token(node, ':') or after_token(node, '=')


def parameter_constraint(node):
    return after_token(node, ':')


def parameter_default(node):
    return after_token(node, '=')


def parameter_kind(node):
    tagged = next(iter(children(node, 'parameter_kind')), None)
    if tagged is not None:
        return name(tagged)
    if any(item.get('text') == 'module' for item in node.get('children', ())):
        return 'module_family' if children(node, 'template_parameters') else 'module'
    return None


def binding_parts(node):
    parts = children(node)
    if node.get('node') not in {'binding', 'query_map_binding'} or len(parts) != 2:
        return None
    head, value = parts
    if head['node'] != 'binding_head' or len(children(head)) != 1:
        raise CSTError('invalid binding head', head)
    return children(head)[0], value


_BODIES = {'module_body', 'record_body', 'resource_body', 'operation_body', 'read_body'}
_EXTENTS = {'record_extent', 'conformed_record_extent', 'resource_extent', 'conformed_resource_extent'}


def declaration_body(node):
    """Return the native owning body, descending only explicit extent roles."""
    if node.get('node') in _BODIES:
        return node
    for part in children(node):
        if part['node'] in _BODIES:
            return part
        if part['node'] in _EXTENTS:
            body = declaration_body(part)
            if body is not part:
                return body
    return node


body = declaration_body


def body_items(node):
    body = declaration_body(node)
    raw = body.get('children', ())
    opening = next((i for i, item in enumerate(raw) if item.get('text') == '{'), None)
    if opening is None:
        return children(body)
    closing = next((i for i in range(len(raw)-1, opening, -1) if raw[i].get('text') == '}'), len(raw))
    return [item for item in raw[opening+1:closing] if 'node' in item]


def application_target(node):
    """Describe a single named application head, without accepting qualification."""
    view = reference_spine(node)
    if view is None or view.name is None:
        return None
    if not view.steps:
        return view.name, ()
    if len(view.steps) == 1 and view.steps[0].kind == 'application':
        return view.name, view.steps[0].arguments
    return None

