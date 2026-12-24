use super::{Cx, Db, Eval, Facet, Fact, FaultKind, Term, k, nodes, q};

// A policy port describes the identity its callable receives. It is not
// a runtime call during header construction. Resolve the target in the
// receiving prefix and the parameter in the provider's captured instance.
pub(super) fn policy_target(db: &Db<'_>, site: q::Site) -> Option<q::Site> {
    use k::declarations::references::{Step, spine};
    let loc = db.loc(site);
    let path = spine(db.g(), loc.at).ok()??;
    let [Step::Runtime { at }] = path.steps.as_slice() else {
        return None;
    };
    if !matches!(path.name?, "context" | "row")
        || db.core.lookup(path.name?, loc.scope) != db.core.intrinsic(path.name?)
        || garns_decl::cst::first_text(at) != Some("(")
    {
        return None;
    }
    let mut args = nodes(at);
    let arg = args.next()?;
    if args.next().is_some() || !db.g().is(arg, "argument") || nodes(arg).count() != 1 {
        return None;
    }
    Some(db.site(nodes(arg).next()?, loc.scope))
}
pub(super) async fn contract(cx: &Cx<'_, '_>, actual: Fact, required: Fact, site: q::Site) -> Eval<()> {
    use k::declarations::kinds::Kind;
    let db = cx.db();
    let fail = || {
        db.fail(
            FaultKind::Constraint,
            site,
            db.join(actual.deps, required.deps)[Facet::Type],
        )
    };
    let (id, frame) = match db.node(db.unalias(actual.term)) {
        Term::Bound {
            symbol,
            environment,
            ..
        } => (symbol, environment),
        Term::Nominal { symbol, .. } => (symbol, db.empty()),
        _ => return Err(fail()),
    };
    let decl = db.symbol(id);
    if decl.kind() != Kind::Policy {
        return Err(fail());
    }
    let params = db
        .g()
        .first(decl.origin.node().ok_or_else(fail)?, "parameters")
        .ok_or_else(fail)?;
    let mut items = nodes(params);
    let arg = items.next().ok_or_else(fail)?;
    if items.next().is_some() {
        return Err(fail());
    }
    let ty = garns_decl::cst::after_token(arg, ":").ok_or_else(fail)?;
    let ty = cx.expr(db.site(ty, decl.scope), frame).await?.term;
    let Term::Application {
        family, arguments, ..
    } = db.node(db.unalias(ty))
    else {
        return Err(fail());
    };
    let Term::Family { symbol, .. } = db.node(family) else {
        return Err(fail());
    };
    let resource = db.store().element(arguments, 0).ok_or_else(fail)?;
    if Some(symbol) != db.core.intrinsic("identity")
        || !db.store().equivalent(resource, required.term)
    {
        return Err(fail());
    }
    Ok(())
}
