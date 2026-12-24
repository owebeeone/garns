//! Resolve a bare name before applying the suffixes of a reference.
use super::{Cx, Db, Dep, EnvironmentId, Eval, Fact, FaultKind, ScopeRole, SymbolId, members, q};

pub(super) fn lookup(db: &Db<'_>, site: q::Site, name: &str) -> Option<SymbolId> {
    let loc = db.loc(site);
    // Base labels belong to the derived body. A label equal to its
    // definition's name must not capture that name in the base header.
    let binding = db.core.lookup(name, loc.scope);
    if let Some(id) = binding
        && db.symbol(id).scope == loc.scope
        && db.symbol(id).origin.node().is_some_and(|n| db.g().is(n, "base_spec"))
        && let ScopeRole::Owned(owner) = db.core.scope(loc.scope).role
        && let Some(node) = db.symbol(owner).origin.node()
        && db.g().named(node, "base_spec").any(|spec| {
            let Some(base) = db.g().first(spec, "type_ref") else { return false };
            let mut todo = vec![base];
            while let Some(part) = todo.pop() {
                if std::ptr::eq(part, loc.at) {
                    return true;
                }
                todo.extend(garns_decl::cst::nodes(part));
            }
            false
        })
    {
        return db.core.scope(loc.scope).parent.and_then(|parent| db.core.lookup(name, parent));
    }
    binding
}

pub(super) async fn inherited(
    cx: &Cx<'_, '_>,
    key: q::Reference,
    name: &str,
    env: EnvironmentId,
) -> Eval<Fact> {
    let db = cx.db();
    let site = key.site;
    let loc = db.loc(site);
    let member = |receiver| q::Member {
        receiver,
        name: db.name(name),
        scope: db.scope_id(loc.scope),
        requester: key.environment,
        inherited_from: None,
        probe: key.mode == q::ReferenceMode::Probe,
        effects: key.effects,
    };
    let mut current = Some(loc.scope);
    let mut answer = None;
    while let Some(scope) = current {
        let layer = db.core.scope(scope);
        if let ScopeRole::Owned(owner) = layer.role {
            answer = members::inherited(
                cx,
                owner,
                env,
                member,
                (loc.scope, env),
                Some(site),
                None,
            )
            .await;
            if answer.is_some() {
                break;
            }
        }
        current = layer.parent;
    }
    answer.unwrap_or_else(|| {
        Err(db.fail_with(
            FaultKind::Name,
            site,
            Dep::default(),
            crate::db::Detail::Name(db.name(name)),
        ))
    })
}
