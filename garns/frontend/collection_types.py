"""Concrete record, scalar-key and nominal type contracts for read-only relations."""
from .model import Ref, children, first, tokens
from .templates import canonical


RELATIONS = {'source', 'view', 'target'}
SCALARS = {'Text', 'Integer', 'Boolean', 'Bytes', 'ExactNumber'}


def selected(r, ref, active=None, memo=None):
    """Intern exact references as a DAG instead of duplicating nested environments."""
    import hashlib
    import json
    active = set() if active is None else active
    memo = {} if memo is None else memo
    if id(ref) in memo:
        return memo[id(ref)]
    identity = dict(declaration=ref.symbol.uid, instance=list(ref.instance), surface=ref.surface)
    if id(ref) in active:
        identity['recursive'] = True
    else:
        active = active | {id(ref)}
        identity['arguments'] = [selected(r, arg, active, memo)['reference_id'] for arg in ref.args]
        identity['bindings'] = {key: selected(r, arg, active, memo)['reference_id']
                                for key, arg in sorted(ref.env.items())}
        identity['role_owner'] = selected(r, ref.role_owner, active, memo)['reference_id'] if (
            ref.role_owner) else None
    reference_id = hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest()
    result = dict(reference_id=reference_id, name=ref.symbol.name, kind=ref.symbol.kind, **identity)
    result['provenance'] = [dict(file=str(site.file), line=site.node['span']['line'],
                                 argument=site.label) for site in ref.provenance]
    existing = r.relation_references.get(reference_id)
    if existing:
        for site in result['provenance']:
            if site not in existing['provenance']:
                existing['provenance'].append(site)
        result = existing
    else:
        r.relation_references[reference_id] = result
    memo[id(ref)] = result
    return result


def unbound(ref):
    from .specialization import dependent
    if dependent(ref):
        return True
    scope = ref.symbol.members or ref.symbol.scope
    while scope:
        if scope.owner and any(f.uid not in ref.env for f in scope.owner.formals):
            return True
        scope = scope.parent
    return False


def value_type(r, ref, scope, node):
    from .semantics import value
    seen = set()
    while ref and id(ref) not in seen:
        seen.add(id(ref))
        result = value(r, ref, scope, node)
        if result is ref:
            return ref
        ref = result
    return ref


def transparent(r, ref):
    seen = set()
    while ref.symbol.kind == 'type' and ref.symbol.declared_type and id(ref) not in seen:
        seen.add(id(ref))
        ref = r.declaration_type(ref, ref.symbol.declared_type)
    return ref


def type_key(r, ref):
    ref = transparent(r, ref)
    if ref.symbol.kind in {'intent', 'format', 'value_type'} and ref.symbol.declared_type:
        carrier = canonical(r, ref)
        if carrier.symbol.name == 'identity' and carrier.symbol.kind == 'builtin_type':
            ref = carrier
    if ref.symbol.kind in {'builtin_type', 'type_expression'}:
        return (ref.symbol.name, tuple(type_key(r, arg) for arg in ref.args))
    return ref.identity()


def shape(r, relation, scope, node):
    declared = relation.symbol.declared_type
    if not declared:
        r.error('E_COLLECTION_SHAPE', 'relation requires a concrete record shape', node,
                scope, [relation])
    resolved = canonical(r, r.declaration_type(relation, declared))
    if unbound(resolved):
        r.deferred(resolved, '<collection shape>', node, scope)
        return None
    if resolved.symbol.kind != 'record':
        r.error('E_COLLECTION_SHAPE', 'source/view shape must be a record', node, scope,
                [relation, resolved])
    return resolved


def fields(r, record):
    result = set(name for name, ref in record.symbol.members.names.items()
                 if ref.symbol.kind == 'field') if record.symbol.members else set()
    body = first(record.symbol.node, 'record_body') or record.symbol.node
    conformances = children(record.symbol.node, 'conformance')
    if body is not record.symbol.node:
        conformances += children(body, 'conformance')
    for conformance in conformances:
        inherited = r.declaration_type(record, first(conformance, 'type_ref'))
        result.update(fields(r, inherited))
    return result


def data_shape(r, ref, scope, node, seen=None):
    """Provider/view records carry serializable data, never executable host evidence."""
    seen = set() if seen is None else seen
    ref = transparent(r, ref)
    if ref.identity() in seen:
        return
    seen = seen | {ref.identity()}
    if unbound(ref):
        r.error('E_COLLECTION_SHAPE', 'collection row data contract is not concrete', node, scope)
    if ref.symbol.name == 'identity' and ref.symbol.kind == 'builtin_type':
        if len(ref.args) == 1 and ref.args[0].symbol.kind == 'target':
            return
    elif ref.symbol.kind in {'builtin_type', 'type_expression'}:
        if ref.symbol.name in SCALARS | {'Float64', 'Unit', 'optional', 'list', 'set', 'object',
                                        'type_union', 'type_atom'}:
            for arg in ref.args:
                data_shape(r, arg, scope, node, seen)
            return
    elif ref.symbol.kind in {'enum', 'primitive', 'null'}:
        return
    elif ref.symbol.kind in {'intent', 'format', 'value_type'} and ref.symbol.declared_type:
        data_shape(r, r.declaration_type(ref, ref.symbol.declared_type), scope, node, seen)
        return
    elif ref.symbol.kind in {'record', 'value_type', 'trait'}:
        body = first(ref.symbol.node, 'record_body') or ref.symbol.node
        if any(child['node'] in {'rule_decl', 'derived_decl', 'change_handler'}
               for child in children(body)):
            r.error('E_COLLECTION_CONTRACT', 'derived fields and record rules/handlers are not lowered',
                    node, scope, [ref])
        conformances = children(ref.symbol.node, 'conformance')
        if body is not ref.symbol.node:
            conformances += children(body, 'conformance')
        for conformance in conformances:
            data_shape(r, r.declaration_type(ref, first(conformance, 'type_ref')), scope, node, seen)
        for name in fields(r, ref):
            member = r.member(ref, name, scope, node)
            modifiers = children(member.symbol.node, 'field_modifier')
            block = first(member.symbol.node, 'field_block')
            if block:
                modifiers += children(block)
            if 'requires' in [child.get('text') for child in member.symbol.node.get('children', [])] or (
                    any(tokens(modifier) != ['optional'] for modifier in modifiers)):
                r.error('E_COLLECTION_CONTRACT', 'field refinements beyond optional are not lowered',
                        node, scope, [member])
            data_shape(r, field_type(r, ref, (name,), scope, node), scope, node, seen)
        return
    r.error('E_COLLECTION_DATA', 'collection records require data-only fields, not host evidence',
            node, scope, [ref])


def data_contracts(r, ref, scope, node, seen=None):
    """Materialize concrete row layouts and nominal carriers referenced by relation IR."""
    seen = set() if seen is None else seen
    key = ref.identity()
    if key in seen:
        return []
    seen.add(key)
    if ref.symbol.kind in {'primitive', 'format'} or 'subset' in [
            child.get('text') for child in ref.symbol.node.get('children', [])]:
        r.error('E_COLLECTION_CONTRACT', 'primitive/format refinements and subsets are not lowered',
                node, scope, [ref])
    contract = dict(type=selected(r, ref))
    nested = []
    if ref.symbol.name == 'identity' and ref.symbol.kind == 'builtin_type':
        contract['resource'] = selected(r, ref.args[0])
        target = ref.args[0]
        identity = first(target.symbol.node, 'identity_clause')
        if identity:
            listed = first(identity, 'path_list')
            if listed:
                components = []
                for path_node in children(listed, 'path'):
                    path = tuple(tokens(path_node)[::2])
                    typed = field_type(r, target, path, scope, node)
                    components.append(dict(path=list(path), value_type=selected(r, typed)))
                    nested.append(typed)
                mode = first(identity, 'allocation_mode')
                contract['resource_key'] = dict(components=components,
                                                allocation=tokens(mode)[0] if mode else None)
            else:
                typed = r.declaration_type(target, first(identity, 'type_ref'))
                contract['resource_key'] = dict(value_type=selected(r, typed), allocation='external')
                nested.append(typed)
    elif ref.args:
        contract['arguments'] = [selected(r, arg) for arg in ref.args]
        nested.extend(ref.args)
    if ref.symbol.kind in {'record', 'value_type', 'trait'} and not ref.symbol.declared_type:
        contract['fields'] = []
        for name in sorted(fields(r, ref)):
            typed = field_type(r, ref, (name,), scope, node)
            contract['fields'].append(dict(name=name, value_type=selected(r, typed)))
            nested.append(typed)
    elif ref.symbol.kind in {'type', 'intent', 'format', 'value_type'} and ref.symbol.declared_type:
        carrier = r.declaration_type(ref, ref.symbol.declared_type)
        contract['carrier'] = selected(r, carrier)
        nested.append(carrier)
        declarations = ref.symbol.node.get('children', [])
        marker = next((index for index, child in enumerate(declarations)
                       if child.get('text') == 'requires'), None)
        if marker is not None:
            constraint = next(child for child in declarations[marker + 1:] if 'node' in child)
            from .semantics import callable_scope, expression
            from .collections import frames, lower_helpers
            with frames(r, ref):
                validator = expression(r, constraint, ref.symbol.members, ref.env)
                parameters = first(validator.symbol.node, 'parameters')
                if validator.symbol.kind not in {'predicate', 'policy', 'function', 'host'} or (
                        not parameters or len(children(parameters, 'parameter')) != 1):
                    r.error('E_COLLECTION_CONSTRAINT', 'nominal data constraints need a unary predicate',
                            constraint, scope, [validator])
                parameter = children(parameters, 'parameter')[0]
                from .semantics import TYPE_NODES
                parameter_type = r.declaration_type(validator, next(child for child in children(
                    parameter) if child['node'] in TYPE_NODES))
                if type_key(r, canonical(r, carrier)) != type_key(r, canonical(r, parameter_type)):
                    r.error('E_COLLECTION_CONSTRAINT', 'nominal validator input differs from its carrier',
                            constraint, scope, [validator, carrier])
                from .semantics import call_result
                result_type = call_result(r, validator, callable_scope(r, validator),
                                          validator.env, constraint)
                require_type(r, result_type, r.builtins.names['Boolean'], scope, constraint)
                contract['validation'] = dict(callee=selected(r, validator), applies_to='value',
                    helpers=lower_helpers(r, {validator.identity(): validator}))
        existence = first(ref.symbol.node, 'existence_block')
        if existence:
            contract['existence'] = tokens(existence)[2]
    elif ref.symbol.kind == 'enum':
        contract['variants'] = [name for name, member in ref.symbol.members.names.items()
                                if member.symbol.kind == 'enum_variant']
    result = [contract]
    for typed in nested:
        result.extend(data_contracts(r, typed, scope, node, seen))
    return result


def field_type(r, record, parts, scope, node):
    ref = record
    for part in parts:
        ref = r.member(ref, part, scope, node)
    return value_type(r, ref, scope, node)


def stable_scalar(r, ref, scope, node, seen=None):
    seen = set() if seen is None else seen
    ref = transparent(r, ref)
    if ref.identity() in seen:
        return False
    seen = seen | {ref.identity()}
    if ref.symbol.name == 'identity' and ref.symbol.kind == 'builtin_type':
        return len(ref.args) == 1 and ref.args[0].symbol.kind == 'target'
    if ref.symbol.kind == 'builtin_type':
        return not ref.args and ref.symbol.name in SCALARS
    if ref.symbol.kind == 'enum':
        return True
    if ref.symbol.kind in {'intent', 'value_type', 'format'} and ref.symbol.declared_type:
        return stable_scalar(r, r.declaration_type(ref, ref.symbol.declared_type),
                             scope, node, seen)
    if ref.symbol.kind in {'primitive', 'format'}:
        for prop in children(ref.symbol.node):
            if tokens(prop)[:1] in [['base'], ['canonical']]:
                base = r.resolve_path(tokens(first(prop, 'path'))[::2],
                                      ref.symbol.members, ref.env, prop)
                return stable_scalar(r, base, scope, node, seen)
    return False


def collection_key(r, ref, scope):
    key = first(ref.symbol.node, 'collection_key')
    paths = children(first(key, 'path_list'), 'path') if key else []
    result = []
    for path in paths:
        parts = tuple(tokens(path)[::2])
        if parts in result:
            r.error('E_COLLECTION_KEY', 'duplicate collection key component', path, scope)
        owner = shape(r, ref, scope, path)
        for part in parts:
            if owner.symbol.kind not in {'record', 'value_type', 'trait'}:
                r.error('E_COLLECTION_KEY', 'key paths must traverse stored record fields only',
                        path, scope)
            member = r.member(owner, part, scope, path)
            owner = canonical(r, value_type(r, member, scope, path))
        typed = field_type(r, ref, parts, scope, path)
        if not typed or not stable_scalar(r, typed, scope, path):
            r.error('E_COLLECTION_KEY', 'key needs present stable scalar or resource identity',
                    path, scope, [typed] if typed else [])
        result.append(parts)
    if not result:
        r.error('E_COLLECTION_KEY', 'collection key must not be empty', ref.symbol.node, scope)
    return tuple(result)


def unique_keys(r, ref, scope, node):
    if ref.symbol.kind in {'source', 'view'}:
        return [collection_key(r, ref, scope)]
    result = []
    for clause in children(ref.symbol.node):
        if clause['node'] not in {'identity_clause', 'unique_clause'}:
            continue
        if 'when' in tokens(clause):
            continue
        listed = first(clause, 'path_list')
        if listed:
            paths = tuple(tuple(tokens(path)[::2]) for path in children(listed, 'path'))
            # Nullable unique columns are not a total unique-right proof in this subset.
            if all(stable_scalar(r, field_type(r, ref, path, scope, node), scope, node)
                   for path in paths):
                result.append(paths)
        elif clause['node'] == 'identity_clause':
            result.append((('key',),))
    return result


def actual_type(r, ref, scope, node):
    ref = value_type(r, ref, scope, node)
    if ref and ref.symbol.kind in {'policy', 'predicate'}:
        return r.builtins.names['Boolean']
    if ref and ref.symbol.kind in {'source', 'view'}:
        return shape(r, ref, scope, node)
    if ref and ref.symbol.kind == 'target':
        return Ref(r.builtins.names['identity'].symbol, args=(ref,))
    return ref


def assignable(r, actual, expected, scope, node):
    actual = actual_type(r, actual, scope, node)
    expected = value_type(r, expected, scope, node)
    if not actual or not expected:
        return False
    if type_key(r, actual) == type_key(r, expected):
        return True
    expected = transparent(r, expected)
    if expected.symbol.name == 'optional' and len(expected.args) == 1:
        return actual.symbol.kind == 'null' or assignable(r, actual, expected.args[0], scope, node)
    # Literals may inhabit a declared nominal scalar; nominal field values never erase their type.
    if node['node'] in {'string', 'number', 'true', 'false'} or actual.symbol.kind == 'enum_variant':
        return type_key(r, canonical(r, actual)) == type_key(r, canonical(r, expected))
    return False


def require_type(r, actual, expected, scope, node, code='E_COLLECTION_TYPE'):
    if not assignable(r, actual, expected, scope, node):
        r.error(code, 'collection expression has an incompatible value type', node, scope,
                [ref for ref in (actual, expected) if ref])


def typed_expression(r, node, scope, env, expected=None):
    """Strict checks for admitted collection expressions, over ordinary name resolution."""
    from .semantics import expression
    kind = node['node']
    parts = children(node)
    boolean = r.builtins.names['Boolean']
    if kind == 'comparison':
        left = typed_expression(r, parts[0], scope, env)
        for right_node in parts[1:]:
            right = typed_expression(r, right_node, scope, env, left)
            if 'in' in tokens(node):
                container = actual_type(r, right, scope, right_node)
                container = canonical(r, container)
                if container.symbol.name not in {'set', 'list'} or len(container.args) != 1:
                    r.error('E_COLLECTION_TYPE', 'membership requires a typed set/list', node, scope)
                require_type(r, left, container.args[0], scope, parts[0])
            else:
                require_type(r, right, left, scope, right_node)
        return boolean
    if kind in {'negation', 'not_expr', 'plain_and', 'plain_or', 'open_and', 'open_or',
                'implication', 'condition_block', 'authority_section'}:
        for child in parts:
            require_type(r, typed_expression(r, child, scope, env), boolean, scope, child)
        return boolean
    if kind == 'conditional':
        require_type(r, typed_expression(r, parts[0], scope, env), boolean, scope, parts[0])
        left = typed_expression(r, parts[1], scope, env, expected)
        right = typed_expression(r, parts[2], scope, env, expected or left)
        require_type(r, right, expected or left, scope, parts[2])
        return left
    if kind == 'grouped':
        return typed_expression(r, parts[0], scope, env, expected)
    if kind in {'list_literal', 'set_literal'}:
        container = canonical(r, value_type(r, expected, scope, node)) if expected else None
        element = container.args[0] if container and container.symbol.name in {'list', 'set'} else None
        for child in parts:
            actual = typed_expression(r, child, scope, env, element)
            if element is None:
                element = actual_type(r, actual, scope, child)
            require_type(r, actual, element, scope, child)
        if element is None:
            r.error('E_COLLECTION_TYPE', 'empty collection literal needs an expected element type',
                    node, scope)
        return Ref(r.builtins.names['list' if kind == 'list_literal' else 'set'].symbol,
                   args=(element,))
    if kind not in {'identifier', 'path', 'callable_path', 'postfix', 'expr_call', 'string', 'number', 'true',
                    'false', 'null', 'list_literal', 'set_literal', 'selector_expr',
                    'keyed_selector'}:
        r.error('E_COLLECTION_EXPRESSION', 'collection expression is not implemented: '+kind,
                node, scope)
    return expression(r, node, scope, env, expected)


def typed_node(r, node, scope, env, expected=None, callee_position=False):
    """Resolve the admitted expression to a typed tree; token text is only provenance."""
    import json
    from .semantics import call_result
    resolved = typed_expression(r, node, scope, env, expected)
    typed = actual_type(r, resolved, scope, node)
    kind = node['node']
    parts = children(node)
    annotation = dict(value_type=selected(r, typed), span=node.get('span', {}))
    def bare_callable(ref):
        if not callee_position and ref.symbol.kind in {'policy', 'predicate', 'function', 'host'}:
            parameters = first(ref.symbol.node, 'parameters')
            if parameters and children(parameters, 'parameter'):
                r.error('E_COLLECTION_CALL', 'parameterized helpers require explicit arguments',
                        node, scope, [ref])
    if kind in {'string', 'number', 'true', 'false', 'null'}:
        literal = tokens(node)[0]
        if kind == 'number' and any(mark in literal for mark in '.eE'):
            r.error('E_COLLECTION_EXPRESSION', 'noninteger numeric literals are not lowered yet',
                    node, scope)
        return resolved, dict(kind='literal', value=json.loads(literal), **annotation)
    if kind in {'identifier', 'path', 'callable_path'}:
        bare_callable(resolved)
        if kind in {'path', 'callable_path'} and len(tokens(node)) > 1:
            ref = r.lookup(tokens(node)[0], scope, env, node)
            tree = dict(kind='reference', symbol=selected(r, ref),
                        value_type=selected(r, actual_type(r, ref, scope, node)))
            for name in tokens(node)[2::2]:
                ref = r.member(ref, name, scope, node)
                tree = dict(kind='member', receiver=tree, member=selected(r, ref),
                            value_type=selected(r, actual_type(r, ref, scope, node)))
            return resolved, {**tree, 'span': node.get('span', {})}
        tree = dict(kind='variable' if resolved.symbol.kind == 'local' else 'reference',
                    symbol=selected(r, resolved), **annotation)
        if resolved.symbol.kind == 'local' and resolved.symbol.alias:
            tree['binding'] = selected(r, resolved.symbol.alias)
        return resolved, tree
    if kind in {'postfix', 'expr_call'}:
        current, tree = typed_node(r, parts[0], scope, env, callee_position=True)
        postfixes = parts[1:]
        if kind == 'expr_call':
            postfixes = [{'node': 'postfix_part', 'children': [
                {'token': 'LPAR', 'text': '('}, *parts[1:]]}]
        for part in postfixes:
            mark = part['children'][0].get('text')
            if mark == '.':
                name = tokens(first(part, 'name'))[0]
                current = r.member(current, name, scope, part)
                tree = dict(kind='member', receiver=tree, member=selected(r, current),
                            value_type=selected(r, actual_type(r, current, scope, part)))
            elif mark == '(':
                callee = r.dereference(current, scope, part)
                if callee.symbol.kind not in {'policy', 'predicate', 'function', 'derived',
                                               'builtin_function'} and not (
                        callee.symbol.kind == 'host' and tokens(callee.symbol.node)[:2] ==
                        ['requires', 'pure']):
                    r.error('E_COLLECTION_CALL', 'view calls require a read-only helper or pure port',
                            part, scope, [callee])
                parameters = first(callee.symbol.node, 'parameters')
                formals = children(parameters, 'parameter') if parameters else []
                arguments = children(part)
                builtin_arities = {'present': 1, 'absent': 1, 'length': 1, 'trim': 1, 'matches': 2}
                if callee.symbol.kind == 'builtin_function' and (
                        callee.symbol.name not in builtin_arities or
                        len(arguments) != builtin_arities[callee.symbol.name]):
                    r.error('E_COLLECTION_CALL', 'builtin has no admitted pure contract or wrong arity',
                            part, scope, [callee])
                if callee.symbol.kind != 'builtin_function' and len(arguments) != len(formals):
                    r.error('E_COLLECTION_CALL', 'collection calls require exact positional arity',
                            part, scope, [callee])
                bound = []
                for index, argument in enumerate(arguments):
                    if argument['node'] == 'argument' and first(argument, 'name'):
                        r.error('E_COLLECTION_CALL', 'collection helper calls require positional arguments',
                                argument, scope)
                    argument = children(argument)[-1] if argument['node'] == 'argument' else argument
                    contract = None
                    if index < len(formals):
                        from .semantics import TYPE_NODES
                        contract = r.declaration_type(callee, next(child for child in children(
                            formals[index]) if child['node'] in TYPE_NODES))
                    actual, lowered = typed_node(r, argument, scope, env, contract)
                    if contract:
                        require_type(r, actual, contract, scope, argument)
                    if callee.symbol.kind == 'builtin_function':
                        actual_carrier = canonical(r, actual_type(r, actual, scope, argument))
                        allowed = {'Text'} if callee.symbol.name in {'trim', 'matches'} else (
                            {'Text', 'Bytes', 'list', 'set', 'object'} if
                            callee.symbol.name == 'length' else None)
                        if allowed is not None and actual_carrier.symbol.name not in allowed:
                            r.error('E_COLLECTION_CALL', 'builtin argument has an incompatible type',
                                    argument, scope, [actual])
                    bound.append(lowered)
                current = call_result(r, callee, scope, env, part)
                tree = dict(kind='call', callee=selected(r, callee), arguments=bound,
                            value_type=selected(r, actual_type(r, current, scope, part)))
            else:
                r.error('E_COLLECTION_EXPRESSION', 'indexed expressions are not lowered yet',
                        part, scope)
        if not postfixes or postfixes[-1]['children'][0].get('text') != '(':
            bare_callable(current)
        return resolved, {**tree, 'span': node.get('span', {})}
    if kind == 'grouped':
        return typed_node(r, parts[0], scope, env, expected)
    if kind in {'comparison', 'negation', 'not_expr', 'plain_and', 'plain_or', 'open_and',
                'open_or', 'implication', 'conditional', 'list_literal', 'set_literal',
                'condition_block', 'authority_section'}:
        operands = []
        previous = None
        for index, child in enumerate(parts):
            child_expected = previous if kind == 'comparison' else None
            if kind == 'conditional' and index > 0:
                child_expected = expected or typed
            if kind in {'list_literal', 'set_literal'} and typed.args:
                child_expected = typed.args[0]
            previous, operand = typed_node(r, child, scope, env, child_expected)
            operands.append(operand)
        operators = [child['text'] for child in node['children'] if 'token' in child]
        return resolved, dict(kind=kind, operators=operators, operands=operands, **annotation)
    r.error('E_COLLECTION_EXPRESSION', 'typed lowering is not implemented for '+kind, node, scope)
