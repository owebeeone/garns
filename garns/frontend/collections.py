"""Collection analysis and dependency assertions over exact selected references.

Only concrete checked relations emit lowering evidence. Definition-time generic checks
remain explicit obligations; they are never represented as instantiated relation IR.
"""
from contextlib import contextmanager

from .collection_queries import query_expression
from .collection_types import (RELATIONS, collection_key, selected, shape, typed_expression,
                               unbound, value_type, typed_node, data_shape, data_contracts)
from .model import Ref, children, first, tokens
from ..cst import declaration_clause, declared_syntax, static_names


DEPENDENCY_CALLABLES = {'policy', 'predicate', 'function', 'derived', 'query', 'question'}


def context_root(ref):
    return (ref.symbol.kind == 'context' or
            ref.symbol.kind == 'host' and tokens(ref.symbol.node)[:2] == ['requires', 'context'])


def pure_port(ref):
    return ref.symbol.kind == 'host' and tokens(ref.symbol.node)[:2] == ['requires', 'pure']


def same_collection_contract(r, actual, expected, scope, node):
    from .collection_types import field_type
    from .templates import compatible
    if actual.symbol.kind != expected.symbol.kind:
        return False
    if 'contextual' in actual.symbol.flags and 'contextual' not in expected.symbol.flags:
        return False
    def paths(ref):
        key = declaration_clause(ref.symbol.node, 'collection_key')
        return tuple(r.static_path(path, scope, 'collection key', 'E_COLLECTION_KEY')
                     for path in children(first(key, 'path_list')))
    actual_paths, expected_paths = paths(actual), paths(expected)
    if actual_paths != expected_paths:
        return False
    if unbound(actual) or unbound(expected):
        r.deferred(actual, '<collection contract types>', node, scope)
        return True
    for path in actual_paths:
        left = field_type(r, actual, path, scope, node)
        right = field_type(r, expected, path, scope, node)
        if not (compatible(r, left, right, scope, node) and
                compatible(r, right, left, scope, node)):
            return False
    return True


def observe(r, ref, scope, node):
    if not r.dependency_captures:
        return
    if r.collection_active and ref.symbol.kind in {'operation', 'method', 'recipe'}:
        r.error('E_COLLECTION_CALL', 'collection expressions cannot invoke effectful callables',
                node, scope, [ref])
    if ref.role_owner:
        observe(r, ref.role_owner, scope, node)
    if context_root(ref) or pure_port(ref):
        r.dependency_captures[-1][ref.identity()] = ref
        return
    ref = value_type(r, ref, scope, node) or ref
    ref = r.dereference(ref, scope, node)
    if ref.symbol.kind in RELATIONS | DEPENDENCY_CALLABLES or context_root(ref):
        r.dependency_captures[-1][ref.identity()] = ref


@contextmanager
def capture(r):
    roots = {}
    r.dependency_captures.append(roots)
    try:
        yield roots
    finally:
        r.dependency_captures.pop()


@contextmanager
def frames(r, ref):
    from .composition import owner_instance
    selected_refs = [ref]
    lexical = ref.symbol.scope
    while lexical:
        if lexical.owner:
            selected_refs.append(Ref(lexical.owner, ref.env, owner_instance(r, ref, lexical.owner),
                                     provenance=ref.provenance))
        lexical = lexical.parent
    r.active_refs.extend(reversed(selected_refs))
    try:
        yield
    finally:
        del r.active_refs[-len(selected_refs):]


def writable(r, ref, scope, node):
    if not ref:
        return
    if ref.role_owner:
        writable(r, ref.role_owner, scope, node)
    ref = r.dereference(ref, scope, node)
    ref = value_type(r, ref, scope, node) or ref
    ref = r.dereference(ref, scope, node)
    if ref.symbol.kind in {'source', 'view'}:
        r.error('E_COLLECTION_READ_ONLY', 'source/view relations cannot be mutation targets',
                node, scope, [ref])
    if ref.symbol.kind == 'projection_row' and ref.symbol.alias:
        writable(r, ref.symbol.alias, scope, node)


def callable_dependencies(r, ref):
    from .semantics import TYPE_NODES, callable_scope, expression
    with frames(r, ref), capture(r) as roots:
        scope = callable_scope(r, ref)
        for child in children(ref.symbol.node):
            if child is ref.symbol.declared_type or child['node'] in TYPE_NODES | {'name', 'parameters', 'template_parameters'}:
                continue
            expression(r, child, scope, ref.env)
    return roots


def closure(r, roots, scope, node, active=frozenset()):
    result = {}
    for key, ref in roots.items():
        if key in active:
            r.error('E_COLLECTION_CYCLE', 'cyclic collection/helper dependency', node, scope,
                    [ref])
        if ref.symbol.kind not in DEPENDENCY_CALLABLES and not pure_port(ref):
            result[key] = ref
        nested = {}
        if ref.symbol.kind in {'source', 'view'}:
            analysis = check_collection(r, ref)
            nested = analysis['direct'] if analysis else {}
        elif ref.symbol.kind in DEPENDENCY_CALLABLES:
            nested = callable_dependencies(r, ref)
        if nested:
            result.update(closure(r, nested, scope, node, active | {key}))
    return result


def assertion(r, ref, clause, inferred):
    if clause is None:
        return []
    scope = ref.symbol.members or ref.symbol.scope
    declared = {}
    for path in children(clause, 'path'):
        names = static_names(path)
        if names is None:
            r.error('E_DEPENDS_ROOT', 'depends needs a plain root reference', path, scope)
        root = r.dereference(r.resolve_path(names, scope, ref.env, path), scope, path)
        if root.symbol.kind not in RELATIONS | DEPENDENCY_CALLABLES and not context_root(root):
            r.error('E_DEPENDS_ROOT', 'depends needs a relation, context or callable root',
                    path, scope, [root])
        declared[root.identity()] = root
    covered = closure(r, declared, scope, clause)
    missing = [root for key, root in inferred.items() if key not in covered]
    if missing:
        r.error('E_DEPENDS_MISSING', 'depends omits inferred roots: '+
                ', '.join(sorted({root.symbol.name for root in missing})), clause, scope, missing)
    return [selected(r, root) for root in declared.values()]


def dependency_evidence(r, roots):
    return [dict(root=selected(r, root), category='context' if context_root(root)
                 else 'resource' if root.symbol.kind == 'target' else root.symbol.kind)
            for _, root in sorted(roots.items(), key=lambda item: repr(item[0]))]


def lower_helpers(r, roots, seen=None):
    """Carry reachable concrete helper bodies, so lowering never reopens a template CST."""
    from .semantics import TYPE_NODES, callable_scope
    from .collection_types import actual_type, require_type
    seen = set() if seen is None else seen
    result = []
    for key, ref in roots.items():
        if key in seen or not (ref.symbol.kind in DEPENDENCY_CALLABLES or pure_port(ref)):
            continue
        seen.add(key)
        if unbound(ref):
            r.error('E_COLLECTION_HELPER', 'collection helper is not fully instantiated',
                    ref.symbol.node, ref.symbol.members, [ref])
        if ref.symbol.kind in {'query', 'question'}:
            r.error('E_COLLECTION_HELPER', 'read declarations cannot be scalar collection helpers',
                    ref.symbol.node, ref.symbol.members, [ref])
        with frames(r, ref), capture(r) as dependencies:
            scope = callable_scope(r, ref)
            parameters = []
            for parameter in children(first(ref.symbol.node, 'parameters') or {}, 'parameter'):
                typed = declared_syntax(parameter)
                parameters.append(dict(name=tokens(first(parameter, 'name'))[0],
                                       value_type=selected(r, r.declaration_type(ref, typed))))
            if pure_port(ref):
                result.append(dict(symbol=selected(r, ref), parameters=parameters,
                                   result_type=selected(r, r.value_type(ref, scope, ref.symbol.node)),
                                   host_port=dict(binding_required=True, pure=True,
                                                  implementation_revision_required=True)))
                continue
            expressions = [child for child in children(ref.symbol.node) if
                           child is not ref.symbol.declared_type and child['node'] not in TYPE_NODES | {
                               'name', 'parameters', 'template_parameters'}]
            if len(expressions) != 1:
                r.error('E_COLLECTION_HELPER', 'helper requires one lowerable expression body',
                        ref.symbol.node, scope)
            resolved, body = typed_node(r, expressions[0], scope, ref.env)
            if ref.symbol.kind in {'policy', 'predicate'}:
                require_type(r, resolved, r.builtins.names['Boolean'], scope, expressions[0])
            result.append(dict(symbol=selected(r, ref), parameters=parameters, body=body,
                               result_type=selected(r, actual_type(r, resolved, scope, expressions[0]))))
        result.extend(lower_helpers(r, dependencies, seen))
    return result


def check_collection(r, ref):
    key = ref.identity()
    if key in r.collection_active:
        r.error('E_COLLECTION_CYCLE', 'cyclic source/view dependency at '+ref.symbol.name,
                ref.symbol.node, ref.symbol.members, [ref])
    if key in r.collection_cache:
        return r.collection_cache[key]
    scope = ref.symbol.members
    if unbound(ref):
        r.deferred(ref, '<concrete collection analysis>', ref.symbol.node, scope)
        return None
    r.collection_active.add(key)
    try:
        with frames(r, ref):
            output = shape(r, ref, scope, ref.symbol.node)
            if not output:
                return None
            data_shape(r, output, scope, ref.symbol.node)
            key_paths = collection_key(r, ref, scope)
            direct = {}
            inferred = {}
            evidence = dict(relation=selected(r, ref), output=selected(r, output),
                            key=[list(path) for path in key_paths], read_only=True,
                            analysis='concrete', contextual='contextual' in ref.symbol.flags)
            declared_output = r.declaration_type(ref, ref.symbol.declared_type)
            evidence['declared_output'] = selected(r, declared_output)
            evidence['data_contracts'] = data_contracts(r, declared_output, scope, ref.symbol.node)
            if ref.symbol.kind == 'source':
                evidence['provider'] = dict(binding_required=True, complete_snapshots=True,
                                           port=selected(r, ref), contract='snapshot-change-handoff')
                binding = dict(kind='source provider requirement', name=ref.symbol.name,
                               relation=selected(r, ref), file=str(ref.symbol.file),
                               line=ref.symbol.node['span']['line'])
                if binding not in r.external_bindings:
                    r.external_bindings.append(binding)
            else:
                block = first(ref.symbol.node, 'query_block')
                queries = children(block) if block else []
                if len(queries) != 1 or queries[0]['node'] != 'query_clauses':
                    r.error('E_COLLECTION_QUERY', 'view requires one from query in this subset',
                            block or ref.symbol.node, scope)
                with capture(r) as direct:
                    authorities = []
                    for authority in children(ref.symbol.node, 'authority_section'):
                        _, tree = typed_node(r, authority, scope, ref.env)
                        authorities.append(tree)
                    _, query = query_expression(r, queries[0], scope, ref.env, output, key_paths)
                inferred = closure(r, direct, scope, ref.symbol.node)
                contexts = [root for root in inferred.values() if context_root(root)]
                if contexts and 'contextual' not in ref.symbol.flags:
                    r.error('E_VIEW_CONTEXT', 'view reads caller context and must be contextual',
                            ref.symbol.node, scope, contexts)
                evidence['query'] = query
                evidence['authorities'] = authorities
                evidence['helpers'] = lower_helpers(r, direct)
                evidence['asserted_dependencies'] = assertion(
                    r, ref, first(ref.symbol.node, 'depends_clause'), inferred)
            evidence['direct_dependencies'] = dependency_evidence(r, direct)
            evidence['dependency_closure'] = dependency_evidence(r, inferred)
            evidence['fully_instantiated'] = not any(unbound(root) for root in inferred.values())
            if not evidence['fully_instantiated']:
                r.deferred(ref, '<resolved collection dependencies>', ref.symbol.node, scope)
                return None
            result = dict(direct=direct, closure=inferred, evidence=evidence)
            r.collection_cache[key] = result
            r.relation_checks.append(evidence)
            return result
    finally:
        r.collection_active.discard(key)


def check_read(r, ref):
    from .semantics import callable_scope, expression
    scope = callable_scope(r, ref)
    body = first(ref.symbol.node, 'read_body')
    before = len(r.diagnostics)
    with capture(r) as direct:
        expression(r, body, scope, ref.env)
    if len(r.diagnostics) != before:
        return
    if unbound(ref):
        if first(body, 'depends_clause'):
            r.deferred(ref, '<instantiated read dependencies>', body, scope)
        return
    inferred = closure(r, direct, scope, body)
    if ref.symbol.kind == 'question' and any(root.symbol.kind in {'source', 'view'}
                                           for root in inferred.values()):
        words = tokens(body)
        from .semantics import descendants
        selections = [node for node in descendants(body) if node.get('node') in {
            'query_selection', 'query_clauses'}]
        if len(selections) != 1 or any(word in {'first_of', 'union'} for word in words):
            r.error('E_COLLECTION_LIVE_BOUND', 'composite live collection reads are not admitted',
                    body, scope)
        bounds = [words[index + 1] for index, word in enumerate(words[:-1]) if word == 'bounded']
        if not bounds or any(not bound.isdigit() or int(bound) <= 0 for bound in bounds):
            r.error('E_COLLECTION_LIVE_BOUND', 'live collection reads require a positive bounded limit',
                    body, scope)
    asserted = assertion(r, ref, first(body, 'depends_clause'), inferred)
    # Existing query analysis is not upgraded into a complete typed relational IR here.
    evidence = dict(read=selected(r, ref), direct_dependencies=dependency_evidence(r, direct),
                    dependency_closure=dependency_evidence(r, inferred),
                    asserted_dependencies=asserted,
                    fully_instantiated=not unbound(ref) and not any(
                        unbound(root) for root in inferred.values()))
    if evidence not in r.read_dependencies:
        r.read_dependencies.append(evidence)
