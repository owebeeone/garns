//! A qualified path selects a relation, a provider and a member of that
//! provider. Validate the graph-local identities before exposing the path.
use super::*;

pub(super) fn qualified_member(
    nodes: &[Node],
    worlds: &[Option<usize>],
    expr: &Expr,
    target: usize,
    member: usize,
) -> Result<(), Error> {
    let Some(Link::Name(provider)) = expr.children.first().map(|head| &head.link) else {
        return Err(bad("missing qualified query provider"));
    };
    let owner = &nodes[*provider];
    if member != target
        || !matches!(owner.kind, Kind::Module | Kind::World)
        || owner.path.split_last().map(|(_, p)| p)
            != nodes[member].path.split_last().map(|(_, p)| p)
        || worlds[*provider].is_some_and(|world| worlds[member] != Some(world))
        || !record_rows::contains(owner, &nodes[member])
        || !same_bindings(&owner.context, &nodes[member].context)
    {
        return Err(bad("wrong qualified query member"));
    }
    let [label] = expr.children.last().unwrap().children.as_slice() else {
        return Err(bad("missing qualified member label"));
    };
    if !matches!(label.link,Link::Name(receiver) if receiver == *provider) {
        return Err(bad("wrong qualified member receiver"));
    }
    Ok(())
}
