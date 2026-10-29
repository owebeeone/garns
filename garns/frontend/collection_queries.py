"""Inner equijoins with declared unique-right proofs and direct key lineage."""
from .collection_types import (RELATIONS, actual_type, fields, field_type, require_type,
                               selected, type_key, typed_expression, typed_node, unique_keys)
from .model import Ref, Scope, Symbol, children, first, spelling, tokens
from ..cst import scalar, static_names, boolean_chain


def relation(r, path, scope, env):
    from .semantics import expression
    ref = r.dereference(expression(r, path, scope, env), scope, path)
    if ref.symbol.kind not in RELATIONS:
        r.error('E_COLLECTION_FROM', 'from/join needs a source, view or governed resource',
                path, scope, [ref])
    return ref


def bind(r, scope, name, ref, node):
    from .semantics import local
    if name in scope.names:
        r.error('E_COLLECTION_ALIAS', 'duplicate relation alias '+name, node, scope)
    return local(scope, name, node, ref)


def origin(node, bindings, default):
    path = static_names(node)
    if not path:
        return None
    if path[0] in bindings:
        alias, path = path[0], path[1:]
    else:
        alias = default
    if not path and bindings[alias].symbol.kind == 'target':
        path = ('@identity',)
    return alias, path


def keys(r, ref, alias, scope, node):
    declared = unique_keys(r, ref, scope, node)
    if ref.symbol.kind == 'target':
        declared = [*declared, (('@identity',),)]
    return [frozenset((alias, path) for path in key) for key in declared]


def equations(r, node, scope):
    node = scalar(node)
    chain = boolean_chain(node)
    if chain is not None:
        if any(operator != 'and' for operator in chain[1]):
            r.error('E_COLLECTION_JOIN', 'join needs conjunctions of field equality predicates', node, scope)
        return [equation for operand in chain[0] for equation in equations(r, operand, scope)]
    if node['node'] == 'grouped':
        return equations(r, children(node)[0], scope)
    if node['node'] in {'plain_and', 'open_and'}:
        return [item for child in children(node) for item in equations(r, child, scope)]
    operators = [child['text'] for child in node.get('children', []) if 'token' in child]
    if node['node'] != 'comparison' or operators != ['=='] or len(children(node)) != 2:
        r.error('E_COLLECTION_JOIN', 'join needs conjunctions of field equality predicates',
                node, scope)
    return [children(node)]


def check_join(r, node, scope, env, bindings, default, safe_keys):
    path = first(node, 'path')
    right = relation(r, path, scope, env)
    alias = spelling(node)
    if alias in bindings:
        r.error('E_COLLECTION_ALIAS', 'duplicate relation alias '+alias, node, scope)
    previous = set(bindings)
    bindings[alias] = right
    bind(r, scope, alias, right, node)
    predicate = children(node)[-1]
    right_columns, left_columns, comparisons = set(), set(), []
    for left_node, right_node in equations(r, predicate, scope):
        left_origin = origin(left_node, bindings, default)
        right_origin = origin(right_node, bindings, default)
        if left_origin and left_origin[0] == alias:
            left_node, right_node = right_node, left_node
            left_origin, right_origin = right_origin, left_origin
        if (not left_origin or not right_origin or left_origin[0] not in previous or
                right_origin[0] != alias or not left_origin[1] or not right_origin[1]):
            r.error('E_COLLECTION_JOIN', 'join equality must pair left and right row fields',
                    predicate, scope)
        left = actual_type(r, typed_expression(r, left_node, scope, env), scope, left_node)
        value = actual_type(r, typed_expression(r, right_node, scope, env), scope, right_node)
        if type_key(r, left) != type_key(r, value):
            r.error('E_COLLECTION_JOIN_TYPE', 'join keys have different nominal types or resources',
                    predicate, scope, [left, value])
        left_columns.add(left_origin)
        right_columns.add(right_origin)
        comparisons.append(dict(left=dict(alias=left_origin[0], path=list(left_origin[1])),
                                right=dict(alias=alias, path=list(right_origin[1])),
                                value_type=selected(r, left)))
    right_keys = keys(r, right, alias, scope, node)
    proof = next((key for key in right_keys if key <= right_columns), None)
    if not proof:
        r.error('E_COLLECTION_JOIN_UNIQUE', 'join must cover a complete unconditional right key',
                node, scope, [right])
    one_to_one = any(key <= left_columns for key in safe_keys)
    if one_to_one:
        safe_keys.extend(right_keys)
    return dict(kind='inner', relation=selected(r, right), alias=alias,
                equalities=comparisons, right_unique_key=sorted(path for _, path in proof),
                left_unique=one_to_one)


def projected_origin(node, suffix, bindings, default):
    source = origin(node, bindings, default)
    if source is None:
        return None
    alias, path = source
    if path == ('@identity',) and suffix:
        return None
    return alias, path + suffix


def query_expression(r, node, scope, env, output=None, output_key=()):
    """Return a projection contract and proof facts; never a generic/unresolved IR."""
    inner = Scope(scope, scope.owner)
    path = first(node, 'path')
    target = relation(r, path, inner, env)
    named = first(node, 'name')
    alias = tokens(named)[0] if named else 'row'
    bindings = {alias: target}
    row = bind(r, inner, alias, target, node)
    inner.implicit_row = row
    safe_keys = keys(r, target, alias, inner, node)
    joins = []
    for child in children(node, 'join_clause'):
        joins.append(check_join(r, child, inner, env, bindings, alias, safe_keys))
    projected = first(node, 'projections')
    if output and not projected:
        r.error('E_COLLECTION_PROJECTION', 'view requires an explicit show projection', node, scope)
    expressions = []
    for child in children(node):
        if child['node'] in {'path', 'name', 'join_clause', 'projections'}:
            continue
        if child['node'] in {'ordering', 'paging'}:
            if output:
                r.error('E_COLLECTION_QUERY', 'view ordering/paging is outside the initial subset',
                        child, scope)
            from .semantics import expression
            expression(r, child, inner, env)
        else:
            actual, tree = typed_node(r, child, inner, env)
            require_type(r, actual, r.builtins.names['Boolean'], inner, child)
            expressions.append(tree)
    if output and any(c.get('text') == 'bounded' for c in node['children']):
        r.error('E_COLLECTION_QUERY', 'view bounds are outside the initial subset', node, scope)
    projection = Symbol('<collection projection>', 'projection_row', node,
                        scope.owner.file, scope, alias=target)
    projection.members = Scope(scope, projection)
    declared = fields(r, output) if output else set()
    mapped, typed_projection = {}, []
    for item in children(projected, 'projection_item') if projected else []:
        label = static_names(first(item, 'path'))
        if label is None or len(label) != 1 or label[0] in mapped:
            r.error('E_COLLECTION_PROJECTION', 'projection labels must be distinct output fields',
                    item, inner)
        name = label[0]
        if output and name not in declared:
            r.error('E_COLLECTION_PROJECTION', 'projection contains undeclared output field '+name,
                    item, inner)
        rhs = children(item)[-1]
        expected = field_type(r, output, label, inner, item) if output else None
        actual, tree = typed_node(r, rhs, inner, env, expected)
        if expected:
            require_type(r, actual, expected, inner, rhs, 'E_COLLECTION_PROJECTION_TYPE')
        mapped[name] = rhs
        typed = actual_type(r, actual, inner, rhs)
        projection.members.names[name] = Ref(Symbol(name, 'field', item, scope.owner.file,
                                                   projection.members, alias=expected or typed))
        typed_projection.append(dict(field=name, expression=tree, value_type=selected(r, 
            expected or typed)))
    if output and set(mapped) != declared:
        missing = ', '.join(sorted(declared - set(mapped)))
        r.error('E_COLLECTION_PROJECTION', 'projection is missing output fields: '+missing,
                node, inner)
    origins = set()
    for path in output_key:
        origin_path = projected_origin(mapped[path[0]], path[1:], bindings, alias)
        if origin_path:
            origins.add(origin_path)
    proof = next((key for key in safe_keys if key <= origins), None)
    if output and not proof:
        r.error('E_COLLECTION_KEY_PRESERVATION', 'output key does not preserve a proven input key',
                node, inner)
    evidence = dict(from_relation=selected(r, target), alias=alias, joins=joins,
                    filters=expressions, projection=typed_projection,
                    key_preservation=[dict(alias=name, path=list(path))
                                      for name, path in sorted(proof or ())])
    return Ref(projection) if projected else target, evidence
