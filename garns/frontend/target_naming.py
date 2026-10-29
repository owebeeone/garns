"""Bind target metadata as ordinary modules, without interpreting naming policy."""
from .model import first
from .composition import selected
from ..cst import declaration_clause


def resolve_attachment(r, ref, clause_kind):
    clause = declaration_clause(ref.symbol.node, clause_kind)
    if clause is None:
        return None
    scope = ref.symbol.scope
    target = r.resolve_type(first(clause, 'type_ref'), scope, ref.env, 'type')
    target = r.dereference(target, scope, clause)
    if selected(r, target) or target.symbol.kind not in {'module', 'parameter', 'dependent'}:
        r.error('E_TARGET_MODULE', 'target metadata requires a module definition', clause, scope, [target])
    if target.symbol.kind == 'parameter' and 'module' not in target.symbol.flags:
        r.error('E_TARGET_MODULE', 'target metadata requires a module parameter', clause, scope, [target])
    return target
