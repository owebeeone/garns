//! R13–16. Ownership is an input to the immediate supports boundary only.
//! Child reference answers remain in the producer's coordinates.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Located, Scalar, Stop, Uses},
    scalar::{concrete, singleton},
};
use garns_decl::cst::{first_text, nodes};
use garns_kernel::{
    EnvironmentId, Facet, FaultKind,
    dependence::{Boolean, ConditionKind, Dep, Fault, Operand},
};

type Truth = Operand<q::Issue>;

pub(crate) async fn requirement(
    cx: &Cx<'_, '_>,
    mut site: q::Site,
    env: EnvironmentId,
    owned: &[u32],
) -> Eval<Fact> {
    let db = cx.db();
    let mut invert = false;
    loop {
        let Located { at, scope } = db.loc(site);
        let rule = db.g().rule(at);
        let Some(child) = singleton(at) else {
            if !matches!(rule, "boolean_sequence" | "argument_boolean") {
                break;
            }
            let formed = sequence(cx, site, env, Some(owned)).await?;
            return boolean(db, site, formed, invert);
        };
        let child = db.site(child, scope);
        match rule {
            "template_requires_clause"
            | "template_requires_all_clause"
            | "boolean_sequence"
            | "argument_boolean"
            | "grouped"
            | "evaluate_expr" => {}
            "not_expr" => invert = !invert,
            "supports_expr" => {
                let result = cx.probe(probe_site(db, child), env).await;
                let formed = supports(db, result, owned)?;
                return boolean(db, site, formed, invert);
            }
            _ => break,
        }
        site = child;
    }
    let formed = cx.expr(site, env).await?;
    boolean(db, site, formed, invert)
}

// Preserve the Probe mode down to the reference itself.
fn probe_site(db: &Db<'_>, mut site: q::Site) -> q::Site {
    loop {
        let Located { at, scope } = db.loc(site);
        if matches!(db.g().rule(at), "boolean_sequence" | "argument_boolean" | "grouped")
            && let Some(only) = singleton(at)
        {
            site = db.site(only, scope);
        } else {
            return site;
        }
    }
}

fn boolean(db: &Db<'_>, site: q::Site, fact: Fact, invert: bool) -> Eval<Fact> {
    let Scalar::Bool(value) = concrete(db, site, fact)? else {
        return Err(db.fail(FaultKind::ConstantOperandType, site, fact.deps[Facet::Type]));
    };
    if !invert {
        return Ok(fact);
    }
    let mut deps = Uses::default();
    deps[Facet::Value] = fact.deps[Facet::Value];
    deps[Facet::Validity] = fact.deps[Facet::Validity];
    Ok(Fact::new(db.constant(Scalar::Bool(!value))?, deps))
}

fn supports(db: &Db<'_>, answer: Eval<Fact>, owned: &[u32]) -> Eval<Fact> {
    let (value, proof) = match answer {
        Ok(fact) => {
            if db.store().contains_dependent(fact.term) {
                return Err(db.pending());
            }
            (true, fact.deps[Facet::Validity])
        }
        Err(Stop::Failed(report)) => {
            let mut store = db.store();
            let decision = store.db.classify(&report.reasons, owned);
            if !decision.soft {
                // Keep the chosen hard fault even when closing an earlier
                // condition makes that earlier one unconditional as well.
                return Err(Stop::Failed(q::FailureReport {
                    reasons: store.db.close(&report.reasons),
                    reported: if store.db.causes(&report.reasons) == Dep::default() {
                        report.reported
                    } else {
                        decision.fault
                    },
                }));
            }
            (false, store.db.causes(&report.reasons))
        }
        Err(pending) => return Err(pending),
    };
    let mut deps = Uses::default();
    deps[Facet::Value] = proof;
    deps[Facet::Validity] = proof;
    Ok(Fact::new(db.constant(Scalar::Bool(value))?, deps))
}

// Turn the flat CST into ranges. Conjunction binds more tightly than
// disjunction and implication associates to the right.
fn operands(db: &Db<'_>, site: q::Site) -> Eval<Vec<(q::Site, Option<Boolean>)>> {
    let Located { at, scope } = db.loc(site);
    let malformed = || db.fail(FaultKind::ConstantUnsupported, site, Default::default());
    let mut parts = nodes(at);
    let mut result = Vec::new();
    loop {
        let operand = parts.next().ok_or_else(malformed)?;
        let after = match parts.next() {
            Some(op) => Some(match first_text(op) {
                Some("and") => Boolean::And,
                Some("or") => Boolean::Or,
                Some("implies") => Boolean::Implies,
                _ => return Err(malformed()),
            }),
            None => None,
        };
        result.push((db.site(operand, scope), after));
        if after.is_none() {
            return Ok(result);
        }
    }
}

async fn operand(cx: &Cx<'_, '_>, pos: q::Site, env: EnvironmentId, owned: Option<&[u32]>) -> Eval<Truth> {
    let fact = if let Some(roots) = owned {
        // Only nested requirement groups can enter sequence again here.
        Box::pin(requirement(cx, pos, env, roots)).await?
    } else {
        cx.expr(pos, env).await?
    };
    truth(cx.db(), pos, fact)
}

pub(crate) async fn sequence(
    cx: &Cx<'_, '_>,
    site: q::Site,
    env: EnvironmentId,
    owned: Option<&[u32]>,
) -> Eval<Fact> {
    use Boolean::{And, Implies, Or};
    let db = cx.db();
    let parts = operands(db, site)?;
    let mut implicands = Vec::new();
    let mut deferred = None;
    for clause in parts.split_inclusive(|(_, op)| *op == Some(Implies)) {
        let mut disjunction = Vec::new();
        for group in clause.split_inclusive(|(_, op)| *op == Some(Or)) {
            let mut conjunction = Vec::new();
            for &(pos, _) in group {
                let value = match operand(cx, pos, env, owned).await {
                    Ok(answer) => answer,
                    Err(Stop::Pending(id)) => {
                        deferred.get_or_insert(id);
                        Truth::Pending
                    }
                    Err(Stop::Failed(report)) => {
                        // After the first failure every later operand is
                        // mandatory, even across a disjunction or implication.
                        let rest = parts.iter().skip_while(|(at, _)| *at != pos).skip(1);
                        return Err(validate(cx, env, owned, deferred, report, rest).await);
                    }
                };
                let short = matches!(value, Truth::Known(false, _));
                conjunction.push(value);
                if short {
                    break;
                }
            }
            let value = decide(db, And, conjunction);
            let short = matches!(value, Truth::Known(true, _));
            disjunction.push(value);
            if short {
                break;
            }
        }
        let value = decide(db, Or, disjunction);
        if matches!(value, Truth::Known(false, _))
            && clause.last().is_some_and(|(_, op)| *op == Some(Implies))
        {
            // A false antecedent decides without visiting its consequent.
            implicands.push(db.store().db.decisive(Implies, [value]));
            break;
        }
        implicands.push(value);
    }
    let mut rev = implicands.into_iter().rev();
    let mut value = rev.next().ok_or_else(|| db.fail(FaultKind::Internal, site, Dep::default()))?;
    for antecedent in rev {
        value = db.store().db.decisive(Implies, [antecedent, value]);
    }
    match value {
        Truth::Known(value, deps) => Ok(Fact::new(db.constant(Scalar::Bool(value))?, deps)),
        Truth::Pending => Err(deferred.map(Stop::Pending).unwrap_or_else(|| db.pending())),
        _ => Err(db.fail(FaultKind::Internal, site, Dep::default())),
    }
}

async fn validate<'s>(
    cx: &Cx<'_, '_>,
    env: EnvironmentId,
    owned: Option<&[u32]>,
    pending: Option<q::Obligations>,
    first: q::FailureReport,
    rest: impl Iterator<Item = &'s (q::Site, Option<Boolean>)>,
) -> Stop {
    let db = cx.db();
    if first.reasons.conditions().iter().all(|c| {
        !c.fault.permits_rejection() || matches!(c.kind, ConditionKind::AnyOf(dep) if dep == Dep::default())
    }) {
        return Stop::Failed(first);
    }
    let mut reported = first.reported;
    let mut checks = Vec::new();
    if pending.is_some() {
        checks.push(Truth::Pending);
    }
    checks.push(Truth::Failed(first.reasons));
    for &(pos, _) in rest {
        if let Err(Stop::Failed(report)) = operand(cx, pos, env, owned).await {
            if report.reasons.has_limit() {
                reported = report.reported;
            }
            checks.push(Truth::Failed(report.reasons));
        }
    }
    let result = decide(db, Boolean::And, checks);
    if let Truth::PendingValidation(ref reasons) = result
        && let (Some(id), Some(roots)) = (pending, owned)
        && db.store().db.classify(reasons, roots).soft
    {
        return Stop::Pending(id);
    }
    match result {
        Truth::Failed(reasons) | Truth::PendingValidation(reasons) => {
            Stop::Failed(q::FailureReport { reasons, reported })
        }
        _ => db.pending(),
    }
}

fn truth(db: &Db<'_>, site: q::Site, fact: Fact) -> Eval<Truth> {
    match concrete(db, site, fact)? {
        Scalar::Bool(value) => Ok(Truth::Known(value, fact.deps)),
        _ => Err(db.fail(FaultKind::ConstantOperandType, site, fact.deps[Facet::Type])),
    }
}

fn decide(db: &Db<'_>, op: Boolean, mut operands: Vec<Truth>) -> Truth {
    if operands.len() == 1 {
        return operands.remove(0);
    }
    db.store().db.decisive(op, operands)
}
