"""Closed owner-package specializations with first-order pattern inclusion selection."""
from copy import deepcopy

from .model import Ref, Scope, Symbol, children, first, spelling, tokens


def _kind(ref):
    return next(iter(ref.symbol.flags)) if ref.symbol.kind == 'parameter' else ref.symbol.kind


def dependent(ref, seen=None):
    seen = set() if seen is None else seen
    if id(ref) in seen:
        return False
    seen.add(id(ref))
    return (ref.symbol.kind in {'parameter', 'dependent'} or
            any(dependent(a, seen) for a in ref.args) or
            any(dependent(a, seen) for a in ref.env.values()))


def term(r, ref, variables=frozenset(), active=frozenset()):
    from .templates import resolve_type
    ref = r.dereference(ref, ref.symbol.scope, ref.symbol.node)
    if ref.symbol.uid in variables:
        return ('variable', ref.symbol.uid, _kind(ref))
    if id(ref) in active:
        r.error('E_SPECIALIZATION_PATTERN', 'recursive argument environment is not a '
                'first-order pattern', ref.symbol.node, ref.symbol.scope, [ref])
    active = active | {id(ref)}
    if (ref.symbol.kind == 'type' and ref.symbol.declared_type and
            'requires' not in tokens(ref.symbol.node)):
        return term(r, resolve_type(r, ref.symbol.declared_type, ref.symbol.members, ref.env,
                                    'constraint'), variables, active)
    arguments = tuple(term(r, a, variables, active) for a in ref.args)
    # A member of a parameterized owner retains that owner's substituted arguments.
    bindings = tuple(('constructor', '<binding>'+uid, (),
                      (term(r, value, variables, active),))
                     for uid, value in sorted(ref.env.items()))
    return ('constructor', ref.symbol.uid, ref.instance, arguments + bindings)


def kind_domain(kind):
    from .model import TYPE_KINDS
    if kind == 'type':
        return TYPE_KINDS | {'type'}
    if kind == 'module':
        return {'module', 'assembly', 'instance'}
    if kind == 'component':
        return {'component', 'module'}
    if kind == 'policy':
        return {'policy', 'predicate'}
    if kind == 'role':
        return {'role', 'field'}
    return {kind}


def unify(pattern, actual, bindings):
    if pattern[0] == 'variable':
        if actual[0] == 'variable' and not kind_domain(actual[2]) <= kind_domain(pattern[2]):
            return False
        key = pattern[1]
        if key in bindings:
            return bindings[key] == actual
        bindings[key] = actual
        return True
    return (actual[0] == 'constructor' and pattern[:3] == actual[:3] and
            len(pattern[3]) == len(actual[3]) and
            all(unify(a, b, bindings) for a, b in zip(pattern[3], actual[3])))


def subsumes(general, specific):
    bound = {}
    return len(general) == len(specific) and all(
        unify(a, b, bound) for a, b in zip(general, specific))


def _pattern_ref_map(r, refs):
    result = {}
    visited = set()
    def visit(ref):
        if id(ref) in visited:
            return
        visited.add(id(ref))
        result[term(r, ref)] = ref
        for child in (*ref.args, *ref.env.values()):
            visit(child)
    for ref in refs:
        visit(ref)
    return result


def register_specializations(r):
    for node, scope, path in r.pending_specializations:
        r.attempt(register_one, r, node, scope, path)
    for family in list(r.symbols):
        for index, left in enumerate(family.specializations):
            for right in family.specializations[index + 1:]:
                if (subsumes(left.patterns, right.patterns) and
                        subsumes(right.patterns, left.patterns)):
                    r.attempt(r.error, 'E_DUPLICATE_SPECIALIZATION',
                              'equivalent specialization patterns for '+family.name,
                              right.node, right.members, [left, family])


def register_one(r, node, scope, path):
    from .templates import resolve_type
    header = first(node, 'type_ref')
    segments = children(header, 'type_segment')
    arguments = first(segments[-1], 'type_arguments')
    bare = deepcopy(header)
    last = children(bare, 'type_segment')[-1]
    last['children'] = [n for n in last['children'] if n.get('node') != 'type_arguments']
    family = resolve_type(r, bare, scope, {}, 'constraint')
    declared_kind = 'world' if any(c.get('token') == 'KW_WORLD'
                                  for c in node['children']) else 'module'
    if family.symbol.kind != declared_kind or not family.symbol.formals or family.instance:
        r.error('E_SPECIALIZATION_FAMILY', 'specialization needs a module family definition',
                header, scope, [family])
    if family.symbol.file != path:
        r.error('E_SPECIALIZATION_OWNER', 'this implementation requires candidates in the '
                'family owning package; imported aliases preserve ownership', node, scope, [family])
    pattern_nodes = children(arguments) if arguments else []
    if len(pattern_nodes) != len(family.symbol.formals):
        r.error('E_SPECIALIZATION_ARITY', 'specialization pattern must name every family parameter',
                header, scope, [family])
    named = dict(node='name', span=segments[-1]['span'], children=[dict(
        token='NAME', text=family.symbol.name, span=segments[-1]['span'])])
    fake = dict(node=declared_kind+'_decl', span=node['span'], children=[named])
    free = first(node, 'template_parameters')
    if free:
        fake['children'].append(free)
    fake['children'] += children(node, 'base_spec') + children(node, 'module_body')
    private = Scope(scope)
    r._collect(fake, private, path)
    candidate = private.names.pop(family.symbol.name).symbol
    candidate.family = family.symbol
    free_ids = {f.uid for f in candidate.formals}
    refs = [resolve_type(r, pattern, candidate.members, {}, 'argument')
            for pattern in pattern_nodes]
    from .templates import matches_kind
    for original, supplied in zip(family.symbol.formals, refs):
        if not matches_kind(original, supplied):
            r.error('E_SPECIALIZATION_KIND', 'pattern changes the kind of '+original.name,
                    header, candidate.members, [original, supplied])
    patterns = tuple(term(r, ref, free_ids) for ref in refs)
    used = set()
    def vars_in(pattern):
        if pattern[0] == 'variable':
            used.add(pattern[1])
        else:
            for part in pattern[3]:
                vars_in(part)
    for pattern in patterns:
        vars_in(pattern)
    if free_ids != used:
        unused = [f.name for f in candidate.formals if f.uid not in used]
        r.error('E_UNBOUND_SPECIALIZATION_PARAMETER', 'free parameters not deducible from '
                'pattern: '+', '.join(unused), node, candidate.members, candidate.formals)
    candidate.patterns = patterns
    family.symbol.specializations.append(candidate)


def expected_surface(r, formal, actuals, outer_env):
    from .templates import resolve_type
    if not formal.constraint:
        return None
    env = {**outer_env, **{f.uid: value for f, value in zip(formal.formals, actuals)}}
    return resolve_type(r, formal.constraint, formal.constraint_scope, env, 'constraint')


def _dependent_application(r, template, actuals, node, scope):
    alias = None
    if template.symbol.kind == 'parameter' and 'family' in template.symbol.flags:
        alias = expected_surface(r, template.symbol, actuals, template.env)
    for formal, env in template.family_contracts:
        alias = expected_surface(r, formal, actuals, env) or alias
    result = r.deferred(template, '<selected specialization>', node, scope)
    result.symbol.alias = alias
    result.symbol.flags.add('module')
    result.args = tuple(actuals)
    return result


def select(r, template, actuals, node, scope):
    from .templates import compatible, matches_kind, resolve_type
    family = template.symbol
    if (family.kind == 'parameter' and 'family' in family.flags or
            any(dependent(ref) for ref in actuals)):
        return _dependent_application(r, template, actuals, node, scope)
    patterns = [term(r, arg) for arg in actuals]
    refs = _pattern_ref_map(r, actuals)
    matches = []
    for candidate in family.specializations:
        bound_terms = {}
        if not all(unify(a, b, bound_terms) for a, b in zip(candidate.patterns, patterns)):
            continue
        bindings = {}
        valid = True
        for formal in candidate.formals:
            actual = refs[bound_terms[formal.uid]]
            if not matches_kind(formal, actual):
                valid = False
                break
            if formal.constraint:
                constraint = resolve_type(r, formal.constraint, formal.constraint_scope,
                                          bindings, 'constraint')
                if not compatible(r, actual, constraint, scope, node):
                    valid = False
                    break
            bindings[formal.uid] = actual
        if valid:
            matches.append((candidate.patterns, Ref(candidate, bindings, template.instance,
                                                   tuple(actuals), provenance=template.provenance)))
    if not family.declaration_only:
        primary = tuple(('variable', formal.uid, next(iter(formal.flags)))
                        for formal in family.formals)
        matches.append((primary, template))
    winners = [item for item in matches if all(item is other or
               subsumes(other[0], item[0]) and not subsumes(item[0], other[0])
               for other in matches)]
    if not matches:
        r.error('E_NO_SPECIALIZATION', 'no matching implementation for '+family.name,
                node, scope, [family, *family.specializations])
    if len(winners) != 1:
        r.error('E_SPECIALIZATION_AMBIGUOUS', 'no unique most-specific specialization for '+
                family.name, node, scope, [ref for _, ref in matches])
    selected = winners[0][1]
    for formal, outer_env in template.family_contracts:
        expected = expected_surface(r, formal, actuals, outer_env)
        if expected and not compatible(r, selected, expected, scope, node):
            r.error('E_FAMILY_RESULT_SURFACE', 'selected family result does not satisfy '+
                    formal.name+' contract', node, scope, [formal, selected, expected])
    trace = dict(family=family.uid, selected=selected.symbol.uid,
                 file=str(r.scope_file(scope)),
                 line=node.get('span', {}).get('line', 1),
                 arguments=[ref.symbol.uid for ref in actuals])
    if trace not in r.selection_trace:
        r.selection_trace.append(trace)
    return selected


def match_family(r, formal, actual, node, scope):
    actual = r.dereference(actual, scope, node)
    supplied = actual.symbol.formals
    is_parameter = actual.symbol.kind == 'parameter' and 'family' in actual.symbol.flags
    if not (is_parameter or actual.symbol.kind == 'module' and supplied and
            not actual.instance and not all(f.uid in actual.env for f in supplied)):
        r.error('E_FAMILY_ARGUMENT_KIND', formal.name+' expects a family, not a module instance',
                node, scope, [formal, actual])
    if len(supplied) != len(formal.formals):
        r.error('E_FAMILY_SIGNATURE', 'family parameter count differs for '+formal.name,
                node, scope, [formal, actual])
    for need, provided in zip(formal.formals, supplied):
        if need.flags != provided.flags or bool(need.default) != bool(provided.default):
            r.error('E_FAMILY_SIGNATURE', 'family parameter kind/default differs for '+need.name,
                    node, scope, [need, provided])
        # Conservative signature rule: no unpromised stronger constraints.
        if provided.constraint and not need.constraint:
            r.error('E_FAMILY_SIGNATURE', 'supplied family has an unpromised stronger constraint',
                    node, scope, [need, provided])
        if provided.constraint and tokens(provided.constraint) != tokens(need.constraint):
            r.error('E_FAMILY_SIGNATURE', 'family constraints need an explicit compatibility proof',
                    node, scope, [need, provided])
    return actual
