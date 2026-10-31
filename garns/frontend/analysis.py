"""Analyze conventional consumer roots through the import-aware semantic frontend."""
from pathlib import Path

from .collections import frames
from .collection_types import selected as describe
from .composition import concrete_world, selected, shared_bases
from .model import Ref, children, first, tokens
from .resolver import Resolver, reject_pack_syntax
from .references import References
from .semantics import check_symbol
from .specialization import dependent, register_specializations


DEFAULT_TARGETS = {'mainBuild': 'build', 'mainDeployment': 'deployment'}


def require_bound(r, ref, scope, node):
    missing = [formal for formal in ref.symbol.formals if formal.uid not in ref.env]
    if missing or dependent(ref):
        r.error('E_ANALYZE_UNBOUND', 'analysis requires a fully bound target: '+ref.symbol.name,
                node, scope, [ref, *missing])
    return ref


def check_world(r, world, target):
    """Close owned, supplied and shared components under the selected world.

    Shared providers may be top-level selections from another file. Their owner
    paths are preserved; they are not recreated under the consuming world.
    """
    pending, visited, components = [world], set(), []
    with frames(r, world):
        while pending:
            ref = pending.pop()
            if ref.identity() in visited:
                continue
            visited.add(ref.identity())
            components.append(ref)
            if not r.attempt(require_bound, r, ref, ref.symbol.scope, ref.symbol.node):
                continue
            if len(visited) > 1000:
                r.error('E_ANALYZE_LIMIT', 'selected component closure exceeds 1000 references',
                        ref.symbol.node, ref.symbol.scope, [ref])
            r.references.component(ref, target)
            r.attempt(check_symbol, r, ref)
            with frames(r, ref):
                pending.extend(r.attempt(r.bases, ref, ref.symbol.members, ref.symbol.node) or [])
                shared = r.attempt(shared_bases, r, ref, ref.symbol.members, ref.symbol.node) or []
                pending.extend(base for base, _ in shared)
                for name, member in ref.symbol.members.names.items():
                    if member.symbol.kind == 'parameter':
                        supplied = ref.env.get(member.symbol.uid)
                    elif member.symbol.kind in {'instance', 'shared', 'name_alias'}:
                        supplied = r.attempt(r.lookup, name, ref.symbol.members, ref.env,
                                             member.symbol.node)
                        supplied = r.attempt(r.dereference, supplied, ref.symbol.members,
                                             member.symbol.node) if supplied else None
                    else:
                        continue
                    if supplied and supplied.symbol.kind == 'module' and selected(r, supplied):
                        pending.append(supplied)

    return tuple(components)


def consumer_worlds(r, consumer, seen=None):
    """Resolve world clauses, including inherited deployment configuration."""
    seen = set() if seen is None else seen
    if consumer.identity() in seen:
        r.error('E_INHERITANCE_CYCLE', 'cyclic consumer configuration', consumer.symbol.node,
                consumer.symbol.scope, [consumer])
    seen = seen | {consumer.identity()}
    worlds = {}
    with frames(r, consumer):
        scope = consumer.symbol.members
        body = first(consumer.symbol.node, 'module_body') or consumer.symbol.node
        for clause in children(body):
            if clause['node'] not in {'build_property', 'deployment_property'}:
                continue
            if tokens(clause)[:1] != ['world']:
                continue
            path = first(clause, 'path')
            world = r.resolve_path(r.static_path(path, scope, 'world reference'), scope, consumer.env, path)
            world = r.dereference(world, scope, path)
            concrete_world(r, world, scope, path)
            worlds[world.identity()] = world
        for base in r.bases(consumer, scope, consumer.symbol.node):
            for world in consumer_worlds(r, base, seen):
                worlds[world.identity()] = world
    return list(worlds.values())


def analyze_resolved(documents, entry):
    """Analyze roots named in one entry file, without checking unused definitions."""
    r = Resolver(documents)
    r.analysis_mode = True
    r.renamer_roots = {}
    entry = Path(entry).resolve()
    scope = r.files[entry]
    for path in r.files:
        r.attempt(r.link_file, path)
    reject_pack_syntax(r)
    register_specializations(r)
    r.references = References(r)
    targets = []
    selected_worlds = {}
    r.world_components = {}
    for name, kind in DEFAULT_TARGETS.items():
        authored = scope.names.get(name)
        if authored is None:
            continue
        target = dict(name=name, kind=kind, worlds=[])
        targets.append(target)

        def check():
            ref = r.dereference(authored, scope, authored.symbol.node)
            if ref.symbol.kind != kind:
                r.error('E_ANALYZE_TARGET_KIND', name+' must name a '+kind,
                        authored.symbol.node, scope, [ref])
            require_bound(r, ref, scope, authored.symbol.node)
            target['selection'] = describe(r, ref)
            r.renamer_roots[ref.identity()] = name
            with frames(r, ref):
                check_symbol(r, ref)
                worlds = consumer_worlds(r, ref)
                if not worlds:
                    r.error('E_ANALYZE_NO_WORLD', name+' must select at least one concrete world',
                            ref.symbol.node, scope, [ref])
                for world in worlds:
                    selected_worlds[world.identity()] = world
                    target['worlds'].append(describe(r, world))
                    r.world_components[world.identity()] = check_world(r, world, name)

        r.attempt(check)
    if not targets:
        r.attempt(r.error, 'E_ANALYZE_NO_TARGET',
                  'entry file must name mainBuild or mainDeployment',
                  r.documents[entry]['root'], scope)
    # Naming reconciliation does not invalidate the already-resolved usage graph.
    coverage_graph_complete = not r.diagnostics and not r.obligations
    from .renamers import process
    process(r)
    report = r.report()
    report.update(r.references.report(coverage_graph_complete))
    # Coverage serialization interns additional references in the same DAG.
    report['relation_references'] = r.relation_references
    report.update(mode='analysis', entry_file=str(entry), analysis_targets=targets)
    return r, report, tuple(selected_worlds.values())


def analyze(documents, entry):
    """Analyze conventional roots using the shared resolved analysis pass."""
    return analyze_resolved(documents, entry)[1]
