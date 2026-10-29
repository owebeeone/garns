"""Closed owner-package specializations with first-order pattern inclusion selection."""
from dataclasses import replace
from ..cst import scalar, reference_spine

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
    if ref.symbol.kind == 'dependent':
        return ('deferred', ref.symbol.uid, ref.instance, ())
    if id(ref) in active:
        r.error('E_SPECIALIZATION_PATTERN', 'recursive argument environment is not a '
                'first-order pattern', ref.symbol.node, ref.symbol.scope, [ref])
    active = active | {id(ref)}
    if (ref.symbol.kind == 'type' and ref.symbol.declared_type and
            'requires' not in tokens(ref.symbol.node)):
        with r.substitution.body():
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
        return {'module', 'instance'}
    if kind == 'component':
        return {'component', 'module'}
    if kind == 'policy':
        return {'policy', 'predicate'}
    if kind == 'role':
        return {'role', 'field'}
    return {kind}


def unify(pattern, actual, bindings, deferred=None):
    from .template_core import match_pattern
    def describe(node):
        if node[0] == 'variable':
            return ('variable', node[1], node[2])
        return ('node', node[:3], node[3])
    def allowed(pattern, actual):
        return actual[0] != 'variable' or kind_domain(actual[2]) <= kind_domain(pattern[2])
    def special(pattern, actual):
        if pattern[0] == 'deferred':
            if deferred is not None:
                deferred.append(pattern)
                return True
            return pattern == actual
        return None
    return match_pattern(pattern, actual, bindings, describe, lambda a,b: a == b, allowed, special)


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
                    from .conditions import LOCAL
                    from .template_core import syntax_identity
                    def guard_identity(candidate):
                        by_uid = {formal.uid: formal.name for formal in candidate.formals}
                        ordered = []
                        def visit(pattern):
                            if pattern[0] == 'variable':
                                if pattern[1] not in ordered:
                                    ordered.append(pattern[1])
                            else:
                                for part in pattern[3]:
                                    visit(part)
                        for pattern in candidate.patterns:
                            visit(pattern)
                        ordered.extend(uid for uid in by_uid if uid not in ordered)
                        names = [by_uid[uid] for uid in ordered if uid in by_uid]
                        return tuple(syntax_identity(clause, names) for clause in children(candidate.node, LOCAL))
                    if guard_identity(left) != guard_identity(right):
                        continue
                    r.attempt(r.error, 'E_DUPLICATE_SPECIALIZATION',
                              'equivalent specialization patterns for '+family.name,
                              right.node, right.members, [left, family])


def register_one(r, node, scope, path):
    from .templates import resolve_reference
    header = first(node, 'type_ref')
    view = reference_spine(header)
    if view is None or not view.steps or view.steps[-1].kind != 'application':
        r.error('E_SPECIALIZATION_FAMILY', 'specialization header requires an applied family',
                header or node, scope)
    application = view.steps[-1]
    family = resolve_reference(r, header, scope, {}, 'constraint', steps=view.steps[:-1])
    kinds = {'KW_MODULE': ('module','module_decl'), 'KW_WORLD':('world','world_decl'),
             'KW_TYPE':('type','alias_decl'), 'KW_INTENT':('intent','intent_decl'),
             'KW_RECORD':('record','record_decl'), 'KW_TRAIT':('trait','trait_decl'),
             'KW_VALUE':('value_type','value_decl'), 'KW_ALIAS':('name_alias','alias_template_decl'),
             'KW_BUILD':('build','build_decl'), 'KW_DEPLOYMENT':('deployment','deployment_decl'),
             'KW_CONCEPT':('concept','concept_decl'),
             'KW_RECIPE':('recipe','recipe_decl'), 'KW_PROFILE':('profile','profile_decl')}
    from .conditions import validate_clauses
    validate_clauses(node, specialization=True,
        error=lambda message, syntax: r.error('E_TEMPLATE_REQUIREMENT', message, syntax, scope))
    declared_kind, syntax_kind = next(kinds[c['token']] for c in node['children']
                                      if c.get('token') in kinds)
    if family.symbol.kind != declared_kind or not family.symbol.formals or family.instance:
        r.error('E_SPECIALIZATION_FAMILY', 'specialization needs a matching template family definition',
                header, scope, [family])
    if family.symbol.file != path:
        r.error('E_SPECIALIZATION_OWNER', 'this implementation requires candidates in the '
                'family owning package; imported aliases preserve ownership', node, scope, [family])
    pattern_nodes = list(application.arguments)
    if len(pattern_nodes) != len(family.symbol.formals):
        r.error('E_SPECIALIZATION_ARITY', 'specialization pattern must name every family parameter',
                header, scope, [family])
    named = dict(node='name', span=application.syntax['span'], children=[dict(
        token='NAME', text=family.symbol.name, span=application.syntax['span'])])
    fake = dict(node=syntax_kind, span=node['span'], children=[named])
    free = first(node, 'template_parameters')
    if free:
        fake['children'].append(free)
    fake['children'] += [c for c in node['children'] if c is not header and c is not free
                        and (c.get('node') or c.get('token') in {'KW_READ','KW_MUTATE'} or c.get('text') in {'=', ':'})]
    private = Scope(scope)
    r._collect(fake, private, path)
    candidate = private.names.pop(family.symbol.name).symbol
    candidate.family = family.symbol
    free_ids = {f.uid for f in candidate.formals}
    refs = pattern_arguments(r, family.symbol, pattern_nodes, candidate.members, {})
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
    unused = [f.name for f in candidate.formals if f.uid not in used and f.default is None]
    if unused:
        r.error('E_UNBOUND_SPECIALIZATION_PARAMETER', 'free parameters not deducible from '
                'pattern: '+', '.join(unused), node, candidate.members, candidate.formals)
    candidate.patterns = patterns
    candidate.pattern_nodes = tuple(pattern_nodes)
    family.symbol.specializations.append(candidate)


def pattern_arguments(r, family, syntax, scope, bindings, expected_bindings=None):
    """Use ordinary formal-aware formation for value-expression patterns.

    Earlier patterns provide declaration-time type context. At viability replay,
    actual family bindings supply context for a previously dependent empty list.
    Bare references remain deduction variables, not prematurely evaluated values.
    """
    from .templates import formal_argument, resolve_type
    from .template_core import bind_formals
    context = dict(bindings if expected_bindings is None else expected_bindings)
    def resolve(formal, node, supplied, index):
        reference = reference_spine(node)
        if 'value' in formal.flags and reference is None:
            ref = formal_argument(r, formal, node, scope, bindings, context)
        else:
            ref = resolve_type(r, node, scope, bindings, 'argument')
        ref = r.dereference(ref, scope, node)
        if ('value' in formal.flags and reference is not None
                and ref.symbol.kind not in {'parameter', 'dependent'}):
            # A fixed reference is not a deduction variable. Apply ordinary
            # expected-type/constant admission, including through aliases.
            ref = formal_argument(r, formal, node, scope, bindings, context)
        context[formal.uid] = ref
        return ref
    def arity(*unused):
        r.error('E_SPECIALIZATION_ARITY', 'specialization pattern must name every family parameter',
                family.node, scope, [family])
    from .creation_arguments import SubstitutionFailure
    def recover(error, formal, node, supplied, index):
        if not r.substitution.can_reject(error.dependent):
            raise error
        result = Ref(Symbol('<failed pattern>', 'dependent', node or family.node,
                     r.scope_file(scope), scope), substituted=error.dependent)
        if formal is not None:
            context[formal.uid] = result
        return result
    return bind_formals(family.formals, syntax, lambda formal: None, resolve, arity, arity,
        failure_types=(SubstitutionFailure,), recover=recover,
        inspect_extra=lambda node, index: resolve_type(r, node, scope, bindings, 'argument'))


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
    rejected = []
    def rejection(candidate, message, kind='pattern'):
        entry = dict(family=family.uid, candidate=candidate.uid, reason=message, kind=kind,
                     file=str(r.scope_file(scope)), line=node.get('span', {}).get('line', 1),
                     column=node.get('span', {}).get('column', 1),
                     arguments=[argument.identity() for argument in actuals],
                     instance=list(template.instance))
        rejected.append(entry)
    for candidate in family.specializations:
        bound_terms = {}
        deferred = []
        if not all(unify(a, b, bound_terms, deferred) for a, b in zip(candidate.patterns, patterns)):
            rejection(candidate, 'specialization pattern does not match')
            continue
        bindings = {key: value for key, value in template.env.items()
                    if key not in {f.uid for f in family.formals}}
        valid = True
        ordered = list(candidate.patterns)
        reason = 'substituted candidate requirement does not match'
        from .creation_arguments import SubstitutionFailure
        from .substitution_context import depends_on
        rollback = r.substitution.begin_effects(r,
            ('applications', 'resolutions', 'obligations', 'selection_trace', 'candidate_rejections'),
            ('references', 'graph_observer', 'condition_observer'))
        try:
            from .template_core import bind_formals
            def bind_candidate(formal, supplied, supplied_explicitly, index):
                nonlocal valid
                if supplied_explicitly:
                    actual = supplied
                else:
                    with r.substitution.interface(dependent=depends_on(
                            supplied, {f.name for f in candidate.formals}) or depends_on(
                            formal.constraint, {f.name for f in candidate.formals})):
                        from .templates import formal_argument
                        actual = formal_argument(r, formal, supplied, formal.constraint_scope,
                                                 bindings, bindings)
                if not matches_kind(formal, actual):
                    if not supplied_explicitly:
                        default_dependent = depends_on(supplied, {f.name for f in candidate.formals}) or depends_on(
                            formal.constraint, {f.name for f in candidate.formals})
                        with r.substitution.interface(dependent=default_dependent):
                            r.error('E_ARGUMENT_KIND', 'candidate default has the wrong kind for '+formal.name,
                                    supplied, candidate.members, [formal], dependent=default_dependent)
                    valid = False
                    bindings[formal.uid] = Ref(Symbol('<mismatched argument>', 'dependent', formal.node,
                        formal.file, formal.scope), substituted=actual.substituted)
                    return
                if formal.constraint:
                    with r.substitution.interface(dependent=depends_on(
                            formal.constraint, {f.name for f in candidate.formals})):
                        constraint = resolve_type(r, formal.constraint, formal.constraint_scope,
                                                  bindings, 'constraint')
                        if not compatible(r, actual, constraint, scope, node):
                            if not supplied_explicitly:
                                default_dependent = depends_on(supplied, {f.name for f in candidate.formals}) or depends_on(
                                    formal.constraint, {f.name for f in candidate.formals})
                                with r.substitution.interface(dependent=default_dependent):
                                    r.error('E_CONSTRAINT', 'candidate default does not satisfy '+formal.name,
                                            supplied, candidate.members, [formal], dependent=default_dependent)
                            valid = False
                            bindings[formal.uid] = Ref(Symbol('<mismatched argument>', 'dependent', formal.node,
                                formal.file, formal.scope), substituted=actual.substituted | constraint.substituted)
                            return
                bindings[formal.uid] = actual
            captured = {uid: replace(refs[value], substituted=refs[value].substituted |
                                    {r.substitution.current_token}) for uid, value in bound_terms.items()}
            def recover_default(error, formal, syntax, supplied, index):
                nonlocal valid
                with r.substitution.interface(dependent=True):
                    if not r.substitution.can_reject(error.dependent):
                        raise error
                valid = False
                placeholder = Ref(Symbol('<failed default>', 'dependent', syntax or formal.node,
                                  formal.file, formal.scope), substituted=error.dependent)
                bindings[formal.uid] = placeholder
                return placeholder
            bind_formals(candidate.formals, captured, lambda f: f.default,
                bind_candidate, lambda f: None, lambda: None,
                actual_for=lambda f, i: (f.uid in captured, captured.get(f.uid)),
                failure_types=(SubstitutionFailure,), recover=recover_default)
            if valid and deferred:
                with r.substitution.interface(dependent=True):
                    replayed = pattern_arguments(r, family, candidate.pattern_nodes,
                                                 candidate.members, bindings, template.env)
                    for index, (resolved, actual) in enumerate(zip(replayed, actuals)):
                        if term(r, resolved) != term(r, actual):
                            valid = False
                            break
                        if ('value' in family.formals[index].flags and
                                candidate.patterns[index][0] == 'deferred' and resolved.symbol.constant is not None):
                            ordered[index] = term(r, resolved)
            if valid:
                from .concepts import clauses
                with r.substitution.interface(dependent=True):
                    eligible = clauses(r, Ref(candidate, bindings, template.instance), scope, node)
                valid = eligible is not False
                if not valid:
                    reason = 'candidate requirement is false'
            if valid and candidate.kind == 'name_alias':
                target = children(candidate.node)[-1]
                with r.substitution.interface(dependent=depends_on(
                        target, {f.name for f in candidate.formals})):
                    r.dereference(Ref(candidate, bindings, template.instance), scope, node)
        except SubstitutionFailure as failure:
            valid = False
            reason = str(failure)
        finally:
            rollback()
        if valid:
            # Non-deduced value expressions now have canonical values. Preserve
            # deduction variables and type/member patterns; rank these evaluated
            # values with the same shared first-order ordering as literal values.
            matches.append((tuple(ordered), Ref(candidate, bindings, template.instance,
                                                   tuple(actuals), provenance=template.provenance,
                                                   substituted=template.substituted)))
        else:
            rejection(candidate, reason, 'substitution')
    r.candidate_rejections.extend(rejected)
    if not matches and not family.declaration_only:
        primary = tuple(('variable', formal.uid, next(iter(formal.flags)))
                        for formal in family.formals)
        from .concepts import clauses
        if clauses(r, template, scope, node) is not False:
            matches.append((primary, template))
        else:
            rejection(family, 'primary requirement is false', 'requirement')
    from .template_core import most_specific
    winners = most_specific(matches, subsumes)
    if not matches:
        detail = '; '.join(entry['reason'] for entry in rejected)
        r.error('E_NO_SPECIALIZATION', 'no matching implementation for '+family.name+
                (': '+detail if detail else ''),
                node, scope, [family, *family.specializations],
                dependent=frozenset().union(*(argument.substituted for argument in actuals)))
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
