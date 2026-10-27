"""Declared inverse ends in the caller's selected component closure.

Discovery follows lexical selections, imports and owned/shared components, never
all instantiated modules in the resolver. Endpoints still match exact identities.
"""
from dataclasses import replace

from .model import Ref, Symbol, first, tokens, walk
from .templates import canonical


def inverse_fields(r, name):
    """Syntax-only index: exclude unrelated members before walking selections."""
    if not hasattr(r, '_inverse_fields'):
        index = {}
        for symbol in r.symbols:
            if symbol.kind != 'field':
                continue
            for modifier in walk(symbol.node):
                if modifier.get('node') == 'field_modifier':
                    words = tokens(modifier)
                    if len(words) == 2 and words[0] == 'inverse':
                        index.setdefault(words[1], set()).add(symbol.name)
        r._inverse_fields = index
    return r._inverse_fields.get(name, set())


def relationship_modules(r, target, scope, node):
    """Find selections without relying on semantic checking/declaration order."""
    from .collections import frames
    from .composition import selected, shared_bases

    pending = []
    # Keep the ordinary same-module inverse available in an unapplied definition.
    owner = target.symbol.scope.owner
    if owner and owner.kind == 'module':
        pending.append((Ref(owner, target.env, target.instance), ()))
    pending.extend((ref, ()) for ref in r.active_refs
                   if ref.symbol.kind in {'module', 'world'})

    current = scope
    while current:
        env = next((frame.env for frame in reversed(r.active_refs)
                    if frame.symbol is current.owner), {})
        for name, ref in current.names.items():
            if (ref.symbol.kind in {'instance', 'name_alias', 'package'} or
                    ref.symbol.kind == 'parameter' and 'component' in ref.symbol.flags):
                pending.append((r.lookup(name, current, env, node), ()))
        current = current.parent

    seen = set()
    while pending:
        ref, ancestors = pending.pop()
        if ref.symbol.kind == 'package':
            pending.extend((value, ancestors) for value in ref.symbol.members.names.values()
                           if value.symbol.kind in {'instance', 'name_alias', 'package'})
            continue
        if ref.symbol.kind in {'instance', 'name_alias'}:
            if ('instance', ref.symbol.uid, ref.identity()) in r.checking:
                continue
            ref = r.dereference(ref, ref.symbol.scope, node)
        if (ref.symbol.kind == 'parameter' and 'component' in ref.symbol.flags
                and ref.symbol.constraint):
            # Match member()'s abstract surface at generic checking time; selected
            # applications are visited again with their actual component identity.
            contract = r.resolve_type(ref.symbol.constraint, ref.symbol.constraint_scope,
                                      ref.env, 'constraint')
            ref = replace(contract, instance=ref.instance, surface=False)
        if ref.symbol.kind not in {'module', 'world'} or not ref.symbol.members:
            continue
        if ref.symbol.kind == 'world' and not any(
                frame.symbol is ref.symbol and frame.instance == ref.instance
                for frame in r.active_refs):
            continue  # Other application roots are not dependencies of this selection.
        key = ref.identity()
        if key in seen:
            continue
        seen.add(key)
        # Recursive ownership is diagnosed by check_creation, not by discovery.
        definition = (ref.symbol.uid, tuple((k, v.identity())
                      for k, v in sorted(ref.env.items())))
        if definition in ancestors or len(ancestors) >= 12:
            continue
        yield ref
        branch = ancestors + (definition,)
        with frames(r, ref):
            for name, child in ref.symbol.members.names.items():
                if not r.accessible(child, scope):
                    continue
                if child.symbol.kind in {'instance', 'name_alias'}:
                    pending.append((r.lookup(name, ref.symbol.members, ref.env, node), branch))
                elif child.symbol.kind == 'parameter' and 'component' in child.symbol.flags:
                    actual = ref.env.get(child.symbol.uid)
                    if actual and selected(r, actual):
                        pending.append((actual, branch))
            pending.extend((base, branch) for base in r.bases(ref, scope, node))
            pending.extend((base, branch) for base, visibility in shared_bases(r, ref, scope, node)
                           if r.accessible(Ref(Symbol('<shared>', 'shared', node,
                               ref.symbol.file, ref.symbol.members, visibility)), scope))


def inverse_member(r, target, name, scope, node):
    from .collections import frames, observe
    from .collection_types import fields

    field_names = inverse_fields(r, name)
    if not field_names:
        return None
    matches = {}
    for owner in relationship_modules(r, target, scope, node):
        with frames(r, owner):
            for candidate in owner.symbol.members.names.values():
                if candidate.symbol.kind != 'target' or not r.accessible(candidate, scope):
                    continue
                source = r.lookup(candidate.symbol.name, owner.symbol.members, owner.env, node)
                shape = first(source.symbol.node, 'type_ref')
                if not shape:
                    continue
                record = canonical(r, r.declaration_type(source, shape))
                for field_name in sorted(fields(r, record) & field_names):
                    field = r.member(record, field_name, scope, node)
                    modifiers = [n for n in walk(field.symbol.node)
                                 if n.get('node') == 'field_modifier'
                                 and tokens(n)[:1] == ['inverse']]
                    if not any(tokens(modifier)[1:] == [name] for modifier in modifiers):
                        continue
                    endpoint = canonical(r, r.value_type(field, scope, node))
                    while endpoint.symbol.name == 'optional' and len(endpoint.args) == 1:
                        endpoint = canonical(r, endpoint.args[0])
                    if endpoint.symbol.name != 'identity' or len(endpoint.args) != 1:
                        r.error('E_INVERSE_ROLE', 'inverse needs a declared identity relationship',
                                field.symbol.node, field.symbol.scope, [field])
                    if endpoint.args[0].identity() == target.identity():
                        matches[(source.identity(), field.symbol.uid)] = (source, field)
    if len(matches) > 1:
        r.error('E_INVERSE_AMBIGUOUS', 'multiple declared inverse ends named '+name, node,
                scope, [field for _, field in matches.values()])
    if matches:
        resource, _ = next(iter(matches.values()))
        observe(r, resource, scope, node)
        identity = Ref(r.builtins.names['identity'].symbol, args=(resource,))
        return Ref(r.builtins.names['list'].symbol, args=(identity,))
    return None
