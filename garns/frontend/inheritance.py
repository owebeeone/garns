"""Named bound-base views and stable storage-branch requirements."""
from .collections import frames
from .composition import check_creation, selected, shared_bases
from .model import Ref, spelling


def named_base(r, owner, name, scope, node):
    matches = [(edge, base) for edge, base in r.base_entries(owner, scope, node)
               if edge.get('node') == 'base_spec' and spelling(edge) == name]
    if not matches:
        return None
    if len(matches) != 1:
        r.error('E_INHERITANCE_ALIAS', 'duplicate inheritance alias '+name, node, scope)
    base = matches[0][1]
    if selected(r, owner):
        r.inherited_components.add(base.identity())
    return base


def contributes_storage(r, ref, active=None):
    """Inspect selected bindings, never unselected nested module definitions."""
    active = set() if active is None else active
    key = (ref.symbol.uid, tuple((name, value.identity()) for name, value in sorted(ref.env.items())))
    if key in active:
        return False  # Inheritance/creation cycle validation owns the diagnostic.
    active = active | {key}
    scope = ref.symbol.members
    if not scope:
        return False
    with frames(r, ref):
        for name, member in scope.names.items():
            if member.symbol.kind == 'target' and not member.symbol.flags & {'extern', 'associated'}:
                return True
            if member.symbol.kind in {'instance', 'shared', 'name_alias'} or (
                    member.symbol.kind == 'parameter' and 'component' in member.symbol.flags):
                value = r.dereference(r.members(ref, name, scope, member.symbol.node),
                                      scope, member.symbol.node)
                if member.symbol.kind == 'instance':
                    creation = Ref(member.symbol, ref.env, ref.instance)
                    r.active_refs.append(creation)
                    try:
                        check_creation(r, creation, value)
                    finally:
                        r.active_refs.pop()
                if value.symbol.kind == 'target' or (
                        value.symbol.kind in {'module', 'world'} and
                        contributes_storage(r, value, active)):
                    return True
        for base in r.bases(ref, scope, ref.symbol.node):
            if contributes_storage(r, base, active):
                return True
        for base, _ in shared_bases(r, ref, scope, ref.symbol.node):
            if contributes_storage(r, base, active):
                return True
    return False


def validate_aliases(r, ref):
    scope, node = ref.symbol.members, ref.symbol.node
    edges = r.base_entries(ref, scope, node)
    aliases = set()
    for edge, base in edges:
        if edge.get('node') != 'base_spec':
            continue
        name = spelling(edge)
        if name:
            inherited_conflict = any(
                name in other.symbol.members.names and
                other.symbol.members.names[name].symbol.visibility != 'private'
                for _, other in edges if other.symbol.members)
            if name in aliases or name in scope.names or inherited_conflict:
                r.error('E_INHERITANCE_ALIAS', 'colliding inheritance alias '+name,
                        edge, scope)
            aliases.add(name)
        # A definition can have an unknown family whose storage depends on its
        # specialization. Enforce the rule when the owning graph is instantiated.
        if ref.instance and not name and contributes_storage(r, base):
            r.error('E_INHERITANCE_NAME', 'inherited storage requires an explicit as name',
                    edge, scope, [base])
