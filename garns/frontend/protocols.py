"""Reference binding for declared protocols; no workflow/queue execution or guard proof."""
from .model import Ref, Scope, Symbol, children, first, spelling, tokens


def protocol_value(r, scope, name, node, kind='protocol_value', typed=None):
    symbol = Symbol(name, kind, node, scope.owner.file, scope, declared_type=typed)
    symbol.members = Scope(scope, symbol)
    ref = Ref(symbol)
    scope.names[name] = ref
    return ref


def intrinsic(r, scope, name, node, result=None):
    ref = protocol_value(r, scope, name, node, 'protocol_function')
    ref.symbol.alias = result or protocol_value(r, Scope(scope, scope.owner),
                                               '<'+name+' result>', node)
    return ref


def catalogue(r, ref):
    from .semantics import expression, local, member_path
    symbol = ref.symbol
    owner = symbol.scope.owner
    if owner is None or owner.kind != 'target':
        r.error('E_CATALOGUE_OWNER', 'catalogue must belong to a resource', symbol.node,
                symbol.members)
    scope = Scope(symbol.members, symbol)
    target = Ref(owner, ref.env, ref.instance)
    local(scope, 'row', symbol.node, target)
    for prop in children(symbol.node, 'catalogue_property'):
        if tokens(prop)[0] == 'domain':
            for path in children(first(prop, 'path_list'), 'path'):
                r.attempt(member_path, r, target, path, scope)
        elif tokens(prop)[0] == 'value':
            r.attempt(expression, r, children(prop)[-1], scope, ref.env)


def workflow(r, ref):
    from .semantics import TYPE_NODES, callable_scope, expression
    symbol = ref.symbol
    scope = callable_scope(r, ref)
    # These names are introduced by the workflow protocol, never into package/global scope.
    intrinsic(r, scope, 'exact', symbol.node)
    intrinsic(r, scope, 'effect_key', symbol.node)
    intrinsic(r, scope, 'verified_receipts', symbol.node, r.builtins.names['Boolean'])
    protocol_value(r, scope, 'current_attempt_fence', symbol.node).symbol.alias = (
        r.builtins.names['Boolean'])
    protocol_value(r, scope, 'workflow_receipt', symbol.node)
    members = children(symbol.node, 'workflow_member')
    for member in members:
        if tokens(member)[0] == 'step':
            name = spelling(member)
            if name in scope.names:
                r.error('E_DUPLICATE_LOCAL', 'duplicate workflow step '+name, member, scope)
            typed = next(n for n in children(member) if n['node'] in TYPE_NODES)
            r.resolve_type(typed, scope, ref.env)
            handle = protocol_value(r, scope, name, member, 'record')
            field = Symbol('result', 'field', member, symbol.file, handle.symbol.members,
                           declared_type=typed)
            field.members = Scope(handle.symbol.members, field)
            handle.symbol.members.names['result'] = Ref(field, ref.env)
    for member in members:
        keyword = tokens(member)[0]
        if keyword == 'unique_active':
            for path in children(first(member, 'path_list'), 'path'):
                r.attempt(expression, r, path, scope, ref.env)
        elif keyword in {'request_digest', 'step'}:
            r.attempt(expression, r, first(member, 'expr_call'), scope, ref.env)
        elif keyword == 'complete':
            block = first(member, 'workflow_complete')
            for completion in children(block):
                # release active key is a closed protocol instruction with no lexical references.
                if completion['node'] == 'let_effect':
                    r.attempt(expression, r, completion, scope, ref.env)
                elif tokens(completion)[0] != 'release':
                    for child in children(completion):
                        r.attempt(expression, r, child, scope, ref.env)
        # Recovery productions contain closed protocol keywords, not user identifiers.


def coordination(r, ref):
    from .semantics import expression, local, member_path
    symbol = ref.symbol
    scope = Scope(symbol.members, symbol)
    target = expression(r, first(symbol.node, 'path'), scope, ref.env)
    if target.symbol.kind not in {'target', 'parameter', 'dependent'}:
        r.error('E_QUEUE_TARGET', 'coordination target must be a resource', symbol.node,
                scope, [target])
    scope.implicit_row = local(scope, 'row', symbol.node, target)
    for name in ['deployment_epoch', 'attempt_token', 'declared_limits', 'next_due',
                 'attempts_exhausted', 'terminal_unchanged', 'replay']:
        protocol_value(r, scope, name, symbol.node)
    for name in ['classified_transient_failure', 'attempts_remaining']:
        protocol_value(r, scope, name, symbol.node).symbol.alias = r.builtins.names['Boolean']
    intrinsic(r, scope, 'exact', symbol.node)
    status = r.member(target, 'status', scope, symbol.node)
    from .semantics import enum_expected
    state_enum = enum_expected(r, status, scope, symbol.node)

    def state(node):
        name = tokens(node)[0]
        if state_enum:
            r.member(state_enum, name, scope, node)
        else:
            r.error('E_QUEUE_STATUS', 'queue status needs a declared enum', node, scope)

    def visit(node):
        kind = node['node']
        if kind == 'path':
            if state_enum and tokens(node)[0] in state_enum.symbol.members.names:
                state(node)
            else:
                expression(r, node, scope, ref.env)
        elif kind == 'path_list':
            for path in children(node, 'path'):
                member_path(r, target, path, scope)
        elif kind == 'queue_assignment':
            named = first(node, 'name')
            name = tokens(named)[0]
            if name in scope.names:
                pass
            elif state_enum and name in state_enum.symbol.members.names:
                state(named)
            else:
                r.member(target, name, scope, named)
            for child in children(node):
                if child['node'] != 'name':
                    expression(r, child, scope, ref.env)
        elif kind == 'queue_state_list':
            for named in children(node, 'name'):
                state(named)
        elif kind == 'name_list':
            for named in children(node, 'name'):
                if state_enum and tokens(named)[0] in state_enum.symbol.members.names:
                    state(named)
                else:
                    r.member(target, tokens(named)[0], scope, named)
        elif kind in {'comparison', 'identifier', 'expr_call'}:
            expression(r, node, scope, ref.env)
        else:
            for child in children(node):
                visit(child)
    for prop in children(symbol.node):
        if prop['node'] not in {'name', 'path'}:
            r.attempt(visit, prop)


def protocol_receipt(r, scope, node, category):
    receipt = protocol_value(r, Scope(scope, scope.owner), '<'+category+' receipt>', node)
    receipt.symbol.flags.add(category+'_receipt')
    field = Symbol('pending_external_work', 'field', node, scope.owner.file,
                   receipt.symbol.members, alias=r.builtins.names['Boolean'])
    field.members = Scope(receipt.symbol.members, field)
    receipt.symbol.members.names[field.name] = Ref(field)
    return receipt


def preserved_receipt(r, target, node, scope, env):
    from .semantics import expression, member_path
    owner = target.symbol.scope.owner
    if tokens(node) == ['dedup_receipt'] and owner and owner.members:
        for ref in owner.members.names.values():
            if ref.symbol.kind == 'coordination':
                selected = expression(r, first(ref.symbol.node, 'path'),
                                      ref.symbol.members, env)
                if selected.symbol is target.symbol:
                    return protocol_receipt(r, scope, node, 'deduplication')
    return member_path(r, target, node, scope)
