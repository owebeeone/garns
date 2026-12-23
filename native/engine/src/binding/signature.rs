//! Header requests have no effects. Slots read their own declaration prefix,
//! and nested family contracts go back through the same scheduler.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop, Uses},
    reference,
};
use garns_decl::cst::descendant_tokens;
use garns_kernel::{
    self as k, Category, EnvironmentId, FaultKind, Slot, Term,
    declarations::{
        kinds::ParameterKind,
        model::{Entity, FormalRole, SymbolId},
        references::spine,
    },
};

fn output<T>(result: Eval<(T, Uses)>) -> q::Outcome<T> {
    match result {
        Ok((value, deps)) => q::Outcome::Known { value, deps },
        Err(Stop::Pending(id)) => q::Outcome::Pending(id),
        Err(Stop::Failed(f)) => q::Outcome::Failed(f),
    }
}

fn read<T: Copy>(outcome: &q::Outcome<T>) -> Eval<(T, Uses)> {
    match outcome {
        q::Outcome::Known { value, deps } => Ok((*value, *deps)),
        q::Outcome::Pending(id) => Err(Stop::Pending(*id)),
        q::Outcome::Failed(f) => Err(Stop::Failed(f.clone())),
    }
}

pub(crate) async fn signature_for(
    cx: &Cx<'_, '_>,
    id: SymbolId,
    env: EnvironmentId,
    at: q::Site,
) -> Eval<k::SignatureId> {
    let db = cx.db();
    let family = q::Family { symbol: db.sym(id), environment: db.env(env) };
    let answer = cx.get(q::Signature { family }, cx.label(at, q::Phase::Source)).await;
    Ok(db.signature(read(answer.as_ref())?.0))
}

pub(crate) async fn slot_for(
    cx: &Cx<'_, '_>,
    id: SymbolId,
    env: EnvironmentId,
    at: q::Site,
) -> Eval<(Slot, Uses)> {
    let db = cx.db();
    let key = q::Slot { formal: db.sym(id), environment: db.env(env) };
    let answer = cx.get(key, cx.label(at, q::Phase::Source)).await;
    let (value, deps) = read(answer.as_ref())?;
    Ok((db.slot(value), deps))
}

pub(crate) async fn signature(cx: &Cx<'_, '_>, key: q::Signature) -> q::Outcome<q::SignatureId> {
    output(header(cx, key.family).await)
}

pub(crate) async fn slot(cx: &Cx<'_, '_>, key: q::Slot) -> q::Outcome<q::SlotId> {
    let db = cx.db();
    let result = contract(cx, db.sid(key.formal), db.eid(key.environment)).await;
    output(result.map(|(slot, deps)| (db.slot_id(slot), deps)))
}

fn malformed(db: &Db<'_>) -> Stop {
    db.fail(FaultKind::Internal, q::Site(0), Default::default())
}

// A type, role or target constraint through a creation needs the actual owning
// instance. Defer it until ordinary admission, never create during a header.
fn instance_constraint(db: &Db<'_>, site: q::Site, issue: &q::Issue) -> bool {
    use garns_kernel::declarations::{kinds::Kind, references::Step};
    let loc = db.loc(site);
    let Ok(Some(path)) = spine(db.g(), loc.at) else {
        return false;
    };
    db.issue(issue) == (FaultKind::SchedulerUnsupported, site)
        && matches!(path.steps.as_slice(), [Step::Member { .. }, ..])
        && path.name.and_then(|name| db.core.lookup(name, loc.scope))
            .is_some_and(|id| db.symbol(id).kind() == Kind::Instance)
}

fn component_surface_argument(db: &Db<'_>, site: q::Site, issue: &q::Issue) -> bool {
    use garns_kernel::declarations::{kinds::Kind, references::Step};
    let (FaultKind::SchedulerUnsupported, denied) = db.issue(issue) else {
        return false;
    };
    let loc = db.loc(site);
    let Ok(Some(path)) = spine(db.g(), loc.at) else {
        return false;
    };
    let [.., Step::Bracket { arguments, .. }, Step::Member { name: "Surface", .. }] = path.steps.as_slice() else {
        return false;
    };
    arguments.iter().any(|arg| {
        denied == db.site(arg, loc.scope)
            && spine(db.g(), arg).ok().flatten().is_some_and(|argument| {
                argument.steps.is_empty()
                    && argument.name.and_then(|name| db.core.lookup(name, loc.scope))
                        .is_some_and(|id| db.symbol(id).kind() == Kind::Instance)
            })
    })
}

async fn contract(cx: &Cx<'_, '_>, id: SymbolId, env: EnvironmentId) -> Eval<(Slot, Uses)> {
    let db = cx.db();
    let decl = db.symbol(id);
    let Entity::Formal(f) = &decl.entity else { return Err(malformed(db)) };
    if f.role == FormalRole::Pack {
        return Ok((Slot::Pack, Uses::default()));
    }
    let domain = reference::domain(db, id);
    let mut deps = Uses::default();
    let constraint = if let Some(node) = f.constraint {
        let at = db.site(node, f.constraint_scope);
        let deferred = || {
            db.intern(Term::PendingValue {
                syntax: at.0,
                environment: env,
            })
        };
        if f.role == FormalRole::Tagged(ParameterKind::Policy)
            && super::policy_target(db, at).is_some()
        {
            Some(deferred())
        } else {
            Some(match cx.expr(at, env).await {
                Ok(value) => {
                    deps = value.deps;
                    if db.store().contains_dependent(value.term) {
                        deferred()
                    } else {
                        value.term
                    }
                }
                // Headers cannot access a component. Defer an applied surface
                // with a component argument to ordinary slot admission, where
                // the caller's creation permissions and bindings are available.
                Err(Stop::Failed(error))
                    if matches!(
                        f.role,
                        FormalRole::Module | FormalRole::Tagged(ParameterKind::Component)
                    ) && component_surface_argument(db, at, &error.reported) =>
                {
                    deferred()
                }
                Err(Stop::Failed(error))
                    if matches!(
                        f.role,
                        FormalRole::Tagged(ParameterKind::Type | ParameterKind::Role | ParameterKind::Target)
                    ) && instance_constraint(db, at, &error.reported) =>
                {
                    deferred()
                }
                Err(Stop::Pending(_)) => deferred(),
                Err(error) => return Err(error),
            })
        }
    } else if decl.origin.node().is_none() && f.role == FormalRole::Tagged(ParameterKind::Target) {
        // The intrinsic identity[R] requires the same admission as a keyed
        // target formal, even for arguments forwarded through other families.
        let symbol = db.core.intrinsic("resource").ok_or_else(|| malformed(db))?;
        Some(db.intern(Term::Nominal { symbol, category: Category::Target }))
    } else {
        None
    };
    let family = if matches!(f.role, FormalRole::Family { .. }) {
        let site = db.site(decl.origin.node().ok_or_else(|| malformed(db))?, decl.scope);
        Some(signature_for(cx, id, env, site).await?)
    } else {
        None
    };
    Ok((Slot::Fixed { domain, constraint, default: None, family }, deps))
}

async fn header(cx: &Cx<'_, '_>, key: q::Family) -> Eval<(q::SignatureId, Uses)> {
    let db = cx.db();
    let env = db.eid(key.environment);
    let owner = db.symbol(db.sid(key.symbol));
    let mut formals = Vec::with_capacity(owner.formals.len());
    let mut deps = Uses::default();
    for &symbol in &owner.formals {
        let decl = db.symbol(symbol);
        let Entity::Formal(f) = &decl.entity else { return Err(malformed(db)) };
        let (mut slot, use_site) = if let Some(node) = decl.origin.node() {
            slot_for(cx, symbol, env, db.site(node, decl.scope)).await?
        } else {
            // Intrinsic parameters have no authored sites or expressions.
            contract(cx, symbol, env).await?
        };
        deps = db.join(deps, use_site);
        if let Slot::Fixed { ref mut default, .. } = slot
            && let Some(node) = f.default
        {
            let at = db.site(node, f.constraint_scope);
            *default = Some(match f.role {
                FormalRole::Tagged(ParameterKind::Value) => {
                    db.intern(Term::PendingValue { syntax: at.0, environment: env })
                }
                FormalRole::Tagged(ParameterKind::Component) => {
                    let view = spine(db.g(), node)
                        .ok()
                        .flatten()
                        .ok_or_else(|| db.fail(FaultKind::SchedulerUnsupported, at, Default::default()))?;
                    let template =
                        db.intern(Term::Variable { symbol, domain: k::Domain::only(Category::Component) });
                    db.intern(Term::PendingReference {
                        syntax: at.0,
                        steps: view.steps.len() as u32,
                        template,
                    })
                }
                _ => match cx.expr(at, env).await {
                    Ok(value) => value.term,
                    Err(Stop::Pending(_)) => db.intern(Term::PendingValue { syntax: at.0, environment: env }),
                    Err(error) => return Err(error),
                },
            });
        }
        let constraint_spelling = f.constraint.map(|node| {
            db.store()
                .constraint_spelling(descendant_tokens(node).map(|t| (t.kind, t.text.clone())).collect())
        });
        formals.push(k::Formal { symbol, slot, constraint_spelling });
    }
    let signature = k::Signature { formals };
    // Specialization captures may include several independent pack tails.
    if let Some(node) = owner.origin.node()
        && !db.g().is(node, "specialization_decl")
    {
        signature
            .validate()
            .map_err(|error| db.fail(error.kind, db.site(node, owner.scope), Default::default()))?;
    }
    let id = db.store().signature(signature);
    Ok((db.signature_id(id), deps))
}

/// The same routine is used for omitted primary arguments and unmatched
/// specialization captures. Re-read the syntax under the binding so far,
/// even if the header already knew its symbolic type.
pub(crate) async fn form_default(cx: &Cx<'_, '_>, formal: &k::Formal, env: EnvironmentId) -> Eval<Fact> {
    let db = cx.db();
    let decl = db.symbol(formal.symbol);
    let Entity::Formal(f) = &decl.entity else { return Err(malformed(db)) };
    let Some(node) = f.default else {
        let at = decl.origin.node().map_or(q::Site(0), |n| db.site(n, decl.scope));
        return Err(db.fail(FaultKind::UnboundSpecializationParameter, at, Default::default()));
    };
    super::form(cx, db.site(node, f.constraint_scope), env, Some(&formal.slot), env).await
}
