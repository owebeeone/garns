//! Callable interfaces in supports expressions. Resolve the signature in its
//! provider's frame and the written arguments in the caller's frame.
use super::{
    Category, Cx, Db, Dep, Domain, EnvironmentId, Eval, Facet, Fact, FaultKind, Kind, Stop, SymbolId,
    Term, Uses, after_token, members, q,
};
use crate::db::ValidityEntity;
use garns_decl::cst::{first_text, has_token, nodes};
use garns_syntax::Value;
use garns_values::validity::{Leaf, ValidType};
use std::collections::HashMap;

fn collect<T>(db: &Db<'_>, failed: &mut Option<Stop>, result: Eval<T>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            *failed = Some(match failed.take() {
                Some(prior) => db.merge(prior, error),
                None => error,
            });
            None
        }
    }
}

pub(super) async fn call<'a>(
    cx: &Cx<'_, 'a>,
    key: q::Reference,
    at: &'a Value,
    receiver: Eval<Fact>,
) -> Eval<Fact> {
    let db = cx.db();
    let loc = db.loc(key.site);
    let site = db.site(at, loc.scope);
    let env = db.eid(key.environment);
    let mut failed = None;
    let args = operands(cx, at, site, env, &mut failed).await?;
    let receiver = receiver.map_err(|error| match failed.take() {
        Some(prior) => db.merge(error, prior),
        None => error,
    })?;
    let (id, bound) = callable(db, receiver, site, &mut failed)?;
    let decl = db.symbol(id);
    let unsupported = || db.fail(FaultKind::SchedulerUnsupported, site, Dep::default());
    let node = decl.origin.node().ok_or_else(unsupported)?;
    let predicate = decl.kind() == Kind::Predicate;
    if !(predicate
        || matches!(decl.kind(), Kind::Host | Kind::Method) && has_token(node, "function"))
    {
        return Err(unsupported());
    }
    let params = db.g().first(node, "parameters").ok_or_else(unsupported)?;
    let cause = receiver.deps[Facet::Member];
    // Form every needed type before deciding whether the call fits. Project
    // only dependencies that actually read a provider binding.
    let mut slots = Vec::new();
    let mut names = HashMap::new();
    for param in db.g().named(params, "parameter") {
        let name = first_text(param).ok_or_else(unsupported)?;
        let ty = after_token(param, ":").ok_or_else(unsupported)?;
        let at = db.site(ty, decl.scope);
        let resolved = cx.expr(at, bound).await;
        let expected = collect(
            db,
            &mut failed,
            db.through(receiver, resolved)
                .and_then(|fact| Ok((crate::scalar::signature_type(db, fact, at)?, fact))),
        );
        if names.insert(name, slots.len()).is_some() {
            return Err(db.fail(FaultKind::Constraint, site, Dep::default()));
        }
        slots.push((expected, false));
    }
    let output = if predicate {
        let symbol = db.core.intrinsic("Boolean").ok_or_else(unsupported)?;
        Some(Fact::closed(db.intern(Term::Nominal {
            symbol,
            category: Category::Type,
        })))
    } else {
        let result = after_token(node, ":").ok_or_else(unsupported)?;
        let at = db.site(result, decl.scope);
        let resolved = cx.expr(at, bound).await;
        collect(
            db,
            &mut failed,
            db.through(receiver, resolved).and_then(|fact| {
                crate::scalar::signature_type(db, fact, at)?;
                Ok(fact)
            }),
        )
    };
    let mut deps = check_arguments(cx, receiver, site, args, names, slots, failed).await?;
    let output = output.ok_or_else(unsupported)?;
    db.retain_probe(at, env, id, bound);
    deps[Facet::Type] = db.union(cause, output.deps[Facet::Value]);
    Ok(Fact::new(output.term, deps))
}

// The successful application itself can be the only use of the selected
// module. Resolve its concrete type definitions in the chosen frame. A bad
// definition is a body error, never a reason to retry another candidate.
pub(super) async fn selected_types(cx: &Cx<'_, '_>, site: q::Site, fact: Fact) -> Eval<Fact> {
    let db = cx.db();
    let term = db.unalias(fact.term);
    let Term::Application {
        family,
        category: Category::Module,
        ..
    } = db.node(term)
    else {
        return Ok(fact);
    };
    let Term::Family { symbol, .. } = db.node(family) else {
        return Ok(fact);
    };
    if db.symbol(symbol).kind() != Kind::Module || db.store().contains_dependent(term) {
        return Ok(fact);
    }
    let selected = cx
        .get(
            q::Selection {
                application: db.term(term),
            },
            cx.label(site, q::Phase::Source),
        )
        .await;
    let (owner, frame) = match &selected.choice {
        q::Outcome::Known { value, .. } => value,
        q::Outcome::Failed(report) => return Err(Stop::Failed(report.clone())),
        q::Outcome::Pending(id) => return Err(Stop::Pending(*id)),
    };
    let Some(scope) = db.symbol(db.sid(*owner)).members() else {
        return Ok(fact);
    };
    for (_, child) in db.core.names(scope).iter() {
        let decl = db.symbol(child);
        if decl.scope != scope || decl.kind() != Kind::Type || !decl.formals.is_empty() {
            continue;
        }
        let Some(node) = decl.origin.node() else {
            continue;
        };
        let at = db.site(node, scope);
        let request = q::Reference {
            site: at,
            environment: frame.environment,
            mode: q::ReferenceMode::Symbol(db.sym(child)),
            effects: false,
        };
        cx.read(request, at)
            .await
            .map_err(|error| db.close(error))?;
    }
    Ok(fact)
}

type Operand<'a> = (Option<&'a str>, q::Site, Option<(ValidType, Uses)>);

async fn operands<'a>(
    cx: &Cx<'_, 'a>,
    at: &'a Value,
    site: q::Site,
    env: EnvironmentId,
    failed: &mut Option<Stop>,
) -> Eval<Vec<Operand<'a>>> {
    let db = cx.db();
    let loc = db.loc(site);
    let mut args = Vec::new();
    // A bad operand remains an independent error even if lookup failed.
    for arg in db.g().named(at, "argument") {
        let rhs = after_token(arg, "=");
        let name = rhs.and_then(|_| first_text(arg));
        let value = rhs
            .or_else(|| nodes(arg).next())
            .ok_or_else(|| db.fail(FaultKind::ArgumentKind, site, Dep::default()))?;
        let operand = db.site(value, loc.scope);
        args.push((
            name,
            operand,
            collect(
                db,
                failed,
                crate::scalar::probe_argument(cx, operand, env).await,
            ),
        ));
    }
    Ok(args)
}

fn callable(
    db: &Db<'_>,
    receiver: Fact,
    site: q::Site,
    failed: &mut Option<Stop>,
) -> Eval<(SymbolId, EnvironmentId)> {
    Ok(match db.node(db.unalias(receiver.term)) {
        Term::Nominal { symbol, .. } => (symbol, db.empty()),
        Term::Bound {
            symbol,
            environment,
            ..
        } => (symbol, environment),
        Term::Member { .. } => return Err(failed.take().unwrap_or_else(|| db.pending())),
        // An open alias has no selected body yet. Check its signature when
        // rebound, keeping any independent failures in the written operands.
        Term::PendingApplication { family, .. }
            if members::declaration(db, family).is_some_and(|id| db.symbol(id).kind() == Kind::NameAlias) =>
        {
            return Err(failed.take().unwrap_or_else(|| db.pending()));
        }
        _ => {
            return Err(failed.take().unwrap_or_else(|| {
                db.fail(FaultKind::ArgumentKind, site, receiver.deps[Facet::Kind])
            }));
        }
    })
}

async fn check_arguments(
    cx: &Cx<'_, '_>,
    receiver: Fact,
    site: q::Site,
    args: Vec<Operand<'_>>,
    names: HashMap<&str, usize>,
    mut slots: Vec<(Option<(ValidType, Fact)>, bool)>,
    mut failed: Option<Stop>,
) -> Eval<Uses> {
    let db = cx.db();
    let cause = receiver.deps[Facet::Member];
    let mismatch = || db.fail(FaultKind::Constraint, site, cause);
    let mut deps = receiver.deps;
    let mut positional = 0;
    for (name, operand, actual) in args {
        let index = if let Some(name) = name {
            names.get(name).copied()
        } else {
            positional += 1;
            Some(positional - 1)
        };
        let Some((expected, used)) = index.and_then(|i| slots.get_mut(i)) else {
            collect::<()>(db, &mut failed, Err(mismatch()));
            continue;
        };
        if std::mem::replace(used, true) {
            collect::<()>(db, &mut failed, Err(mismatch()));
            continue;
        }
        if let (Some((expected, formal)), Some((actual, argument))) = (*expected, actual) {
            let proof = db.union(
                cause,
                db.union(argument[Facet::Type], formal.deps[Facet::Value]),
            );
            if actual.lists == 0
                && let Some(Leaf::Entity(id)) = actual.leaf
                && let ValidityEntity::ValueOf(ty) = db.validity_entity(id)
            {
                // Structural compatibility is a property of the value's type,
                // never a way to pass the declaration itself as a value.
                let mut required = formal;
                required.deps[Facet::Type] = db.union(cause, formal.deps[Facet::Value]);
                let result = crate::compatible::check(
                    cx,
                    Fact::new(ty, argument),
                    required,
                    Domain::only(Category::Value),
                    operand,
                )
                .await;
                collect(db, &mut failed, result);
            } else if actual != expected {
                collect::<()>(
                    db,
                    &mut failed,
                    Err(db.fail(FaultKind::ConstantOperandType, operand, proof)),
                );
            }
            deps[Facet::Validity] = db.union(
                deps[Facet::Validity],
                db.union(argument[Facet::Validity], proof),
            );
        }
    }
    if slots.iter().any(|(_, used)| !*used) {
        collect::<()>(db, &mut failed, Err(mismatch()));
    }
    if let Some(error) = failed {
        return Err(error);
    }
    Ok(deps)
}
