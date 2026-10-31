"""Positional template application, dependent substitution and bounded structural constraints."""
from dataclasses import replace
from ..cst import scalar, reference_spine, call_arguments

from .model import (CALLABLE_KINDS, TYPE_KINDS, ArgumentSite, Ref, Scope, Symbol, children, first,
                    spelling, tokens)


def expression_type(resolver, node, scope, env):
    from .semantics import expression
    return expression(resolver, node, scope, env)


def reference_head(r, name, scope, env, node, *, bracketed=False):
    """Look up lexical values/families before the retained identity constructor.

    A selected component is not an indexable value or a template definition.
    The existing identity[identity.Resource] idiom permits that component name
    beside the builtin constructor. Ordinary local values still shadow it.
    """
    ref = r.lookup(name, scope, env, node)
    if name == 'identity' and bracketed:
        from .composition import selected
        if selected(r, r.dereference(ref, scope, node)):
            return r.builtins.names['identity']
    return ref


def resolve_type(r, node, scope, env, purpose):
    result = _resolve_type(r, node, scope, env, purpose)
    if getattr(r, 'references', None):
        r.references.typed(result)
    return result


def _resolve_type(r, node, scope, env, purpose):
    if node is None:
        r.error('E_TYPE', 'missing type/argument syntax', {}, scope)
    node = scalar(node)
    kind = node['node']
    if kind == 'grouped' and len(children(node)) == 1:
        return resolve_type(r, children(node)[0], scope, env, purpose)
    if kind in {'type_expr', 'argument_type_expr'}:
        arguments = tuple(resolve_type(r, part, scope, env, purpose) for part in children(node))
        symbol = Symbol('type_union', 'type_expression', node, r.scope_file(scope), scope)
        return Ref(symbol, env, args=arguments)
    if kind in {'prefix_optional', 'argument_optional', 'optional_generic', 'type_union', 'type_atom'}:
        optional_parts = children(node)
        if kind == 'optional_generic':
            optional_parts = children(optional_parts[0])
            if len(optional_parts) != 1:
                r.error('E_ARITY', 'optional expects exactly one type argument', node, scope)
        if kind == 'prefix_optional' and len(optional_parts) == 1:
            grouped = scalar(optional_parts[0])
            if grouped.get('node') == 'list_literal':
                optional_parts = children(grouped)
                if len(optional_parts) != 1:
                    r.error('E_ARITY', 'optional expects exactly one type argument', node, scope)
        arguments = [resolve_type(r, n, scope, env, purpose) for n in optional_parts
                     if n['node'] not in {'name_list'}]
        symbol = Symbol('optional' if 'optional' in kind else kind, 'type_expression',
                        node, scope.owner.file if scope.owner else next(
                            p for p, s in r.files.items() if s is scope), scope)
        if kind == 'type_atom' and arguments:
            for excluded in children(node, 'name_list'):
                for name in children(excluded, 'name'):
                    r.member(arguments[0], tokens(name)[0], scope, name)
        return Ref(symbol, env, args=tuple(arguments))
    if kind in {'null_type', 'null'}:
        return Ref(Symbol('null', 'null', node, scope.owner.file if scope.owner else
                          next(p for p, s in r.files.items() if s is scope), scope))
    if kind == 'external_resource_type':
        return Ref(Symbol('external resource', 'resource_kind', node, scope.owner.file, scope,
                          flags={'extern'}))
    if kind == 'structural_type' or kind == 'object_literal' and not children(node):
        symbol = Symbol('<structural>', 'record', node, scope.owner.file if scope.owner else
                        next(p for p, s in r.files.items() if s is scope), scope)
        symbol.members = Scope(scope, symbol)
        for field in children(node, 'field_decl'):
            r._collect(field, symbol.members, symbol.file)
        for field in symbol.members.names.values():
            if field.symbol.declared_type:
                r.attempt(resolve_type, r, field.symbol.declared_type, symbol.members, env, 'type')
        return Ref(symbol, env)
    view = reference_spine(node)
    if view is None:
        if purpose in {'type', 'constraint', 'instantiate', 'inherit'}:
            r.error('E_TYPE_FORM', 'expression is not a supported type or constraint form', node, scope)
        if purpose == 'argument' and kind not in {'structural_type', 'null', 'external_resource_type'}:
            from .constant_values import resolve_constant
            return resolve_constant(r, node, scope, env)
        value = expression_type(r, node, scope, env)
        if value:
            return value
        r.error('E_ARGUMENT', 'argument has no resolvable declaration or value', node, scope)
    ref = resolve_reference(r, node, scope, env, purpose)
    if ref.symbol.kind == 'constraint_constructor' and ref.symbol.name == 'IdentityRoleTarget':
        if len(ref.args) != 1:
            r.error('E_ARITY', 'IdentityRoleTarget expects one role', node, scope)
        role = r.dereference(ref.args[0], scope, node)
        if role.symbol.kind in {'parameter', 'dependent'}:
            return r.deferred(role, 'IdentityRoleTarget', node, scope)
        typed = r.value_type(role, scope, node)
        typed = canonical(r, typed) if typed else None
        while typed and typed.symbol.name == 'optional' and len(typed.args) == 1:
            typed = canonical(r, typed.args[0])
        if not typed or typed.symbol.name != 'identity' or len(typed.args) != 1:
            r.error('E_ROLE_TARGET', 'IdentityRoleTarget requires a typed identity role',
                    node, scope, [role])
        return typed.args[0]
    if purpose in {'instantiate', 'inherit'}:
        ref = r.dereference(ref, scope, node)
        kinds = {'module', 'world', 'parameter', 'dependent'}
        if purpose == 'instantiate':
            kinds.update({'build', 'deployment'})
        if ref.symbol.kind not in kinds:
            r.error('E_TEMPLATE_KIND', purpose+' requires a compatible definition', node, scope, [ref])
    return ref


def resolve_reference(r, node, scope, env, purpose='argument', *, steps=None):
    """Resolve the authored spine; optional prefix traversal is used for headers."""
    from .composition import world_access
    view = reference_spine(node)
    if view is None:
        return expression_type(r, node, scope, env)
    steps = view.steps if steps is None else tuple(steps)
    if view.name is None:
        ref = resolve_type(r, view.root, scope, env, purpose)
    else:
        ref = reference_head(r, view.name, scope, env, view.root,
                             bracketed=bool(steps and steps[0].kind == 'bracket'))
    world_access(r, r.dereference(ref, scope, view.root), scope, view.root)
    def omitted(current, following, syntax):
        if (current.symbol.formals and purpose in {'instantiate', 'inherit', 'type'} and
                not all(formal.uid in current.env for formal in current.symbol.formals) and
                not (following and (following.kind == 'bracket' or
                     following.kind == 'member' and following.name == 'Surface'))):
            return apply(r, current, [], syntax, scope, env)
        return current
    ref = omitted(ref, steps[0] if steps else None, view.root)
    for index, step in enumerate(steps):
        following = steps[index+1] if index+1 < len(steps) else None
        if step.kind == 'member':
            ref = r.member(ref, step.name, scope, step.syntax)
            world_access(r, r.dereference(ref, scope, step.syntax), scope, step.syntax)
            ref = omitted(ref, following, step.syntax)
        elif step.kind == 'bracket':
            if not is_template_family(r, ref, scope, step.syntax):
                if purpose in {'type', 'constraint', 'instantiate', 'inherit'}:
                    r.error('E_CONSTRAINT_FORM', 'indexing is not a type or constraint form',
                            step.syntax, scope, [ref])
                return expression_type(r, node, scope, env)
            ref = apply(r, ref, list(step.arguments), step.syntax, scope, env,
                        step.arguments, application_node=node)
        elif step.kind == 'call' and ref.symbol.kind == 'constraint_constructor':
            arguments = call_arguments(step)
            if any(argument.name is not None for argument in arguments):
                r.error('E_CONSTRAINT_FORM', 'constraint arguments must be positional', step.syntax, scope)
            ref = Ref(ref.symbol, ref.env, ref.instance,
                      tuple(resolve_type(r, argument.value, scope, env, 'constraint')
                            for argument in arguments))
        elif step.kind == 'without':
            for field in step.fields:
                r.member(ref, field, scope, step.syntax)
            ref = Ref(Symbol('type_atom', 'type_expression', step.syntax, r.scope_file(scope), scope),
                      env, args=(ref,))
        else:
            if purpose in {'type', 'constraint', 'instantiate', 'inherit'}:
                r.error('E_CONSTRAINT_FORM', 'runtime calls and indices are not type or constraint forms',
                        step.syntax, scope, [ref])
            # Runtime calls and indices retain the semantic expression owner's
            # signature/visibility checks, with their original authored syntax.
            return expression_type(r, node, scope, env)
    return ref


def is_template_family(r, ref, scope, node):
    """Classify a resolved receiver; bracket syntax itself has no fixed meaning."""
    receiver = r.dereference(ref, scope, node)
    symbol = receiver.symbol
    return bool(symbol.formals or symbol.kind in TYPE_KINDS | {
                    'module', 'world', 'build', 'deployment', 'recipe', 'profile',
                    'concept', 'constraint_constructor', 'dependent'} or
                symbol.kind == 'parameter' and 'value' not in symbol.flags or
                'family' in symbol.flags or symbol.declaration_only)


def parameter_kind(ref):
    return next(iter(ref.symbol.flags)) if ref.symbol.kind == 'parameter' else ref.symbol.kind


def matches_kind(formal, actual):
    from .template_core import accepts_kind
    kind = next(iter(formal.flags))
    actual_kind = parameter_kind(actual)
    if kind == 'module' and actual.symbol.kind == 'module' and actual.symbol.formals and not actual.instance:
        if not all(f.uid in actual.env for f in actual.symbol.formals):
            return False
    if kind == 'component' and actual_kind == 'module' and actual.instance:
        actual_kind = 'component'
    return accepts_kind(kind, actual_kind)


def formal_argument(r, formal, syntax, scope, environment, bindings):
    """Formal-aware formation used by explicit/default and deduced bindings."""
    if 'value' not in formal.flags:
        actual = resolve_type(r, syntax, scope, environment, 'argument')
        if ('module' in formal.flags and actual.symbol.kind == 'module' and actual.symbol.formals
                and any(item.uid not in actual.env for item in actual.symbol.formals)
                and all(item.uid in actual.env or item.default is not None
                        for item in actual.symbol.formals)):
            actual = apply(r, actual, [], syntax, scope, environment)
        return actual
    from .constant_values import resolve_constant, value_type_identity
    from ..values import EvaluationError
    from .specialization import dependent
    expected, expected_pending, expected_dependent = None, False, frozenset()
    if formal.constraint:
        typed = resolve_type(r, formal.constraint, formal.constraint_scope, bindings, 'constraint')
        if typed.symbol.kind in {'record', 'value_type'} and typed.symbol.declared_type is None:
            # Existing value-carrier bindings denote supplied entities. They
            # are not scalar constant expressions and retain their old contract.
            return expression_type(r, syntax, scope, environment)
        expected_pending = dependent(typed)
        expected_dependent = typed.substituted
        try:
            expected = value_type_identity(r, typed)
        except EvaluationError as failure:
            r.error('E_CONSTANT_UNSUPPORTED', failure.message, syntax, scope)
    return resolve_constant(r, syntax, scope, environment, expected, expected_pending, expected_dependent)


def apply(r, template, actuals, node, scope, outer_env, argument_nodes=(), *, application_node=None):
    from .composition import project, selected
    template = r.dereference(template, scope, node)
    symbol = template.symbol
    if symbol.kind == 'parameter' and symbol.uid in outer_env:
        template = outer_env[symbol.uid]
        symbol = template.symbol
    if symbol.kind == 'dependent':
        return r.deferred(template, '<application>', node, scope)
    from .template_core import bind_formals
    formals = symbol.formals
    required = sum(f.default is None for f in formals)
    def arity_error(*unused):
        r.error('E_ARITY', f'{symbol.name} expects {required}..{len(formals)} template arguments; '
                f'got {len(actuals)}', node, scope, [symbol, *formals], dependent=template.substituted)
    env = dict(template.env)
    bindings = []
    normalized_actuals = []
    def bind_one(formal, supplied_value, supplied, index):
        if isinstance(supplied_value, dict):
            value_scope = scope if supplied else formal.constraint_scope
            value_env = outer_env if supplied else env
            actual = formal_argument(r, formal, supplied_value, value_scope, value_env, env)
        else:
            actual = supplied_value if supplied else expression_type(
                r, supplied_value, formal.constraint_scope, env)
        actual = r.dereference(actual, scope, node)
        if 'component' in formal.flags and actual.symbol.kind != 'dependent' and not selected(r, actual):
            r.error('E_ARGUMENT_KIND', formal.name+' requires a selected component',
                    node, scope, [formal, actual])
        if 'module' in formal.flags:
            actual = project(r, actual)
        if symbol.name == 'identity' and symbol.kind == 'builtin_type':
            from .composition import identity_owner
            identity_owner(r, actual, scope, node)
        argument_node = argument_nodes[index] if index < len(argument_nodes) else node
        site = ArgumentSite(r.scope_file(scope), argument_node,
                            'argument '+symbol.name+'.'+formal.name, formal)
        if site not in actual.provenance:
            actual = replace(actual, provenance=actual.provenance + (site,))
        if 'family' in formal.flags:
            from .specialization import match_family
            actual = match_family(r, formal, actual, node, scope)
        if not matches_kind(formal, actual):
            r.error('E_ARGUMENT_KIND', f'{formal.name} expects {next(iter(formal.flags))}; '
                    f'got {parameter_kind(actual)} ({actual.symbol.name})', node, scope,
                    [formal, actual, *actual.provenance], primary=actual.provenance[0],
                    dependent=actual.substituted)
        if formal.constraint and 'family' not in formal.flags:
            constraint = resolve_type(r, formal.constraint, formal.constraint_scope, env, 'constraint')
            previous_mismatch = r.surface_mismatch
            r.surface_mismatch = None
            try:
                valid = compatible(r, actual, constraint, scope, node)
                mismatch = r.surface_mismatch
            finally:
                r.surface_mismatch = previous_mismatch
            if not valid:
                if mismatch:
                    supplied, required_surface, required_member, name = mismatch
                    chain = supplied.provenance or actual.provenance
                    notes = [formal, constraint, required_surface, required_member, supplied,
                             *chain, *actual.provenance]
                    r.error('E_CONSTRAINT', 'supplied module argument '+supplied.symbol.name+
                            ' does not provide required member '+name, node, scope, notes,
                            primary=chain[0] if chain else site)
                r.error('E_CONSTRAINT', f'{actual.symbol.name} does not satisfy constraint on '
                        f'{formal.name}', node, scope, [formal, actual, constraint,
                        *actual.provenance], primary=actual.provenance[0],
                        dependent=actual.substituted | constraint.substituted)
        env[formal.uid] = actual
        normalized_actuals.append(actual)
        bindings.append(dict(formal=formal.name, kind=next(iter(formal.flags)),
                             argument=actual.symbol.uid, instance=list(actual.instance)))
        return actual
    from .creation_arguments import SubstitutionFailure
    def recover(error, formal, syntax, supplied, index):
        if not r.substitution.can_reject(error.dependent):
            raise error
        placeholder = Ref(Symbol('<failed argument>', 'dependent', syntax or node,
                          r.scope_file(scope), scope), substituted=error.dependent)
        if formal is not None:
            env[formal.uid] = placeholder
            normalized_actuals.append(placeholder)
        return placeholder
    bind_formals(formals, actuals, lambda f: f.default, bind_one, arity_error, arity_error,
                 failure_types=(SubstitutionFailure,), recover=recover,
                 inspect_extra=lambda syntax, index: resolve_type(r, syntax, scope, outer_env, 'argument')
                    if isinstance(syntax, dict) else syntax)
    occurrence = dict(file=str(r.scope_file(scope)),
                      line=node.get('span', {}).get('line', 1), template=symbol.uid,
                      bindings=bindings)
    if occurrence not in r.applications:
        r.applications.append(occurrence)
    from ..values.evaluator import combine_dependence
    result = Ref(symbol, env, template.instance, tuple(normalized_actuals),
                 family_contracts=template.family_contracts, provenance=template.provenance,
                 substituted=combine_dependence(template.substituted, *(a.substituted for a in normalized_actuals)))
    from .concepts import clauses, application_value
    if clauses(r, result, scope, node, family=True) is False:
        r.error('E_TEMPLATE_REQUIREMENT', 'family requirement is false for '+symbol.name,
                node, scope, [symbol], dependent=result.substituted)
    if (symbol.specializations or symbol.declaration_only or 'family' in symbol.flags or
            template.family_contracts):
        from .specialization import select
        result = select(r, result, normalized_actuals, node, scope)
    elif clauses(r, result, scope, node) is False:
        r.error('E_TEMPLATE_REQUIREMENT', 'template requirement is false for '+symbol.name,
                node, scope, [symbol], dependent=result.substituted)
    from .specialization import dependent
    if not r.substitution.speculating and not dependent(result):
        clauses(r, Ref(symbol, env, template.instance, tuple(normalized_actuals)), scope, node,
                family=True, publish=True)
        clauses(r, result, scope, node, publish=True)
    return application_value(r, result, scope, application_node or node, bind_defaults=False) if result.symbol.kind == 'concept' and not r.supports_probe else result


def canonical(r, ref, seen=None, declarations=None, revisits=0):
    seen = set() if seen is None else seen
    declarations = set() if declarations is None else declarations
    ref = r.dereference(ref, ref.symbol.scope, ref.symbol.node)
    # Guard by instance identity, not declaration: C[list[U]].R may legitimately
    # follow C[U].R, the same declaration with different bindings. An identity
    # repeat is a cycle. Only steps that revisit a declaration already on this chain
    # count toward the alias-expansion limit, so a chain that keeps growing through
    # one declaration still stops, and a chain of distinct declarations is not capped.
    key, declaration = ref.identity(), ref.symbol.uid
    if declaration in declarations:
        revisits += 1
    if key in seen or revisits >= r.alias_expansion.limit:
        return ref
    seen.add(key)
    declarations.add(declaration)
    if ref.symbol.kind == 'enum_variant':
        return Ref(ref.symbol.scope.owner, ref.env, ref.instance)
    if ref.symbol.kind in {'type', 'intent', 'format', 'value_type'} and ref.symbol.declared_type:
        underlying = r.value_type(ref, ref.symbol.members, ref.symbol.node)
        return canonical(r, underlying, seen, declarations, revisits)
    return ref


_DECLARED_TYPE_KINDS = {'type', 'intent', 'format', 'value_type'}


def declared_type_cycle(r, ref):
    """True when a declaration's declared type certainly never reaches an underlying type.

    Checked per declaration and kept cheap: the walk follows only references to
    non-generic declarations (`type X = Y`, `type Y = X`), compared by declaration,
    plus a generic declaration applied to exactly its own formals (`type T[type U] =
    T[U]`). Any other application is a further step that this check does not walk;
    walking growing generic chains here would cost more at every step.
    """
    seen = set()
    current = ref
    while (current.symbol.kind in _DECLARED_TYPE_KINDS and current.symbol.declared_type
           and len(seen) < r.alias_expansion.limit):
        if current.symbol.uid in seen:
            return True
        seen.add(current.symbol.uid)
        target = r.attempt(r.value_type, current, current.symbol.members, current.symbol.node)
        if target is None:
            return False
        target = r.dereference(target, target.symbol.scope, target.symbol.node)
        if target.symbol is current.symbol:
            # `type X = X`, or a generic declaration applied to exactly its own formals.
            return all(target.env.get(f.uid) is not None and target.env[f.uid].symbol is f
                       for f in current.symbol.formals)
        if target.symbol.formals:
            return False
        current = target
    return False


def compatible(r, actual, expected, scope, node, seen=None):
    seen = set() if seen is None else seen
    actual = r.dereference(actual, scope, node)
    if actual.symbol.kind == 'value':
        actual = r.value_type(actual, scope, node)
    if actual.symbol.kind == 'parameter':
        if expected.symbol.kind == 'resource_kind' and 'target' in actual.symbol.flags:
            if 'extern' in expected.symbol.flags:
                r.deferred(actual, '<external resource constraint>', node, scope)
            return True
        if actual.symbol.constraint:
            actual = resolve_type(r, actual.symbol.constraint, actual.symbol.constraint_scope,
                                  actual.env, 'constraint')
        else:
            r.deferred(actual, '<constraint>', node, scope)
            return True
    if actual.symbol.kind == 'dependent' or expected.symbol.kind == 'dependent':
        r.deferred(actual, '<constraint>', node, scope)
        return True
    key = (actual.identity(), expected.identity())
    if key in seen:
        return True  # Coinductive structural recursion; no new name is invented.
    seen.add(key)
    if expected.surface:
        if actual.symbol.kind not in {'module'}:
            return False
        if r.derives(actual.symbol, expected.symbol, set()):
            def ancestor(ref, visited):
                if ref.symbol is expected.symbol:
                    return ref
                if ref.symbol in visited:
                    return None
                for base in r.bases(ref, scope, node):
                    found = ancestor(base, visited | {ref.symbol})
                    if found:
                        return found
                return None
            inherited = ancestor(actual, set())
            if inherited is None:
                return False
            for formal in expected.symbol.formals:
                if formal.uid not in expected.env:
                    continue
                if formal.uid not in inherited.env:
                    return False
                supplied, required = inherited.env[formal.uid], expected.env[formal.uid]
                if formal.flags & {'module', 'component', 'target', 'family'}:
                    if supplied.identity() != required.identity():
                        return False
                elif not (compatible(r, supplied, required, scope, node, seen.copy()) and
                          compatible(r, required, supplied, scope, node, seen.copy())):
                    return False
            return True
        return structural(r, actual, expected, scope, node, seen)
    if expected.symbol.kind == 'resource_kind':
        return actual.symbol.kind == 'target' and (
            'extern' not in expected.symbol.flags or 'extern' in actual.symbol.flags)
    if expected.symbol.kind == 'target':
        from .specialization import dependent
        if actual.symbol is expected.symbol and (dependent(actual) or dependent(expected)):
            r.deferred(actual, '<exact resource identity>', node, scope)
            return True
        return actual.identity() == expected.identity()
    if expected.symbol.kind == 'role_constraint':
        owner = expected.symbol.alias
        if actual.symbol.kind == 'parameter' and 'role' in actual.symbol.flags:
            r.deferred(actual, '[role ownership]', node, scope)
            return True
        if owner.symbol.kind == 'parameter':
            r.deferred(owner, '[role ownership]', node, scope)
            return True
        if not (actual.symbol.kind == 'field' and actual.role_owner is not None and
                (owner.symbol.kind == 'resource_kind' or
                 actual.role_owner.identity() == owner.identity())):
            return False
        typed = r.value_type(actual, scope, node)
        typed = canonical(r, typed) if typed else None
        while typed and typed.symbol.name == 'optional' and len(typed.args) == 1:
            typed = canonical(r, typed.args[0])
        return typed is not None and typed.symbol.name == 'identity'
    if expected.symbol.kind == 'signature':
        return structural(r, actual, expected, scope, node, seen)
    if expected.symbol.kind == 'constraint_constructor':
        if expected.symbol.name in {'row', 'context'}:
            if actual.symbol.kind == 'constraint_constructor':
                return actual.symbol.name == expected.symbol.name and len(
                    actual.args) == len(expected.args)
            if actual.symbol.kind not in {'policy', 'predicate'}:
                return False
            params = first(actual.symbol.node, 'parameters')
            actual_params = children(params) if params else []
            if len(actual_params) != len(expected.args):
                return False
            for parameter, required in zip(actual_params, expected.args):
                typed = next(n for n in children(parameter) if n['node'] != 'name')
                provided = canonical(r, r.declaration_type(actual, typed))
                if (expected.symbol.name == 'row' or required.symbol.kind == 'target' or
                        required.symbol.kind == 'parameter' and 'target' in required.symbol.flags):
                    if provided.symbol.name != 'identity' or not provided.args:
                        return False
                    provided = provided.args[0]
                if required.symbol.kind == 'parameter':
                    r.deferred(required, '[policy parameter]', node, scope)
                elif not compatible(r, provided, required, scope, node, seen.copy()):
                    return False
            return True
        r.error('E_UNSUPPORTED_CONSTRAINT', 'constraint requires an unimplemented semantic pass',
                node, scope, [expected])
    if expected.symbol.kind == 'intent':
        probe = actual
        traversed = set()
        while probe.symbol.uid not in traversed:
            if probe.symbol is expected.symbol:
                return (not expected.args or len(probe.args) == len(expected.args) and all(
                    compatible(r, a, e, scope, node, seen.copy()) and
                    compatible(r, e, a, scope, node, seen.copy())
                    for a, e in zip(probe.args, expected.args)))
            traversed.add(probe.symbol.uid)
            if probe.symbol.kind not in {'intent', 'type'} or not probe.symbol.declared_type:
                break
            probe = resolve_type(r, probe.symbol.declared_type, probe.symbol.members,
                                 probe.env, 'constraint')
        return False
    a, e = canonical(r, actual), canonical(r, expected)
    if a.symbol.kind == e.symbol.kind == 'null':
        return True
    if a.symbol.kind == e.symbol.kind == 'type_expression':
        return a.symbol.name == e.symbol.name and len(a.args) == len(e.args) and all(
            compatible(r, x, y, scope, node, seen.copy()) for x, y in zip(a.args, e.args))
    # A bare generic declaration constrains its family, without fixing its formals.
    # Actual applications have already checked those formals' own constraints.
    if a.symbol is e.symbol and e.symbol.formals and not e.args:
        return True
    if a.symbol.kind == e.symbol.kind and a.symbol.kind in {'record', 'value_type', 'context'}:
        return structural(r, a, e, scope, node, seen)
    return a.symbol is e.symbol and (not e.args or
           len(a.args) == len(e.args) and all(compatible(r, x, y, scope, node, seen.copy())
                                            for x, y in zip(a.args, e.args)))


def structural(r, actual, expected, scope, node, seen):
    if not actual.symbol.members or not expected.symbol.members:
        return False
    bindings = dict(expected.env)
    for name, requirement in expected.symbol.members.names.items():
        if requirement.symbol.visibility != 'public':
            continue
        found = r.members(actual, name, scope, node, public_only=True)
        if not found:
            if actual.symbol.kind in {'module'}:
                r.surface_mismatch = (actual, expected, requirement, name)
            return False
        if requirement.symbol.kind == 'parameter':
            supplied = r.dereference(found, scope, node)
            if 'family' in requirement.symbol.flags:
                from .specialization import match_family
                if r.attempt(match_family, r, requirement.symbol, supplied, node, scope) is None:
                    return False
            if not matches_kind(requirement.symbol, supplied):
                return False
            if requirement.symbol.constraint:
                constraint = resolve_type(r, requirement.symbol.constraint,
                    requirement.symbol.constraint_scope, bindings, 'constraint')
                if not compatible(r, supplied, constraint, scope, node, seen.copy()):
                    return False
            selected = expected.env.get(requirement.symbol.uid)
            if selected:
                if requirement.symbol.flags & {'module', 'component', 'target', 'family'}:
                    if supplied.identity() != selected.identity():
                        return False
                elif not (compatible(r, supplied, selected, scope, node, seen.copy()) and
                          compatible(r, selected, supplied, scope, node, seen.copy())):
                    return False
            bindings[requirement.symbol.uid] = supplied
            continue
        if not found or found.symbol.kind != requirement.symbol.kind:
            return False
        required = Ref(requirement.symbol, bindings, expected.instance)
        if requirement.symbol.kind in {'signature', 'record', 'value_type', 'context'}:
            if not compatible(r, found, required, scope, node, seen.copy()):
                return False
        if requirement.symbol.kind in CALLABLE_KINDS:
            from .semantics import same_contract
            if not same_contract(r, found, required, scope, node):
                return False
        if requirement.symbol.kind in {'source', 'view'}:
            from .collections import same_collection_contract
            if not same_collection_contract(r, found, required, scope, node):
                return False
        if requirement.symbol.kind == 'target':
            def identity_contract(symbol):
                clause = first(symbol.node, 'identity_clause')
                return tokens(clause) if clause else []
            if identity_contract(found.symbol) != identity_contract(requirement.symbol):
                return False
        if 'requires' in tokens(requirement.symbol.node):
            required = tokens(requirement.symbol.node)
            provided = tokens(found.symbol.node)
            if 'requires' not in provided or provided[provided.index('requires'):] != (
                    required[required.index('requires'):]):
                return False
        left = r.value_type(found, scope, node)
        right = r.value_type(Ref(requirement.symbol, bindings, expected.instance), scope, node)
        if bool(left) != bool(right):
            return False
        if left and not compatible(r, left, right, scope, node, seen.copy()):
            return False
        # Callable parameter/result shape, rather than same spelling alone.
        lp = first(found.symbol.node, 'parameters')
        rp = first(requirement.symbol.node, 'parameters')
        if lp or rp:
            if not lp or not rp or len(children(lp)) != len(children(rp)):
                return False
            for a, b in zip(children(lp), children(rp)):
                at = next(n for n in children(a) if n['node'] != 'name')
                bt = next(n for n in children(b) if n['node'] != 'name')
                av = r.declaration_type(found, at)
                bv = r.declaration_type(Ref(requirement.symbol, bindings, expected.instance), bt)
                if not compatible(r, av, bv, scope, node, seen.copy()):
                    return False
    return True
