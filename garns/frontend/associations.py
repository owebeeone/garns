"""Declared inverse ends within one owning module instance; no global name search."""
from .model import Ref, children, first, tokens, walk
from .templates import canonical


def inverse_member(r, target, name, scope, node):
    owner = target.symbol.scope.owner
    if owner is None or owner.kind not in {'module', 'assembly'}:
        return None
    matches = []
    for candidate in owner.members.names.values():
        if candidate.symbol.kind != 'target':
            continue
        source = Ref(candidate.symbol, target.env, target.instance)
        shape = first(source.symbol.node, 'type_ref')
        if not shape:
            continue
        record = r.resolve_type(shape, source.symbol.scope, source.env)
        if not record.symbol.members:
            continue
        for field in record.symbol.members.names.values():
            modifiers = [n for n in walk(field.symbol.node)
                         if n.get('node') == 'field_modifier' and tokens(n)[:1] == ['inverse']]
            if not any(tokens(modifier)[1:] == [name] for modifier in modifiers):
                continue
            endpoint = r.value_type(Ref(field.symbol, record.env, target.instance), scope, node)
            endpoint = canonical(r, endpoint)
            while endpoint.symbol.name == 'optional' and len(endpoint.args) == 1:
                endpoint = canonical(r, endpoint.args[0])
            if endpoint.symbol.name != 'identity' or len(endpoint.args) != 1:
                r.error('E_INVERSE_ROLE', 'inverse needs a declared identity relationship',
                        field.symbol.node, field.symbol.scope, [field])
            if endpoint.args[0].identity() == target.identity():
                matches.append((source, field))
    if len(matches) > 1:
        r.error('E_INVERSE_AMBIGUOUS', 'multiple declared inverse ends named '+name, node,
                scope, [field for _, field in matches])
    if matches:
        resource, _ = matches[0]
        identity = Ref(r.builtins.names['identity'].symbol, args=(resource,))
        return Ref(r.builtins.names['list'].symbol, args=(identity,))
    return None
