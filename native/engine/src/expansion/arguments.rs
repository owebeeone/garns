//! LanguageH3. Classify syntax exclusive to template arguments before
//! reference lookup. A written pack call never reaches a runtime service.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact},
};
use garns_decl::cst::has_token;
use garns_kernel::{
    EnvironmentId, FaultKind, Term, TermId,
    declarations::{
        kinds::Kind,
        references::{Step, spine},
    },
    dependence::Dep,
};
use garns_syntax::Value;

fn optional_prefix(rule: &str) -> bool {
    matches!(rule, "prefix_optional" | "argument_optional")
}

fn union_syntax(db: &Db<'_>, at: &Value) -> bool {
    matches!(db.g().rule(at), "type_expr" | "argument_type_expr") && has_token(at, "|")
}

pub(crate) fn operands<'a>(db: &Db<'a>, at: &'a Value) -> Option<&'a Value> {
    if optional_prefix(db.g().rule(at)) || union_syntax(db, at) {
        Some(at)
    } else {
        db.g().first(at, "bracket_arguments")
    }
}

pub(crate) async fn argument(
    cx: &Cx<'_, '_>,
    site: q::Site,
    env: EnvironmentId,
    pack: bool,
) -> Option<Eval<Fact>> {
    let db = cx.db();
    let at = syntax(db, site);
    let g = db.g();
    if let Some(result) = constructor(cx, site, env, at).await {
        return Some(match result {
            Err(error) => Err(error),
            Ok((family, site)) => {
                let request = q::Apply {
                    receiver: db.term(family),
                    site,
                    environment: db.env(env),
                    formed: None,
                    effects: cx.effects(),
                };
                cx.read(request, site).await
            }
        });
    }
    if pack && let Ok(Some(view)) = spine(g, at) {
        if contains_call(&view.steps) {
            return Some(Err(db.fail(FaultKind::PackElementRuntime, site, Dep::default())));
        }
        if view.steps.iter().any(|s| matches!(s, Step::Bracket { .. })) {
            // An untyped pack operand uses the ordinary reference path
            // and carries the formation context through each bracket step.
            let request = q::Reference {
                site,
                environment: db.env(env),
                mode: q::ReferenceMode::Form(None),
                effects: cx.effects(),
            };
            return Some(cx.read(request, site).await);
        }
    }
    None
}

fn contains_call(steps: &[Step<'_>]) -> bool {
    // A without projection shares the Runtime step, but is not a call.
    steps.iter().any(|step| matches!(step, Step::Runtime { at } if has_token(at, "(")))
}

pub(super) async fn written(cx: &Cx<'_, '_>, site: q::Site, env: EnvironmentId) -> Eval<Fact> {
    match argument(cx, site, env, true).await {
        Some(value) => value,
        None => cx.expr(site, env).await,
    }
}

fn syntax<'a>(db: &Db<'a>, site: q::Site) -> &'a Value {
    let loc = db.loc(site);
    let mut at = loc.at;
    let g = db.g();
    while matches!(g.rule(at), "argument" | "grouped" | "boolean_sequence" | "argument_boolean" | "type_ref")
        && let Some(child) = crate::scalar::singleton(at)
    {
        at = child;
    }
    at
}

// Written arguments and patterns select the same intrinsic families.
// Each context then forms the operands under its own admission rules.
async fn constructor<'a>(
    cx: &Cx<'_, 'a>,
    site: q::Site,
    env: EnvironmentId,
    at: &'a Value,
) -> Option<Eval<(TermId, q::Site)>> {
    let db = cx.db();
    let symbol = if union_syntax(db, at) {
        db.core.type_union()
    } else if optional_prefix(db.g().rule(at)) || db.g().is(at, "optional_generic") {
        let Some(optional) = db.core.intrinsic("optional") else {
            return Some(Err(db.fail(FaultKind::Internal, site, Dep::default())));
        };
        optional
    } else {
        return None;
    };
    let site = db.site(at, db.loc(site).scope);
    let mode = q::ReferenceMode::Symbol(db.sym(symbol));
    let key = q::Reference { site, environment: db.env(env), mode, effects: cx.effects() };
    Some(cx.read(key, site).await.map(|family| (family.term, site)))
}

pub(crate) async fn pattern(cx: &Cx<'_, '_>, key: q::Reference) -> Option<Eval<Fact>> {
    let db = cx.db();
    let result = constructor(cx, key.site, db.eid(key.environment), syntax(db, key.site)).await?;
    Some(match result {
        Err(error) => Err(error),
        Ok((family, site)) => crate::selection::pattern_application(cx, key, family, site).await,
    })
}

// A runtime field has no constant index value. Preserve the distinction
// between a runtime index and an invalid constant such as true.
pub(super) async fn list_index(
    cx: &Cx<'_, '_>,
    at: q::Site,
    env: EnvironmentId,
    element: q::Site,
) -> Eval<Fact> {
    let db = cx.db();
    if let Ok(Some(view)) = spine(db.g(), db.loc(at).at)
        && contains_call(&view.steps)
    {
        return Err(db.fail(FaultKind::PackElementRuntime, element, Dep::default()));
    }
    let value = cx.expr(at, env).await?;
    if let Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } = db.node(db.unalias(value.term))
        && matches!(db.symbol(symbol).kind(), Kind::Field | Kind::Member | Kind::Value)
    {
        return Err(db.fail(FaultKind::PackElementRuntime, element, Dep::default()));
    }
    Ok(value)
}

// Only a resolved catalogue or a value of list type is runtime indexing.
// A type family, including list itself, still goes to template application.
pub(crate) async fn runtime_receiver(cx: &Cx<'_, '_>, term: TermId) -> Eval<bool> {
    let db = cx.db();
    let (symbol, env) = match db.node(term) {
        Term::Nominal { symbol, .. } => (symbol, db.empty()),
        Term::Bound { symbol, environment, .. } => (symbol, environment),
        _ => return Ok(false),
    };
    let decl = db.symbol(symbol);
    if decl.kind() == Kind::Catalogue {
        return Ok(true);
    }
    if !matches!(decl.kind(), Kind::Field | Kind::Member | Kind::Value) {
        return Ok(false);
    }
    let Some(ty) = decl.declaration().and_then(|d| d.declared_type) else { return Ok(false) };
    let at = db.site(ty, decl.members().unwrap_or(decl.scope));
    let mut term = db.unalias(cx.expr(at, env).await?.term);
    while let Term::Declared { target, transparent: true, .. } = db.node(term) {
        term = db.unalias(target);
    }
    let Term::Application { family, .. } = db.node(term) else { return Ok(false) };
    Ok(
        matches!(db.node(db.unalias(family)),Term::Family{symbol,..} if db.core.intrinsic("list")==Some(symbol)),
    )
}
