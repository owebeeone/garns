"""Read-only views of the native deterministic CST (garns.cst.v3).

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


_CHAINS = {'boolean_sequence', 'argument_boolean'}


def boolean_chain(node):
    """Return native flat operands/operators, preserving wide EXISTS ownership.

    The grammar inlines recursive tails at construction. This view does not fold
    precedence, execute operands, or descend an EXISTS WHERE expression.
    """
    if node.get('node') not in _CHAINS:
        return None
    parts = children(node)
    if not parts or len(parts) % 2 != 1:
        raise CSTError('malformed Boolean syntax chain', node)
    operands, operators = [], []
    for index, part in enumerate(parts):
        if index % 2 == 0:
            operands.append(part)
            continue
        if part['node'] != 'boolean_operator' or name(part) not in {'and', 'or', 'implies'}:
            raise CSTError('malformed Boolean syntax operator', part)
        operators.append(name(part))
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
    arguments = next((part for part in parts if part['node'] == 'bracket_arguments'), None)
    if arguments is not None:
        return ReferenceStep('bracket', syntax, arguments=tuple(children(arguments)))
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
        if part['node'] == 'pack_index':
            # `Pattern...[I]`: the index expression is the only node child.
            index = children(part)
            if len(index) != 1:
                raise CSTError('malformed pack index', part)
            steps.append(ReferenceStep('pack_index', part, expression=index[0]))
            continue
        if part['node'] != 'postfix_part':
            raise CSTError('unexpected reference syntax child', part)
        steps.append(_step(part))
    return ReferenceSpine(original, root, name(root) if root['node'] == 'name' else None, tuple(steps))


def reference_steps(node):
    view = reference_spine(node)
    return view.steps if view is not None else None


def static_names(node):
    """Return a plain dotted name path; applications/calls/indices stay distinct."""
    if node.get('node') == 'callable_path':
        # This dedicated grammar role starts with a NAME token, then . name
        # pairs; it does not use the generalized reference suffix production.
        parts = node.get('children', ())
        if not parts or parts[0].get('token') != 'NAME' or len(parts) % 2 != 1:
            return None
        result = [parts[0]['text']]
        for index in range(1, len(parts), 2):
            if parts[index].get('text') != '.' or parts[index+1].get('node') != 'name':
                return None
            result.append(name(parts[index+1]))
        return tuple(result)
    view = reference_spine(node)
    if view is None or view.name is None or any(step.kind != 'member' for step in view.steps):
        return None
    return (view.name, *(step.name for step in view.steps))


reference_names = static_names


def require_static_names(node):
    """Admit a static-only name slot without discarding reference suffixes."""
    names = static_names(node) if isinstance(node, Mapping) else None
    if names is None:
        raise CSTError('requires a plain dotted name path', node or {})
    return names


_STATIC_PATH_OWNERS = {
    'name_alias_decl', 'shared_inherit', 'context_use', 'module_requirement',
    'adopt_property', 'depends_clause', 'path_list', 'binding_head',
    'world_property', 'build_property', 'deployment_property', 'deployment_decl',
    'specialization_decl', 'primitive_property', 'format_property', 'field_modifier',
    'rule_decl', 'host_requirement', 'input_section', 'derived_decl',
    'placement', 'placement_path', 'publication', 'projection_decl', 'replica_decl',
    'copy_property', 'backend_decl', 'representation_default', 'representation_overlay',
    'renamer_decl', 'coordination_decl', 'coordination_property', 'queue_transition',
}


def static_path_uses(root):
    """Yield authored paths in static declaration, label and metadata roles.

    Expression/type reference spines are intentionally not traversed as static
    uses merely because their node is named path. Wildcards on placement_path
    are sibling tokens, outside the actual path admitted here.
    """
    pending = [root]
    while pending:
        node = pending.pop()
        kind = node.get('node')
        labelled_projection = kind == 'projection_item' and any(
            child.get('text') == '=' for child in node.get('children', ()))
        if kind in _STATIC_PATH_OWNERS or labelled_projection:
            for path in children(node, 'path'):
                yield path, kind.replace('_', ' ')
        pending.extend(reversed(children(node)))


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
    if len(view.steps) == 1 and view.steps[0].kind == 'bracket':
        return view.name, view.steps[0].arguments
    return None



def declaration_clause(node, kind):
    """Find one owning header/body clause, excluding nested declarations."""
    for part in children(node):
        if part['node'] == kind:
            return part
        if part['node'] in _EXTENTS:
            found = declaration_clause(part, kind)
            if found is not None:
                return found
    owned = declaration_body(node)
    if owned is not node:
        return next(iter(children(owned, kind)), None)
    return None


def conformance_types(node):
    """Owning header/body conformance references, without nested declarations."""
    result = []
    def header(part):
        raw = part.get('children', ())
        for index, item in enumerate(raw):
            if item.get('text') == 'conforms':
                target = next((child for child in raw[index+1:] if 'node' in child), None)
                if target is not None:
                    result.append(target)
            elif item.get('node') in _EXTENTS:
                header(item)
    header(node)
    for item in body_items(node):
        if item.get('node') == 'conformance':
            target = next(iter(children(item, 'type_ref')), None)
            if target is not None:
                result.append(target)
    return tuple(result)
