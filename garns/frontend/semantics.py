"""Reference-bearing CST traversal. Unknown/dependent constructs are explicit diagnostics/obligations."""
import json

from .model import (CALLABLE_KINDS, DEFINITIONS, TYPE_KINDS, Ref, Scope, Symbol, children,
                    first, spelling, tokens)
from .templates import canonical, compatible, resolve_type, reference_head
from .conditions import GUARDS
from ..cst import scalar, boolean_chain, reference_spine, binding_parts, declared_syntax, declaration_body, conformance_types

TYPE_NODES = {'type_ref', 'type_union', 'type_atom', 'prefix_optional', 'optional_generic',
              'argument_optional', 'structural_type', 'null_type', 'external_resource_type'}


def local(scope, name, node, alias=None, declared_type=None):
    owner = scope.owner
    symbol = Symbol(name, 'local', node, owner.file, scope, alias=alias,
                    declared_type=declared_type)
    scope.names[name] = Ref(symbol)
    return Ref(symbol)


def value(r, ref, scope, node):
    if ref is None:
        return None
    if ref.symbol.kind in {'field', 'local', 'member', 'method', 'host', 'derived', 'value'}:
        return r.value_type(ref, scope, node)
    return ref


def enum_expected(r, expected, scope, node):
    expected = value(r, expected, scope, node)
    if not expected:
        return None
    expected = canonical(r, expected)
    if expected.symbol.kind == 'type_expression':
        enums = [canonical(r, x) for x in expected.args]
        enums = [x for x in enums if x.symbol.kind == 'enum']
        return enums[0] if len(enums) == 1 else None
    return expected if expected.symbol.kind == 'enum' else None


def field_bindings(r, node, target, scope, env):
    for binding in children(node, 'binding'):
        path, rhs = binding_parts(binding)
        parts = r.static_path(path, scope, 'binding label')
        member = target
        if not member:
            # Object-value field labels introduce names; only their RHSs are references.
            expression(r, rhs, scope, env)
            continue
        for part in parts:
            member = r.member(member, part, scope, path)
        expression(r, rhs, scope, env, expected=member)
    return target


def expression(r, node, scope, env, expected=None):
    result = _expression(r, node, scope, env, expected)
    observer = getattr(r, "graph_observer", None)
    if observer:
        observer("expression", node, result, scope, env)
    if getattr(r, 'references', None):
        r.references.expression(result, scope, node)
    if r.dependency_captures and result:
        from .collections import observe
        observe(r, result, scope, node)
    return result


def _expression(r, node, scope, env, expected=None):
    unwrapped = scalar(node)
    if unwrapped is not node:
        return expression(r, unwrapped, scope, env, expected)
    kind = node.get('node')
    parts = children(node)
    chain = boolean_chain(node)
    if chain is not None:
        # Runtime type analysis visits every operand; constant short-circuit
        # execution remains owned by the shared evaluator.
        for operand in chain[0]:
            expression(r, operand, scope, env)
        return r.builtins.names['Boolean']
    if kind in {'supports_expr', 'evaluate_expr'}:
        from .concepts import evaluate
        evaluate(r, node, scope, env)
        return r.builtins.names['Boolean']
    if kind == 'validation_input':
        current = scope
        while current:
            if '$' in current.names:
                return current.names['$']
            current = current.parent
        r.error('E_VALIDATION_INPUT', '$ is only available in a type or intent validation expression', node, scope)
    if kind == 'identifier':
        identifier = tokens(node)[0]
        enum = enum_expected(r, expected, scope, node)
        if enum and enum.symbol.members and identifier in enum.symbol.members.names:
            return r.member(enum, identifier, scope, node)
        return r.lookup(identifier, scope, env, node)
    if kind in {'number', 'true', 'false', 'string'}:
        return r.builtins.names[{'number': 'Integer', 'true': 'Boolean', 'false': 'Boolean',
                                'string': 'Text'}[kind]]
    if kind == 'null':
        return Ref(Symbol('null', 'null', node, scope.owner.file, scope))
    if kind in TYPE_NODES:
        return resolve_type(r, node, scope, env, 'type')
    if kind == 'callable_path':
        return r.resolve_path(r.static_path(node, scope), scope, env, node)
    if kind in {'path', 'postfix', 'name'}:
        view = reference_spine(node)
        def observe_step(current, syntax):
            # Reference spines are flat syntax, but each receiver is still a
            # semantic use. Preserve context and dependency evidence formerly
            # recorded while recursively visiting receiver expressions.
            observer = getattr(r, 'graph_observer', None)
            if observer:
                observer('expression', syntax, current, scope, env)
            if getattr(r, 'references', None):
                r.references.expression(current, scope, syntax)
            if r.dependency_captures and current:
                from .collections import observe
                observe(r, current, scope, syntax)
        if view.name is None:
            ref = expression(r, view.root, scope, env, expected)
        else:
            enum = enum_expected(r, expected, scope, node)
            if enum and enum.symbol.members and view.name in enum.symbol.members.names:
                ref = r.member(enum, view.name, scope, view.root)
            else:
                ref = reference_head(r, view.name, scope, env, view.root,
                    bracketed=bool(view.steps and view.steps[0].kind == 'bracket'))
            observe_step(ref, view.root)
        from .templates import apply, is_template_family
        for step in view.steps:
            if step.kind == 'member':
                ref = r.member(ref, step.name, scope, step.syntax)
            elif step.kind == 'bracket':
                receiver = r.dereference(ref, scope, step.syntax)
                if is_template_family(r, ref, scope, step.syntax):
                    ref = apply(r, ref, list(step.arguments), step.syntax, scope, env,
                                list(step.arguments), application_node=node)
                else:
                    if len(step.arguments) != 1:
                        r.error('E_ARITY', 'indexing expects exactly one index', step.syntax, scope)
                    index_type = expression(r, step.arguments[0], scope, env)
                    if receiver.symbol.kind != 'catalogue' and index_type is not None and not compatible(r,
                            value(r, index_type, scope, step.syntax), r.builtins.names['Integer'],
                            scope, step.syntax):
                        r.error('E_INDEX_TYPE', 'index must have Integer type', step.syntax, scope,
                                dependent=ref.substituted | receiver.substituted | index_type.substituted)
                    element = element_type(r, ref, scope, step.syntax)
                    if element is None:
                        r.error('E_INDEX_TYPE', 'index target has no resolved element type',
                                step.syntax, scope, [ref])
                    ref = Ref(Symbol('<index>', 'value', step.syntax, r.scope_file(scope),
                                     scope, alias=element), substituted=ref.substituted | receiver.substituted |
                              element.substituted | (index_type.substituted if index_type else frozenset()))
            elif step.kind == 'call':
                call_arguments(r, ref, list(step.arguments), scope, env)
                if getattr(r, 'references', None):
                    r.references.called(ref, scope, step.syntax)
                ref = call_result(r, ref, scope, env, step.syntax)
            elif step.kind == 'index':
                expression(r, step.expression, scope, env)
                element = element_type(r, ref, scope, step.syntax)
                if element is None:
                    r.error('E_INDEX_TYPE', 'index target has no resolved element type',
                            step.syntax, scope, [ref])
                ref = element
            elif step.kind == 'without':
                for field in step.fields:
                    r.member(ref, field, scope, step.syntax)
            else:
                r.error('E_UNSUPPORTED_REFERENCE_CONTEXT',
                        'reference semantics not implemented for '+step.kind, step.syntax, scope)
            observe_step(ref, step.syntax)
        return ref
    if kind in {'postfix', 'expr_call'}:
        ref = expression(r, parts[0], scope, env)
        if kind == 'expr_call':
            call_arguments(r, ref, parts[1:], scope, env)
            if getattr(r, 'references', None):
                r.references.called(ref, scope, node)
            return call_result(r, ref, scope, env, node)
        for part in parts[1:]:
            mark = part['children'][0].get('text')
            if mark == '.':
                ref = r.member(ref, spelling(part), scope, part)
            elif mark == '[':
                for child in children(part):
                    expression(r, child, scope, env)
                element = element_type(r, ref, scope, part)
                if not element:
                    r.error('E_INDEX_TYPE', 'index target has no resolved element type', part,
                            scope, [ref])
                ref = element
            elif mark == '(':
                call_arguments(r, ref, children(part), scope, env)
                if getattr(r, 'references', None):
                    r.references.called(ref, scope, part)
                ref = call_result(r, ref, scope, env, part)
        return ref
    if kind == 'argument':
        return expression(r, parts[-1], scope, env, expected)
    if kind == 'comparison':
        left = expression(r, parts[0], scope, env)
        for right in parts[1:]:
            expression(r, right, scope, env, expected=left)
        return r.builtins.names['Boolean']
    if kind == 'conditional':
        expression(r, parts[0], scope, env)
        for child in parts[1:]:
            expression(r, child, scope, env, expected)
        return expression(r, parts[1], scope, env, expected) if len(parts) > 1 else None
    if kind in {'exists_expr', 'every_expr'}:
        inner = Scope(scope, scope.owner)
        binder = spelling(node)
        if kind == 'exists_expr':
            target = expression(r, first(node, 'path'), scope, env)
        else:
            iterable = parts[1]
            target = element_type(r, expression(r, iterable, scope, env), scope, iterable)
        if target:
            local(inner, binder, node, target)
        else:
            r.error('E_BINDER_TYPE', 'cannot determine iteration binding '+binder, node, scope)
        expression(r, parts[-1], inner, env)
        return r.builtins.names['Boolean']
    if kind in {'selector_expr', 'keyed_selector'}:
        ref = expression(r, parts[0], scope, env)
        for child in parts[1:]:
            if child['node'] == 'binding':
                field_bindings(r, {'children': [child]}, ref, scope, env)
            elif child['node'] == 'postfix_part':
                ref = r.member(ref, spelling(child), scope, child)
            else:
                expression(r, child, scope, env)
        return ref
    if kind == 'object_literal':
        target = value(r, expected, scope, node)
        if target:
            target = canonical(r, target)
            if target.symbol.kind not in {'record', 'value_type', 'context', 'signature',
                                           'target', 'parameter', 'dependent'}:
                target = None
        return field_bindings(r, node, target, scope, env)
    if kind in {'list_literal', 'set_literal'}:
        values = [expression(r, n, scope, env, expected) for n in parts]
        symbol = r.builtins.names['list' if kind == 'list_literal' else 'set'].symbol
        collection = Ref(symbol, args=tuple(value(r, item, scope, node) for item in values[:1]))
        return Ref(Symbol('<collection>', 'value', node, r.scope_file(scope), scope,
                          alias=collection))
    if kind in {'query_selection', 'query_clauses', 'query_filtered'}:
        if kind == 'query_clauses' and children(node, 'join_clause'):
            from .collections import query_expression
            return query_expression(r, node, scope, env)[0]
        inner = Scope(scope, scope.owner)
        candidates = [n for n in parts if n['node'] != 'name']
        target = expression(r, candidates[0], inner, env)
        row = element_type(r, target, inner, node) or value(r, target, inner, node)
        if row:
            inner.implicit_row = local(inner, 'row', node, row)
            alias = spelling(node)
            if alias:
                local(inner, alias, node, row)
        for child in candidates[1:]:
            expression(r, child, inner, env)
        projected = [n for n in descendants(node) if n.get('node') == 'projection_item'
                     and '=' in tokens(n)]
        if projected:
            view = Symbol('[projection]', 'projection_row', node, scope.owner.file, scope,
                          alias=target)
            view.members = Scope(scope, view)
            for binding in projected:
                name = '.'.join(r.static_path(first(binding, 'path'), scope, 'projection label'))
                typed = expression(r, children(binding)[-1], inner, env)
                view.members.names[name] = Ref(Symbol(name, 'field', binding,
                    scope.owner.file, view.members, alias=typed))
            return Ref(view)
        return target
    if kind == 'projection_item':
        # With '=', the path introduces a projected output label.
        if '=' in tokens(node):
            return expression(r, parts[-1], scope, env)
        return expression(r, parts[0], scope, env)
    if kind in {'new_effect', 'upsert_effect', 'ensure_effect'}:
        target_node = parts[0]
        target = expression(r, target_node, scope, env)
        from .collections import writable
        writable(r, target, scope, node)
        for child in parts[1:]:
            if child['node'] == 'object_literal':
                field_bindings(r, child, target, scope, env)
            elif child['node'] == 'path_list':
                for path in children(child):
                    member_path(r, target, path, scope)
            else:
                expression(r, child, scope, env)
        return target
    if kind == 'effect' and tokens(node)[:1] == ['emit']:
        event = canonical(r, expression(r, parts[0], scope, env))
        if event.symbol.kind not in {'value_type', 'record', 'parameter', 'dependent'}:
            r.error('E_EVENT_KIND', 'emit needs a declared event value contract', node, scope, [event])
        return field_bindings(r, parts[1], event, scope, env)
    if kind == 'enqueue_effect':
        target = expression(r, parts[0], scope, env)
        target = r.dereference(target, scope, node)
        if target.symbol.kind in {'parameter', 'dependent'}:
            return r.deferred(target, '<enqueue receipt>', node, scope)
        if target.symbol.kind not in {'workflow', 'task'}:
            r.error('E_ENQUEUE_KIND', 'enqueue needs a declared workflow or required task', node, scope, [target])
        payload = callable_scope(r, target).names['input']
        field_bindings(r, parts[1], payload, scope, env)
        from .protocols import protocol_value
        receipt = protocol_value(r, Scope(scope, scope.owner), '<workflow receipt>', node)
        receipt.symbol.flags.add('workflow_receipt')
        return receipt
    if kind == 'once_effect':
        for child in parts:
            expression(r, child, scope, env)
        from .protocols import protocol_receipt
        return protocol_receipt(r, scope, node, 'operation')
    if kind == 'queue_effect':
        target = r.dereference(expression(r, parts[0], scope, env), scope, node)
        if target.symbol.kind != 'coordination':
            r.error('E_QUEUE_EFFECT_KIND', 'queue effect needs coordination', node, scope, [target])
        resource = expression(r, first(target.symbol.node, 'path'),
                              target.symbol.members, target.env)
        field_bindings(r, parts[1], resource, scope, env)
        from .protocols import protocol_receipt
        return protocol_receipt(r, scope, node, 'job')
    if kind == 'result_block':
        result = expression(r, parts[0], scope, env)
        inner = Scope(scope, scope.owner)
        inner.implicit_row = value(r, result, scope, node) or result
        for child in parts[1:]:
            expression(r, child, inner, env)
        return result
    if kind == 'set_effect':
        target = expression(r, parts[0], scope, env)
        from .collections import writable
        writable(r, target, scope, node)
        if parts[0]['node'] == 'expr_list':
            for selected in children(parts[0]):
                writable(r, expression(r, selected, scope, env), scope, selected)
        inner = Scope(scope, scope.owner)
        if target:
            local(inner, 'row', node, value(r, target, scope, node))
        for child in parts[1:]:
            if child['node'] == 'object_literal':
                field_bindings(r, child, value(r, target, scope, node), inner, env)
            else:
                expression(r, child, inner, env, target)
        return target
    if kind == 'replace_effect':
        target = expression(r, parts[0], scope, env)
        from .collections import writable
        writable(r, target, scope, node)
        inner = Scope(scope, scope.owner)
        local(inner, 'row', node, target)
        expression(r, parts[1], inner, env)
        source = expression(r, parts[2], scope, env)
        element = element_type(r, source, scope, node)
        if not element:
            r.error('E_BINDER_TYPE', 'mapped replacement needs a collection', node, scope)
        local(inner, 'item', node, element)
        return field_bindings(r, parts[3], target, inner, env)
    if kind == 'filtered_expr':
        target = expression(r, parts[0], scope, env)
        inner = Scope(scope, scope.owner)
        if target:
            inner.implicit_row = local(inner, 'row', node, target)
        for child in parts[1:]:
            expression(r, child, inner, env)
        return target
    if kind == 'remove_effect':
        target = expression(r, parts[0], scope, env)
        from .collections import writable
        writable(r, target, scope, node)
        if parts[0]['node'] == 'expr_list':
            for selected in children(parts[0]):
                writable(r, expression(r, selected, scope, env), scope, selected)
        inner = Scope(scope, scope.owner)
        if target:
            local(inner, 'row', node, value(r, target, scope, node))
        for child in parts[1:]:
            if child['node'] == 'path' and 'preserving' in tokens(node):
                from .protocols import preserved_receipt
                preserved_receipt(r, target, child, inner, env)
            else:
                expression(r, child, inner, env)
        return target
    if kind in {'effects_block', 'operation_body', 'read_body', 'workflow_complete'}:
        inner = scope if kind == 'effects_block' else Scope(scope, scope.owner)
        if kind == 'read_body':
            selected = [n for n in descendants(node) if n.get('node') == 'query_selection']
            if len(selected) == 1:
                target_node = next(n for n in children(selected[0]) if n['node'] != 'name')
                target = r.attempt(expression, r, target_node, inner, env)
                if target:
                    inner.implicit_row = local(inner, 'row', node, target)
        result = None
        for child in parts:
            result = r.attempt(expression, r, child, inner, env)
        return result
    if kind == 'let_effect':
        bound = expression(r, parts[-1], scope, env)
        name = spelling(node)
        if name in scope.names:
            r.error('E_DUPLICATE_LOCAL', 'duplicate local '+name, node, scope)
        if bound is None:
            r.error('E_INFERENCE', 'local '+name+' has no resolvable value contract', node, scope)
        return local(scope, name, node, value(r, bound, scope, node) or bound)
    if kind == 'for_effect':
        iterable = expression(r, parts[1], scope, env)
        target = element_type(r, iterable, scope, node)
        if not target:
            r.error('E_BINDER_TYPE', 'cannot resolve loop element', node, scope)
        inner = Scope(scope, scope.owner)
        local(inner, spelling(node), node, target)
        return expression(r, parts[-1], inner, env)
    if kind in {'if_effect'}:
        expression(r, parts[0], scope, env)
        for child in parts[1:]:
            expression(r, child, Scope(scope, scope.owner), env)
        return None
    if kind == 'object_effect':
        literal = first(node, 'object_literal')
        bindings = children(literal, 'binding')
        row = next((b for b in bindings if tokens(binding_parts(b)[0]) == ['row']), None)
        target = expression(r, children(row)[-1], scope, env) if row else None
        from .collections import writable
        writable(r, target, scope, node)
        for binding in bindings:
            target_path, rhs = binding_parts(binding)
            label = tokens(target_path)
            rhs = scalar(rhs)
            if label == ['roles'] and tokens(rhs) == ['all_registered']:
                continue
            if label in (['role'], ['roles']) and target:
                roles = children(rhs) if rhs['node'] in {'set_literal', 'list_literal'} else [rhs]
                for role in roles:
                    object_role(r, value(r, target, scope, node) or target, role, scope)
            elif binding is not row:
                expression(r, rhs, scope, env)
        return None
    if kind == 'binding':
        return expression(r, parts[-1], scope, env)
    if kind == 'depends_clause':
        # Assertions are compared against inferred dependencies after read evaluation.
        return None
    if kind == 'patch_effect':
        from .collections import writable
        for child in parts:
            target = expression(r, child, scope, env)
            writable(r, target, scope, node)
        return target
    if kind in {'parameter', 'template_parameters', 'name', 'name_list', 'visibility',
                'declaration_modifier', 'enum_name', 'allocation_mode', 'parameter_kind'}:
        return None
    if kind == 'field_modifier' and tokens(node)[0] == 'repair':
        owner = Ref(expected.symbol.scope.owner, expected.env, expected.instance)
        return field_bindings(r, first(node, 'object_literal'), owner, scope, env)
    if kind == 'field_modifier' and tokens(node)[0] == 'inverse':
        # The inverse clause declares an association-end name; it is not a reference.
        return None
    if kind == 'field_modifier' and tokens(node)[0] == 'deletion':
        policy = tokens(node)[1]
        if policy not in {'cascade', 'restrict', 'detach'}:
            r.error('E_DELETE_POLICY', 'unregistered deletion policy '+policy, node, scope)
        return None
    if kind in {'field_modifier', 'field_block', 'assignment_policy'}:
        result = None
        for child in parts:
            if child['node'] != 'name_list':
                result = expression(r, child, scope, env, expected)
        return result
    if kind == 'operation_section' and tokens(node)[:1] == ['timing']:
        if tokens(first(node, 'path')) != ['before_commit']:
            r.error('E_TIMING_POLICY', 'unregistered operation timing', node, scope)
        return None
    if kind == 'profile_member':
        target = resolve_type(r, first(node, 'type_ref'), scope, env, 'type')
        if target.symbol.kind != 'recipe':
            r.error('E_DERIVATION_KIND', 'derive requires a recipe', node, scope, [target])
        return target
    if kind == 'rule_decl':
        for child in parts:
            if child['node'] == 'path' and 'timing' in tokens(node):
                if tokens(child) != ['before_commit']:
                    r.error('E_TIMING_POLICY', 'unregistered rule timing', child, scope)
            else:
                expression(r, child, scope, env)
        return r.builtins.names['Boolean']
    if kind == 'change_handler':
        for event in children(first(node, 'event_list'), 'event_spec'):
            names = children(event, 'name')
            if tokens(names[0])[0] not in {'create', 'change', 'delete'}:
                r.lookup(tokens(names[0])[0], scope, env, event)
            for arguments in children(event, 'name_list'):
                for argument in children(arguments, 'name'):
                    r.lookup(tokens(argument)[0], scope, env, argument)
        return expression(r, parts[-1], scope, env)
    if kind == 'input_section':
        input_value = r.lookup('input', scope, env, node)
        for parameter in children(node, 'parameter'):
            parameter_ref = declare_parameter(r, parameter, scope, env)
            input_value.symbol.members.names[parameter_ref.symbol.name] = parameter_ref
        return None
    if kind in {'query_map', 'query_union'}:
        rows = [expression(r, child, scope, env) for child in parts if child['node'] != 'name']
        rows = [row for row in rows if row]
        union = Ref(Symbol('type_union', 'type_expression', node, scope.owner.file, scope),
                    args=tuple(rows))
        if kind == 'query_map':
            local(scope, 'each', node, union)
        else:
            scope.implicit_row = local(scope, 'row', node, union)
        return union
    if kind in {'negation', 'not_expr', 'plain_and', 'plain_or', 'open_and', 'open_or',
                'implication', 'condition_block', 'authority_section', 'require_section',
                'filter_section', 'rule_decl'}:
        for child in parts:
            expression(r, child, scope, env, expected)
        return r.builtins.names['Boolean']
    # Explicit structural wrappers: their children retain ordinary reference semantics.
    if kind in {'sum', 'product', 'concatenation', 'negate', 'grouped', 'tuple_expr',
                'expr_list', 'filtered_expr', 'result_block', 'projections', 'ordering',
                'ordered_expr', 'paging', 'query_block', 'query_union', 'operation_section', 'enqueue_effect',
                'effect', 'argument', 'patch_effect', 'replace_effect', 'object_effect'}:
        result = None
        for child in parts:
            result = expression(r, child, scope, env, expected)
        return result
    r.error('E_UNSUPPORTED_REFERENCE_CONTEXT', 'reference semantics not implemented for '+str(kind),
            node, scope)


def object_role(r, target, node, scope):
    member = member_path(r, target, node, scope)
    if member.symbol.kind in {'parameter', 'dependent'}:
        return r.deferred(member, '<object role>', node, scope)
    typed = r.value_type(member, scope, node)
    typed = canonical(r, typed) if typed else None
    while typed and typed.symbol.name == 'optional' and len(typed.args) == 1:
        typed = canonical(r, typed.args[0])
    if typed and typed.symbol.kind in {'parameter', 'dependent'}:
        return r.deferred(typed, '<object role>', node, scope)
    if not (typed and typed.symbol.name == 'identity' and len(typed.args) == 1 and
            typed.args[0].symbol.kind == 'target' and 'extern' in typed.args[0].symbol.flags):
        r.error('E_OBJECT_ROLE', 'object registry role needs an external identity reference',
                node, scope, [member])
    return member


def member_path(r, target, node, scope):
    for part in r.static_path(node, scope, 'member path'):
        target = r.member(target, part, scope, node)
    return target


def element_type(r, ref, scope, node):
    ref = value(r, ref, scope, node)
    if not ref:
        return None
    ref = canonical(r, ref)
    if ref.symbol.kind == 'catalogue':
        return Ref(ref.symbol.scope.owner, ref.env, ref.instance)
    if ref.symbol.kind in {'target', 'source', 'view'}:
        return ref
    if ref.symbol.kind in {'parameter', 'dependent'}:
        return r.deferred(ref, '<element>', node, scope)
    if ref.symbol.name in {'list', 'set', 'optional', 'identity'} and ref.args:
        return ref.args[0]
    return None


def call_arguments(r, ref, arguments, scope, env):
    ref = r.dereference(ref, scope, arguments[0] if arguments else ref.symbol.node)
    params = first(ref.symbol.node, 'parameters')
    formals = children(params, 'parameter') if params else []
    checked_probe = r.supports_probe and ref.symbol.kind not in {'builtin_function', 'parameter', 'dependent'}
    expected_types = {}
    if r.supports_probe:
        from dataclasses import replace
        from .concepts import operand_type
        from .creation_arguments import SubstitutionFailure
        from .template_core import bind_formals
        from ..values import EvaluationError
        # A callable's entire signature is needed, even if argument binding or
        # the first actual would reject it. Schedule independent operands too,
        # so a dependent signature lookup cannot hide malformed call syntax.
        signature_ref = replace(ref, env={key: replace(binding,
            substituted=binding.substituted | ref.substituted) for key, binding in ref.env.items()})
        slots = []
        if checked_probe:
            slots.extend(('formal', declared_syntax(formal), formal)
                         for formal in formals)
            if ref.symbol.declared_type is not None:
                slots.append(('return', ref.symbol.declared_type, None))
        slots.extend(('argument', children(argument)[-1] if argument.get('node') == 'argument' else argument, None)
                     for argument in arguments)
        def validate_slot(slot, unused, supplied, index):
            role, syntax, formal = slot
            if role != 'argument':
                typed = r.declaration_type(signature_ref, syntax)
                if formal is not None:
                    expected_types[id(formal)] = typed
                return typed
            try:
                return operand_type(r, syntax, scope, env)
            except EvaluationError as error:
                r.error('E_CONSTANT_'+error.code.value.upper(), error.message,
                        syntax, scope, dependent=error.dependent)
        def recover(error, slot, unused, supplied, index):
            if not r.substitution.can_reject(error.dependent):
                raise error
            return Ref(Symbol('<pending signature>', 'dependent', slot[1],
                       r.scope_file(scope), scope), substituted=error.dependent)
        bind_formals(slots, slots, lambda slot: None, validate_slot, lambda slot: None, lambda: None,
                     failure_types=(SubstitutionFailure,), recover=recover)
    bindings = []
    if checked_probe:
        from .template_core import bind_call_arguments
        def binding_error(message, argument):
            r.error('E_CONSTRAINT', message+' for '+ref.symbol.name,
                    argument or ref.symbol.node, scope, [ref], dependent=ref.substituted)
        bindings = bind_call_arguments(formals, arguments, spelling,
            lambda argument: tokens(first(argument, 'name'))[0] if first(argument, 'name') else None,
            binding_error)
    else:
        bindings = [(argument, formals[index] if index < len(formals) else None)
                    for index, argument in enumerate(arguments)]
    for argument, formal in bindings:
        expected = None
        if formal is not None:
            typed = declared_syntax(formal)
            expected = expected_types[id(formal)] if checked_probe else r.declaration_type(ref, typed)
        actual = expression(r, argument, scope, env, expected)
        if checked_probe and expected is not None and actual is not None and not compatible(
                r, value(r, actual, scope, argument), expected, scope, argument):
            r.error('E_CONSTRAINT', 'call argument has incompatible type for '+ref.symbol.name,
                    argument, scope, [ref, expected, actual],
                    dependent=ref.substituted | actual.substituted | expected.substituted)


def call_result(r, ref, scope, env, node):
    ref = r.dereference(ref, scope, node)
    if r.supports_probe and r.condition_observer is not None:
        r.condition_observer('condition_call', node, ref, scope, env)
    observer = getattr(r, "graph_observer", None)
    if observer:
        observer("call", node, ref, scope, env)
    symbol = ref.symbol
    if symbol.kind == 'protocol_function':
        return symbol.alias
    if symbol.kind == 'builtin_function':
        name = 'Boolean' if symbol.name in {'present', 'absent', 'matches'} else (
            'Text' if symbol.name == 'trim' else 'Integer')
        return r.builtins.names[name]
    if symbol.kind == 'dependent':
        return ref
    if symbol.kind in {'signature', 'context'}:
        r.error('E_HOST_CONSTRUCTION', 'interfaces and contexts require a supplied binding',
                node, scope, [ref])
    if symbol.kind in TYPE_KINDS:
        return ref
    if symbol.kind == 'parameter' and 'policy' in symbol.flags:
        return r.builtins.names['Boolean']
    if symbol.kind not in CALLABLE_KINDS:
        r.error('E_CALL_KIND', symbol.name+' is not callable', node, scope, [symbol])
    declared = r.value_type(ref, scope, node)
    if declared:
        return declared
    if symbol.kind in {'policy', 'predicate'}:
        return r.builtins.names['Boolean']
    if symbol.kind in {'function', 'derived', 'query', 'question', 'operation'}:
        inner = callable_scope(r, ref)
        expressions = [n for n in children(symbol.node)
                       if n['node'] not in {'name', 'parameters', 'type_ref', 'path'}]
        if symbol.kind in {'query', 'question'}:
            body = first(symbol.node, 'read_body')
            result = expression(r, body, inner, ref.env)
            if result:
                return Ref(r.builtins.names['list'].symbol, args=(result,))
        if symbol.kind == 'operation':
            body = first(symbol.node, 'operation_body')
            return expression(r, body, inner, ref.env)
        if expressions:
            key = ('return', symbol.uid)
            if key in r.checking:
                r.error('E_RECURSIVE_INFERENCE', 'recursive inferred return '+symbol.name,
                        node, scope, [symbol])
            r.checking.add(key)
            try:
                with r.substitution.body():
                    return expression(r, expressions[-1], inner, ref.env)
            finally:
                r.checking.discard(key)
    r.error('E_RETURN_CONTRACT', 'return contract is not resolved for '+symbol.name,
            node, scope, [symbol])


def host_only_type(r, ref, scope, node, seen=None):
    seen = set() if seen is None else seen
    ref = canonical(r, ref)
    if ref.symbol.uid in seen:
        return False
    seen = seen | {ref.symbol.uid}
    if ref.symbol.kind in {'signature', 'context'} and 'extern' in ref.symbol.flags:
        return True
    if any(host_only_type(r, arg, scope, node, seen) for arg in ref.args):
        return True
    if ref.symbol.kind in {'record', 'value_type', 'context', 'trait'} and ref.symbol.members:
        for member in ref.symbol.members.names.values():
            if member.symbol.kind == 'field':
                typed = r.value_type(Ref(member.symbol, ref.env), scope, node)
                if typed and host_only_type(r, typed, scope, node, seen):
                    return True
        for typed_conformance in conformance_types(ref.symbol.node):
            parent = r.declaration_type(ref, typed_conformance)
            if host_only_type(r, parent, scope, node, seen):
                return True
    return False


def declare_parameter(r, node, scope, env):
    type_node = declared_syntax(node)
    resolved = resolve_type(r, type_node, scope, env, 'type')
    if scope.owner.kind in {'operation', 'query', 'question', 'recipe'} and host_only_type(
            r, resolved, scope, node):
        r.error('E_HOST_EVIDENCE_INPUT', 'host-only evidence/context cannot be ordinary input',
                node, scope, [resolved])
    for child in children(node):
        if child is not type_node and child['node'] not in {'name'}:
            expression(r, child, scope, env, expected=resolve_type(
                r, type_node, scope, env, 'type'))
    return local(scope, spelling(node), node, declared_type=type_node)


def callable_scope(r, ref):
    symbol = ref.symbol
    scope = Scope(symbol.members or symbol.scope, symbol)
    record = Symbol('input', 'record', symbol.node, symbol.file, scope)
    record.members = Scope(scope, record)
    params = first(symbol.node, 'parameters')
    if params:
        for parameter in children(params, 'parameter'):
            declaration = declare_parameter(r, parameter, scope, ref.env)
            record.members.names[declaration.symbol.name] = declaration
    if symbol.kind in {'operation', 'query', 'question', 'recipe', 'workflow', 'task'}:
        scope.names['input'] = Ref(record, ref.env)
    targets = [f for f in symbol.formals if 'target' in f.flags]
    if symbol.kind in {'recipe', 'profile'} and len(targets) == 1:
        local(scope, 'row', symbol.node, Ref(targets[0], ref.env))
    return scope


def validate_inheritance(r, ref, active=()):
    from .inheritance import validate_aliases
    validate_aliases(r, ref)
    from .composition import validate_shared_overrides
    if ref.symbol.kind in {'module', 'world'}:
        validate_shared_overrides(r, ref)
    if ref.symbol.uid in active:
        r.error('E_INHERITANCE_CYCLE', 'inheritance cycle at '+ref.symbol.name,
                ref.symbol.node, ref.symbol.members, [ref])
    bases = r.bases(ref, ref.symbol.members, ref.symbol.node)
    for base in bases:
        validate_inheritance(r, base, active+(ref.symbol.uid,))
    own = ref.symbol.members.names if ref.symbol.members else {}
    for name, declaration in own.items():
        if '.' in name and 'override' in declaration.symbol.flags:
            target = r.attempt(r.resolve_path, name.split('.'), ref.symbol.members, ref.env,
                               declaration.symbol.node)
            if target:
                override_check(r, declaration.symbol, target, ref.env)
    inherited_names = set()
    for base in bases:
        if base.symbol.members:
            inherited_names.update(name for name, member in base.symbol.members.names.items()
                                   if member.symbol.visibility != 'private')
    for name in inherited_names | set(own):
        if name in own and own[name].symbol.kind == 'name_alias':
            continue
        if name not in own:
            continue  # An inherited ambiguity is diagnosed on use; an alias can select it.
        if name not in inherited_names and name in own and 'override' not in own[name].symbol.flags:
            continue
        target = r.attempt(r.members, ref, name, ref.symbol.members, ref.symbol.node,
                           include_own=False)
        declaration = own.get(name)
        if declaration and declaration.symbol.kind == 'parameter':
            continue
        if declaration and target:
            symbol = declaration.symbol
            if 'override' not in symbol.flags:
                r.attempt(r.error, 'E_OVERRIDE_REQUIRED', 'inherited '+name+' requires override',
                          symbol.node, symbol.scope, [target])
            elif 'final' in target.symbol.flags or 'replaceable' not in target.symbol.flags:
                r.attempt(r.error, 'E_OVERRIDE_FORBIDDEN', name+' is not replaceable',
                          symbol.node, symbol.scope, [target])
            elif symbol.kind != target.symbol.kind:
                r.attempt(r.error, 'E_OVERRIDE_KIND', 'override changes declaration kind '+name,
                          symbol.node, symbol.scope, [target])
            elif not same_contract(r, Ref(symbol, ref.env), target, symbol.scope, symbol.node):
                r.attempt(r.error, 'E_OVERRIDE_CONTRACT', 'override contract is incompatible '+name,
                          symbol.node, symbol.scope, [target])
        elif declaration and 'override' in declaration.symbol.flags and '.' not in name:
            dependent = any(f.uid not in ref.env and f.name in tokens(base)
                            for f in ref.symbol.formals
                            for base in children(ref.symbol.node, 'base_spec'))
            if dependent:
                r.deferred(ref, '<override '+name+'>', declaration.symbol.node,
                           declaration.symbol.scope)
                continue
            r.attempt(r.error, 'E_OVERRIDE_MISSING', 'no override target '+name,
                      declaration.symbol.node, declaration.symbol.scope)


def check_symbol(r, ref):
    from .composition import completing_world, selected
    symbol = ref.symbol
    closing = (completing_world(r) or symbol.kind == 'world' and selected(r, ref) or
               getattr(r, 'analysis_mode', False) and symbol.kind in {'build', 'deployment'})
    generic_definition = (getattr(r, 'analysis_mode', False) and closing and symbol.formals and
                          any(formal.uid not in ref.env for formal in symbol.formals))
    key = (ref.identity(), closing)
    if key in r.checked or key in r.checking:
        return
    generic_obligations = len(r.obligations) if generic_definition else None
    r.checking.add(key)
    scope = symbol.members or symbol.scope
    r.stack.append(symbol)
    r.active_refs.append(ref)
    try:
        for formal in symbol.formals:
            if formal.constraint:
                r.attempt(resolve_type, r, formal.constraint, formal.constraint_scope,
                          ref.env, 'constraint')
            if formal.default and formal.uid not in ref.env:
                r.attempt(expression, r, formal.default, formal.constraint_scope, ref.env)
            if closing and 'component' in formal.flags and formal.uid in ref.env:
                r.attempt(check_symbol, r, ref.env[formal.uid])
        from .concepts import clauses, application_value
        if symbol.formals or symbol.kind in {'concept', 'module'} or any(children(symbol.node, kind) for kind in GUARDS):
            for family in (True, False):
                outcome = clauses(r, ref, scope, symbol.node, family=family)
                if not symbol.formals and symbol.family is None and outcome is False:
                    from .conditions import FAMILY, LOCAL
                    clause = first(symbol.node, FAMILY if family else LOCAL)
                    r.error('E_TEMPLATE_REQUIREMENT',
                            ('family requirement' if family else 'template requirement')+' is false for '+symbol.name,
                            clause, scope, [symbol], dependent=ref.substituted)
        if symbol.kind == 'concept':
            application_value(r, ref, scope, symbol.node, bind_defaults=False)
            return
        if symbol.kind == 'instance':
            if r.supports_probe:
                # Validate the authored application without creating a component.
                actual = resolve_type(r, first(symbol.node, 'type_ref'), symbol.scope, ref.env, 'instantiate')
                with r.substitution.body():
                    check_symbol(r, actual)
                return
            from .composition import check_creation
            actual = r.dereference(ref, scope, symbol.node)
            check_creation(r, ref, actual)
            r.attempt(check_symbol, r, actual)
            return
        if symbol.kind == 'name_alias':
            from .composition import alias
            alias(r, ref, scope, symbol.node, allow_family=False)
            return
        if symbol.kind == 'renamer':
            return  # Validated once its concrete deployment context is available.
        if symbol.kind in {'source', 'view'}:
            from .collections import check_collection
            check_collection(r, ref)
            return
        if symbol.kind in {'module', 'world', 'context'}:
            validate_inheritance(r, ref)
            for base in r.bases(ref, scope, symbol.node):
                r.attempt(check_symbol, r, base)
        for typed in children(symbol.node):
            if (typed is symbol.declared_type or typed['node'] in TYPE_NODES) and symbol.kind not in {'shared'}:
                resolved = r.attempt(resolve_type, r, typed, scope, ref.env, 'type')
                if resolved and symbol.kind in {'field', 'type', 'intent', 'value_type'}:
                    resolved = r.attempt(r.dereference, resolved, scope, typed)
                    if resolved and resolved.symbol.kind in {
                        'module', 'world', 'build', 'deployment', 'recipe', 'profile',
                        'predicate', 'function', 'operation', 'query', 'question'}:
                        r.attempt(r.error, 'E_SCHEMA_TYPE', 'schema field/type declaration requires a type',
                                  typed, scope, [resolved])
        if symbol.kind in {'module', 'world', 'build', 'deployment', 'context', 'record', 'trait', 'value_type',
                           'target', 'signature'}:
            for child in list(scope.names.values()):
                if closing and child.symbol.kind == 'module':
                    continue  # A nested definition is checked independently, not allocated here.
                if child.symbol.kind != 'parameter':
                    child_ref = child if (symbol.kind == 'deployment' and
                                          child.symbol.scope is not scope) else Ref(
                        child.symbol, ref.env, ref.instance, provenance=ref.provenance)
                    r.attempt(check_symbol, r, child_ref)
        if symbol.kind in {'context_alias', 'shared'}:
            r.dereference(ref, scope, symbol.node)
        if symbol.kind == 'shared':
            selected = r.dereference(ref, scope, symbol.node)
            if selected.symbol.kind in {'parameter', 'dependent'}:
                r.deferred(selected, '<shared instance>', symbol.node, scope)
                return
        if symbol.kind in {'target', 'record', 'trait', 'value_type', 'context'}:
            body = declaration_body(symbol.node)
            for rule in children(body):
                if rule['node'] in {'rule_decl', 'change_handler'}:
                    row_scope = Scope(scope, symbol)
                    local(row_scope, 'row', rule, ref)
                    r.attempt(expression, r, rule, row_scope, ref.env)
        if symbol.kind in {'target', 'record'}:
            for conformance in conformance_types(symbol.node):
                expected = resolve_type(r, conformance, symbol.scope, ref.env, 'type')
                if expected.symbol.kind == 'signature' and not compatible(
                        r, ref, expected, scope, conformance):
                    r.attempt(r.error, 'E_CONFORMANCE', 'unsatisfied declared conformance',
                              conformance, scope, [expected])
        if symbol.kind == 'target':
            from .target_naming import resolve_attachment
            attachment = resolve_attachment(r, ref, 'target_name_clause')
            if attachment is not None:
                r.target_names[ref.identity()] = attachment
            for clause in children(declaration_body(symbol.node)):
                if clause['node'] in {'identity_clause', 'unique_clause'}:
                    for typed in children(clause, 'type_ref'):
                        r.attempt(resolve_type, r, typed, scope, ref.env, 'type')
                    row_scope = Scope(scope, symbol)
                    local(row_scope, 'row', clause, ref)
                    for child in children(clause):
                        if child['node'] not in {'path_list', 'type_ref', 'allocation_mode', 'name'}:
                            r.attempt(expression, r, child, row_scope, ref.env)
                    for paths in children(clause, 'path_list'):
                        for path in children(paths):
                            r.attempt(member_path, r, ref, path, scope)
        if (symbol.node.get('node') == 'host_requirement' or
                symbol.kind in {'signature', 'context'} and 'extern' in symbol.flags):
            binding = dict(kind='typed host requirement', name=symbol.name,
                           contract_kind=symbol.kind, file=str(symbol.file),
                           line=symbol.node['span']['line'])
            if binding not in r.external_bindings:
                r.external_bindings.append(binding)
        if symbol.kind == 'task':
            inner = callable_scope(r, ref)
            for listed in children(symbol.node, 'path_list'):
                for path in children(listed):
                    r.attempt(expression, r, path, inner, ref.env)
        elif symbol.kind == 'workflow':
            from .protocols import workflow
            workflow(r, ref)
        elif symbol.kind in {'query', 'question'}:
            from .collections import check_read
            check_read(r, ref)
        elif symbol.kind in CALLABLE_KINDS | {'derived', 'recipe', 'profile'}:
            inner = callable_scope(r, ref)
            for child in children(symbol.node):
                if child is symbol.declared_type:
                    continue
                if child['node'] in {'name', 'parameters', 'template_parameters', 'path'} | TYPE_NODES | GUARDS:
                    continue
                expected = r.value_type(ref, inner, child) if symbol.declared_type else None
                r.attempt(expression, r, child, inner, ref.env, expected)
        elif symbol.kind in {'type', 'intent'}:
            inner = Scope(scope, symbol)
            underlying = None
            from .templates import declared_type_cycle
            if symbol.declared_type and declared_type_cycle(r, ref):
                r.attempt(r.error, 'E_ALIAS_CYCLE', 'cyclic type '+symbol.name, symbol.node,
                          scope, [symbol])
            if symbol.declared_type:
                underlying = r.attempt(resolve_type, r, symbol.declared_type, scope, ref.env,
                                       'constraint')
                if underlying:
                    local(inner, '$', symbol.node, underlying)
            for child in children(symbol.node):
                if child is symbol.declared_type:
                    continue
                if child['node'] not in {'name', 'template_parameters', 'existence_block'} | TYPE_NODES | GUARDS:
                    r.attempt(expression, r, child, inner, ref.env, underlying)
        elif symbol.kind in {'module'}:
            body = first(symbol.node, 'module_body') or symbol.node
            for child in children(body):
                if child['node'] == 'module_requirement':
                    paths = children(child, 'path')
                    refs = [r.dereference(expression(r, n, scope, ref.env), scope, n)
                            for n in paths]
                    if refs[0].symbol.kind == 'parameter' or refs[1].symbol.kind == 'parameter':
                        r.deferred(refs[0], '[module equality]', child, scope)
                    elif refs[0].identity() != refs[1].identity():
                        r.error('E_INSTANCE_IDENTITY', 'require module equality is not satisfied',
                                child, scope, refs)
                elif child['node'] == 'adopt_decl':
                    name_node = first(child, 'name')
                    target = r.lookup(tokens(name_node)[0], scope, ref.env, child)
                    role_scope = Scope(scope, symbol)
                    role_scope.implicit_row = target
                    # Bare role arguments are scoped to the explicitly adopted resource.
                    for role_name in resource_fields(r, target, scope, child):
                        role_scope.names[role_name] = r.member(target, role_name, scope, child)
                    profile = resolve_type(r, first(child, 'type_ref'), role_scope, ref.env, 'type')
                    if profile.symbol.kind != 'profile':
                        r.error('E_ADOPTION_KIND', 'adopt requires a profile', child, scope, [profile])
                    r.attempt(check_symbol, r, profile)
                    for property_node in children(child, 'adopt_property'):
                        keyword = tokens(property_node)[0]
                        if keyword == 'context':
                            slot = r.lookup(spelling(property_node), profile.symbol.members,
                                            profile.env, property_node)
                            required = r.value_type(slot, scope, property_node)
                            supplied = r.dereference(expression(r, first(property_node, 'path'),
                                scope, ref.env), scope, property_node)
                            if supplied.symbol.kind != 'context' or not required or not compatible(
                                    r, supplied, required, scope, property_node):
                                r.error('E_CONTEXT_CONTRACT', 'context does not satisfy slot',
                                        property_node, scope, [slot, supplied])
                            if 'extern' in required.symbol.flags and 'extern' not in supplied.symbol.flags:
                                r.error('E_CONTEXT_TRUST', 'trusted slot needs host-attested context',
                                        property_node, scope, [slot, supplied])
                            current = r.members(ref, spelling(property_node), scope, property_node)
                            if current and current.symbol.kind == 'context_alias':
                                selected = r.dereference(current, scope, property_node)
                                from .specialization import dependent
                                if selected.symbol is supplied.symbol and (dependent(selected) or
                                                                          dependent(supplied)):
                                    r.deferred(selected, '<context identity>', property_node, scope)
                                elif selected.identity() != supplied.identity():
                                    r.error('E_CONTEXT_IDENTITY', 'adoption context differs from '
                                            'the receiving module context', property_node, scope,
                                            [selected, supplied])
                        for listed in children(property_node, 'name_list'):
                            for named in children(listed, 'name'):
                                name = tokens(named)[0]
                                if keyword == 'mutable':
                                    r.member(target, name, scope, named)
                                elif name != 'none':
                                    r.member(profile, name, scope, named)
        elif symbol.kind in {'primitive', 'format'}:
            property_kind = 'primitive_property' if symbol.kind == 'primitive' else 'format_property'
            for prop in children(symbol.node, property_kind):
                # Units, limits and operation labels declare facts; base/canonical name bindings.
                if tokens(prop)[0] in {'base', 'canonical'}:
                    r.attempt(expression, r, first(prop, 'path'), scope, ref.env)
        elif symbol.kind in {'field'}:
            for child in children(symbol.node):
                if child is not symbol.declared_type and child['node'] not in {'name'}:
                    r.attempt(expression, r, child, scope, ref.env, ref)
        elif symbol.kind in {'world', 'build', 'deployment', 'store', 'projection', 'replica'}:
            configuration(r, ref)
        elif symbol.kind == 'representation_catalogue':
            from .representations import catalogue
            catalogue(r, ref)
        elif symbol.kind in {'coordination', 'catalogue'}:
            from . import protocols
            getattr(protocols, symbol.kind)(r, ref)
    finally:
        if generic_obligations is not None:
            # Validate independent definition errors, but do not turn an unused
            # template's pending obligations into unfinished concrete world work.
            del r.obligations[generic_obligations:]
        r.stack.pop()
        r.active_refs.pop()
        r.checking.discard(key)
        r.checked.add(key)


def configuration(r, ref):
    symbol = ref.symbol
    scope = symbol.members
    env = ref.env
    if symbol.kind == 'store':
        constructor = first(symbol.node, 'backend_constructor')
        backend, version = [json.loads(c['text']) for c in constructor['children']
                            if c.get('token') == 'STRING']
        binding = dict(kind='backend selector', name=backend, file=str(symbol.file),
                       line=symbol.node['span']['line'], version=version,
                       version_validated=False)
        if binding not in r.external_bindings:
            r.external_bindings.append(binding)
        return
    if symbol.kind == 'deployment':
        renamers = r.deployment_renamers(ref)
        if len(renamers) > 1:
            r.error('E_RENAMER_AMBIGUOUS', 'deployment contains multiple distinct renamers',
                    symbol.node, scope, renamers)
        if renamers:
            r.renamer_requests[ref.identity()] = (ref, renamers[0])
    body = first(symbol.node, 'module_body') or symbol.node
    for child in children(body):
        kind = child['node']
        if kind in DEFINITIONS and kind not in {'projection_decl', 'replica_decl'}:
            continue  # Ordinary members were checked through their collected symbols.
        if kind in GUARDS:
            continue
        if kind in {'name', 'template_parameters', 'store_decl', 'module_body', 'import_decl',
                    'declaration', 'create_decl', 'module_decl',
                    'name_alias_decl', 'shared_inherit', 'host_requirement', 'context_use'}:
            continue
        if kind in {'world_property', 'build_property', 'deployment_property'}:
            words = tokens(child)
            paths = children(child, 'path')
            if words[0] == 'transactions':
                r.external_bindings.append(dict(kind='transaction strategy selector',
                    name='.'.join(r.static_path(paths[0], scope, 'configuration selector')), file=str(symbol.file),
                    line=child['span']['line']))
                continue
            if words[0] == 'binding':
                # This clause declares an external binding and names its capability labels.
                # No claim that those capabilities have implementations follows.
                binding = dict(kind='external binding declaration', name='.'.join(
                    r.static_path(paths[0], scope, 'external binding')), file=str(symbol.file), line=child['span']['line'],
                    capabilities=tokens(first(child, 'name_list'))[::2])
                if binding not in r.external_bindings:
                    r.external_bindings.append(binding)
                continue
            for path in paths:
                r.static_path(path, scope, 'configuration reference')
                target = r.attempt(expression, r, path, scope, env)
                if words[0] == 'world' and target:
                    from .composition import concrete_world
                    target = r.dereference(target, scope, path)
                    concrete_world(r, target, scope, path)
        elif kind in {'path'}:
            base = expression(r, child, scope, env)
            if symbol.kind == 'deployment' and base.symbol.kind != 'deployment':
                r.error('E_CONFIGURATION_KIND', 'extends target is not a deployment', child, scope)
        elif kind == 'placement':
            store = expression(r, first(child, 'path'), scope, env)
            if store.symbol.kind != 'store':
                r.error('E_CONFIGURATION_KIND', 'authority target is not a store', child, scope)
            for selected in children(child, 'placement_path'):
                expression(r, first(selected, 'path'), scope, env)
        elif kind == 'publication':
            for path in children(child, 'path'):
                if tokens(path) == ['cross_store_strong_operations']:
                    r.external_bindings.append(dict(kind='publication operation selector',
                        name='cross_store_strong_operations', file=str(symbol.file),
                        line=path['span']['line']))
                else:
                    r.attempt(expression, r, path, scope, env)
        elif kind in {'replica_decl', 'projection_decl'}:
            child_ref = scope.names[spelling(child)]
            check_symbol(r, child_ref)
        elif kind == 'representation_overlay':
            from .representations import overlay
            overlay(r, ref, child)
        elif kind == 'copy_body':
            for prop in children(child):
                if tokens(prop)[0] == 'source':
                    expression(r, first(prop, 'path'), scope, env)
                elif tokens(prop)[0] in {'fields', 'order'}:
                    names = children(first(prop, 'name_list'), 'name')
                    if tokens(prop)[0] == 'fields' and [tokens(n)[0] for n in names] == ['all']:
                        continue
                    source = expression(r, children(symbol.node, 'path')[0], scope, env)
                    for named in names:
                        if tokens(prop)[0] == 'order' and tokens(named)[0] in {
                                'authority_epoch', 'revision'}:
                            continue
                        r.member(source, tokens(named)[0], scope, named)
        else:
            r.error('E_UNSUPPORTED_BINDING_CONTEXT', 'unimplemented configuration reference '+kind,
                    child, scope)


def same_contract(r, actual, expected, scope, node):
    if actual.symbol.kind != expected.symbol.kind:
        return False
    if actual.symbol.kind in {'source', 'view'}:
        from .collections import same_collection_contract
        if not same_collection_contract(r, actual, expected, scope, node):
            return False
    left = r.value_type(actual, scope, node)
    right = r.value_type(expected, scope, node)
    if bool(left) != bool(right):
        return False
    if left and not compatible(r, left, right, scope, node):
        return False
    lp = first(actual.symbol.node, 'parameters')
    rp = first(expected.symbol.node, 'parameters')
    if bool(lp) != bool(rp):
        return False
    if lp:
        if len(children(lp)) != len(children(rp)):
            return False
        for a, b in zip(children(lp), children(rp)):
            av = r.declaration_type(actual, declared_syntax(a))
            bv = r.declaration_type(expected, declared_syntax(b))
            if not compatible(r, av, bv, scope, node) or not compatible(r, bv, av, scope, node):
                return False
    def throws(ref):
        parts = ref.symbol.node.get('children', [])
        for index, part in enumerate(parts):
            if part.get('token') == 'KW_THROWS':
                return r.declaration_type(ref, parts[index + 1])
        return None
    raised, admitted = throws(actual), throws(expected)
    if bool(raised) != bool(admitted) or raised and not (
            compatible(r, raised, admitted, scope, node) and
            compatible(r, admitted, raised, scope, node)):
        return False
    old_final = [tokens(n) for n in descendants(expected.symbol.node)
                 if n.get('node') in {'authority_section', 'filter_section', 'rule_decl'}
                 and tokens(n)[:1] == ['final']]
    new_tokens = tokens(actual.symbol.node)
    for clause in old_final:
        if not any(new_tokens[i:i + len(clause)] == clause for i in range(len(new_tokens))):
            r.error('E_FINAL_CLAUSE', 'override does not retain a final clause', node, scope,
                    [expected])
    return True


def descendants(node):
    yield node
    for child in children(node):
        yield from descendants(child)


def override_check(r, symbol, target, env):
    if 'final' in target.symbol.flags or 'replaceable' not in target.symbol.flags:
        r.error('E_OVERRIDE_FORBIDDEN', target.symbol.name+' is not replaceable',
                symbol.node, symbol.scope, [target])
    if not same_contract(r, Ref(symbol, env), target, symbol.scope, symbol.node):
        r.error('E_OVERRIDE_CONTRACT', 'incompatible override '+symbol.name, symbol.node,
                symbol.scope, [target])


def resource_fields(r, ref, scope, node):
    result = set(ref.symbol.members.names if ref.symbol.members else ())
    shape = first(ref.symbol.node, 'type_ref')
    if shape:
        resolved = resolve_type(r, shape, ref.symbol.scope, ref.env, 'constraint')
        if resolved.symbol.members:
            result.update(resolved.symbol.members.names)
    return result


def surface_cycles(r):
    visited = set()
    def visit(symbol, active):
        if symbol in active:
            r.error('E_SURFACE_CYCLE', 'cyclic module surface expansion: '+
                    ' -> '.join(s.name for s in active+(symbol,)), symbol.node,
                    symbol.members, active)
        if symbol in visited:
            return
        for formal in symbol.formals:
            if not formal.constraint:
                continue
            ref = r.attempt(resolve_type, r, formal.constraint, formal.constraint_scope, {},
                            'constraint')
            if ref and ref.surface:
                visit(ref.symbol, active+(symbol,))
        visited.add(symbol)
    for symbol in list(r.symbols):
        if symbol.kind in {'module'}:
            r.attempt(visit, symbol, ())
