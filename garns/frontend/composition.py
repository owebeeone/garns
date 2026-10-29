"""Selected owners, lexical captures and root dependency boundaries.

Definitions and selected components use the same symbol graph. The registry records
which path actually selects a definition, so a nested definition reached through an
outer component is not mistaken for an already-created inner component.
"""
from dataclasses import replace

from .model import Ref, children, first, tokens
from ..cst import scalar, reference_spine


def selected(r, ref):
    if ref.symbol.kind == 'parameter':
        return 'component' in ref.symbol.flags
    origin = r.components.get(ref.instance)
    return (origin is not None and origin.symbol is ref.symbol or
            bool(r.inherited_components) and ref.identity() in r.inherited_components)


def project(r, ref):
    """Retain the applied definition and lexical captures, but discard its owned selection."""
    if ref.symbol.kind == 'parameter' and 'component' in ref.symbol.flags:
        # An abstract component's contract is its available definition at generic check time.
        if ref.symbol.constraint:
            return replace(r.resolve_type(ref.symbol.constraint, ref.symbol.constraint_scope,
                                          ref.env, 'constraint'), surface=False)
        return r.deferred(ref, '<applied definition>', ref.symbol.node, ref.symbol.scope)
    if not selected(r, ref):
        return ref
    outer = ref.symbol.scope.owner
    enclosing = r.owner_contexts.get(ref.instance, {}).get(outer.uid, ()) if outer else ()
    return replace(ref, instance=enclosing)


def owner_instance(r, ref, owner):
    return r.owner_contexts.get(ref.instance, {}).get(owner.uid, ref.instance)


def enclosing_kind(scope):
    while scope:
        if scope.owner and scope.owner.kind in {'module', 'world', 'build', 'deployment'}:
            return scope.owner.kind
        scope = scope.parent
    return None


def world_access(r, ref, scope, node):
    if ref.symbol.kind == 'world' and enclosing_kind(scope) in {'module', 'world'}:
        r.error('E_WORLD_DEPENDENCY', 'only builds and deployments may depend on a world',
                node, scope, [ref])


def create(r, ref, scope, node):
    symbol = ref.symbol
    if r.substitution.speculating:
        existing = r.components.get(ref.instance + (symbol.uid,))
        if existing is not None:
            return existing
        r.error('E_SPECULATIVE_CREATION', 'candidate interfaces cannot allocate components',
                node, scope, [ref])
    key = ('instance', symbol.uid, ref.identity())
    if key in r.checking:
        r.error('E_INSTANCE_CYCLE', 'cyclic creation '+symbol.name, node, scope, [symbol])
    r.checking.add(key)
    frames = []
    lexical = symbol.scope
    while lexical:
        if lexical.owner:
            frames.append(Ref(lexical.owner, ref.env, owner_instance(r, ref, lexical.owner)))
        lexical = lexical.parent
    r.active_refs.extend(reversed(frames))
    try:
        target = r.resolve_type(first(symbol.node, 'type_ref'), symbol.scope, ref.env,
                                purpose='instantiate')
        if selected(r, target):
            r.error('E_CREATE_DEFINITION', 'create requires a definition, not a component; '
                    'use a component parameter or alias to share it', node, scope, [target])
        world_access(r, target, symbol.scope, node)
        consumer = enclosing_kind(symbol.scope)
        if target.symbol.kind in {'build', 'deployment'} and consumer is not None:
            r.error('E_CONSUMER_CREATION', 'build and deployment targets are created at file scope',
                    node, scope, [target])
        if consumer in {'build', 'deployment'} and target.symbol.kind not in {
                'world', 'parameter', 'dependent'}:
            r.error('E_CONFIGURATION_KIND', 'builds and deployments create worlds as roots',
                    node, scope, [target])
        from .target_naming import resolve_attachment
        attachment = resolve_attachment(r, ref, 'target_scope_clause')
        result = replace(target, instance=ref.instance + (symbol.uid,),
                         provenance=ref.provenance or target.provenance)
        captured = dict(r.owner_contexts.get(target.instance, {}))
        lexical = target.symbol.scope
        while lexical:
            if lexical.owner and lexical.owner.kind in {'module', 'world'}:
                captured.setdefault(lexical.owner.uid, target.instance)
            lexical = lexical.parent
        captured[target.symbol.uid] = result.instance
        r.owner_contexts[result.instance] = captured
        r.components[result.instance] = result
        if attachment is not None:
            r.target_scopes[result.instance] = (attachment, symbol)
        return result
    finally:
        if frames:
            del r.active_refs[-len(frames):]
        r.checking.discard(key)


def alias(r, ref, scope, node, *, allow_family=True):
    if allow_family and ref.symbol.node.get('node') == 'alias_template_decl' and any(
            formal.uid not in ref.env for formal in ref.symbol.formals):
        return ref
    key = ('alias', ref.identity())
    guard = r.alias_expansion.enter(key,
        lambda: r.error('E_ALIAS_CYCLE', 'cyclic alias '+ref.symbol.name, node, scope, [ref]),
        lambda: r.error('E_ALIAS_LIMIT', 'alias expansion exceeds supported depth', node, scope, [ref]))
    guard.__enter__()
    owner = ref.symbol.scope.owner
    if owner is not None:
        r.active_refs.append(Ref(owner, ref.env, ref.instance))
    previous_observer = r.condition_observer
    try:
        if ref.symbol.node.get('node') == 'alias_template_decl':
            from .model import children
            from .semantics import TYPE_NODES
            target_node = [n for n in children(ref.symbol.node)
                           if n['node'] not in {'name','template_parameters'}][-1]
            target_node = scalar(target_node)
            if previous_observer is not None and reference_spine(target_node) is not None:
                def observe(event, syntax, selected, inner_scope, inner_env):
                    previous_observer(event, syntax, selected, inner_scope, inner_env)
                    if event == 'concept_application' and syntax is target_node and node is not syntax:
                        previous_observer(event, node, selected, scope, ref.env)
                r.condition_observer = observe
            if target_node['node'] in TYPE_NODES:
                target = r.resolve_type(target_node, ref.symbol.members, ref.env, 'constraint')
            elif reference_spine(target_node) is not None:
                from .semantics import expression
                target = expression(r, target_node, ref.symbol.members, ref.env)
            else:
                from .constant_values import resolve_constant
                target = resolve_constant(r, target_node, ref.symbol.members, ref.env)
        else:
            path = first(ref.symbol.node, 'path')
            target = r.resolve_path(r.static_path(path, ref.symbol.scope, 'alias target'), ref.symbol.scope, ref.env, path)
        result = r.dereference(target, scope, node)
        return replace(result, substituted=(result.substituted | ref.substituted).union(
            *(value.substituted for value in (*ref.env.values(), *ref.args))))
    finally:
        r.condition_observer = previous_observer
        if owner is not None:
            r.active_refs.pop()
        guard.__exit__(None, None, None)


def shared_bases(r, ref, scope, node):
    body = first(ref.symbol.node, 'module_body') or ref.symbol.node
    result = []
    for declaration in children(body, 'shared_inherit'):
        path = first(declaration, 'path')
        # Resolve in the author's scope. Lookup must not recursively search this base list.
        r.active_refs.append(ref)
        try:
            target = r.resolve_path(r.static_path(path, ref.symbol.members, 'shared inheritance'), ref.symbol.members, ref.env, path)
            if ('instance', target.symbol.uid, target.identity()) in r.checking:
                # A child's definition lookup can pass through its parent's inherited
                # scope. That child cannot contribute members until its target is bound.
                continue
            target = r.dereference(target, scope, node)
        finally:
            r.active_refs.pop()
        if target.symbol.kind == 'dependent':
            continue
        if not selected(r, target):
            r.error('E_SHARED_INSTANCE', 'shared inheritance requires a selected component',
                    declaration, scope, [target])
        if target.symbol.kind == 'parameter':
            if not target.symbol.constraint:
                r.deferred(target, '<shared members>', declaration, scope)
            else:
                target = replace(r.resolve_type(target.symbol.constraint,
                    target.symbol.constraint_scope, target.env, 'constraint'),
                    instance=('$component:'+target.symbol.uid,), surface=False)
        visibility = first(declaration, 'visibility')
        result.append((target, tokens(visibility)[0] if visibility else 'private'))
    return result


def concrete_world(r, ref, scope, node):
    from .specialization import dependent
    if ref.symbol.kind != 'world':
        r.error('E_CONFIGURATION_KIND', 'application root must be a world', node, scope, [ref])
    if not selected(r, ref) or dependent(ref) or any(
            f.uid not in ref.env for f in ref.symbol.formals):
        r.error('E_WORLD_INCOMPLETE', 'a consumer requires a created, fully bound world',
                node, scope, [ref])


def check_creation(r, ref, actual):
    """Reject a repeated applied definition; shrinking specialization may terminate."""
    # This frontend has bounded expansion, not a general termination prover. Check
    # the budget before comparing environments that may grow at each recursive step.
    if len(actual.instance) > 12:
        r.error('E_CREATION_LIMIT', 'owned expansion exceeds the supported depth of 12',
                ref.symbol.node, ref.symbol.scope, [actual])
    bindings = {key: value.identity() for key, value in actual.env.items()}
    for frame in r.active_refs[:-1]:
        if frame.symbol is actual.symbol and frame.instance and (
                len(frame.instance) < len(actual.instance)) and bindings == {
                    key: value.identity() for key, value in frame.env.items()}:
            r.error('E_CREATION_CYCLE', 'recursive owned creation of '+actual.symbol.name,
                    ref.symbol.node, ref.symbol.scope, [actual])


def completing_world(r):
    from .specialization import dependent
    if any(frame.symbol.formals and any(f.uid not in frame.env for f in frame.symbol.formals)
           for frame in r.active_refs):
        return False
    return any(frame.symbol.kind == 'world' and selected(r, frame) and not dependent(frame)
               for frame in r.active_refs)


def identity_owner(r, target, scope, node):
    if not completing_world(r) or target.symbol.kind in {'parameter', 'dependent'}:
        return
    origin = r.components.get(target.instance)
    owner = target.symbol.scope.owner
    while owner and owner.kind not in {'module', 'world'}:
        owner = owner.scope.owner
    if not origin or (owner and not r.derives(origin.symbol, owner, set())):
        r.error('E_OWNER_REQUIRED', 'identity target needs a selected component owner',
                node, scope, [target])


def validate_shared_overrides(r, ref):
    key = ('bases', ref.symbol.uid)
    r.checking.add(key)
    try:
        shared = shared_bases(r, ref, ref.symbol.members, ref.symbol.node)
    finally:
        r.checking.discard(key)
    for name, local in ref.symbol.members.names.items():
        if local.symbol.kind in {'name_alias', 'shared', 'parameter'}:
            continue
        for base, _ in shared:
            if base.symbol.kind in {'parameter', 'dependent'}:
                continue
            inherited = r.members(base, name, ref.symbol.members, local.symbol.node,
                                  public_only=True)
            if inherited:
                r.error('E_SHARED_OVERRIDE', 'shared member '+name+' cannot be overridden',
                        local.symbol.node, ref.symbol.members, [inherited, local])
