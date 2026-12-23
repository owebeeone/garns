//! R13–16. Ownership is an input to the immediate supports boundary only.
//! Child reference answers remain in the producer's coordinates.
use crate::{
    catalogue as q,
    db::{Cx, Db, Detail, Eval, Fact, Located, Scalar, Stop, Uses},
    scalar::{concrete, singleton},
};
use garns_decl::cst::{first_text, nodes};
use garns_kernel::{
    Category, EnvironmentId, Facet, FaultKind, SignatureId, Slot, Term,
    declarations::model::SymbolId,
    dependence::{Boolean, ConditionKind, Dep, Fault, Operand},
};

type Truth = Operand<q::Issue>;

// Keep the call distinct from its caller. A stalled cycle can retire a
// call without discarding an earlier hard result from another candidate.
pub(crate) async fn call(
    cx: &Cx<'_, '_>,
    site: q::Site,
    environment: q::Environment,
    mode: q::ValueMode,
    phase: q::Phase,
) -> Eval<Fact> {
    let request = q::Value { site, environment, mode, effects: false };
    let result = cx.get(request, cx.label(site, phase)).await;
    cx.db().decode_value(&result)
}

pub(crate) async fn requirement(
    cx: &Cx<'_, '_>,
    mut site: q::Site,
    env: EnvironmentId,
    owned: &[u32],
) -> Eval<Fact> {
    let db = cx.db();
    let Located { at, scope } = db.loc(site);
    if matches!(db.g().rule(at), "template_requires_clause" | "template_requires_all_clause")
        && let Some(expr) = singleton(at)
    {
        site = db.site(expr, scope);
    }
    // Even a skipped condition leaf must declare its evaluation mode.
    db.evaluators().value().validate_condition_modes(db.loc(site).at).map_err(
        |_| {
            let detail = Detail::Text("condition checks require explicit supports(...) or evaluate(...)");
            Stop::Failed(db.failure((FaultKind::ConstantInvalidValue, site, detail), Dep::default()))
        },
    )?;
    condition(cx, site, env, owned, false).await
}

async fn condition(
    cx: &Cx<'_, '_>,
    mut site: q::Site,
    env: EnvironmentId,
    owned: &[u32],
    operand: bool,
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
            "boolean_sequence" | "argument_boolean" | "grouped" => {}
            "evaluate_expr" => {
                // Mode declarations may enclose expressions, but an inner
                // condition cannot itself act as an expression.
                let inner = probe_site(db, child);
                if matches!(db.g().rule(db.loc(inner).at), "evaluate_expr" | "supports_expr") {
                    return Err(db.fail(FaultKind::ConstantUnsupported, site, Dep::default()));
                }
            }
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
    // Sequence already owns evaluation. Dispatch its scalar operators
    // directly, while named and applied terms still use source lookup.
    let formed = if operand && matches!(db.g().rule(db.loc(site).at), "sum" | "product" | "comparison") {
        crate::scalar::expression(
            cx,
            q::Reference {
                site,
                environment: db.env(env),
                mode: q::ReferenceMode::Ordinary,
                effects: cx.effects(),
            },
        )
        .await?
    } else {
        match cx.expr(site, env).await {
            // A runtime call may be inspected by supports, but it cannot
            // supply a compile-time Boolean. Preserve earlier lookup errors.
            Err(Stop::Failed(f))
                if db.diagnostic(&f.reported) == (FaultKind::SchedulerUnsupported, site, Detail::RuntimeCall) =>
            {
                return Err(db.fail_with(
                    FaultKind::ConstantUnsupported,
                    site,
                    Dep::default(),
                    Detail::Text("evaluate cannot execute a runtime call. Use supports to check its signature."),
                ));
            }
            result => result?,
        }
    };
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

// R3b and R14. A module's payload is independent of why a probe of
// that application was valid. Read the projected interface and the slot
// properties needed for formation, without repeating admission or selection.
fn success_proof(db: &Db<'_>, fact: Fact) -> Dep {
    use crate::projection::Children;
    let Term::Application { family, category: Category::Module, .. } = db.node(fact.term) else {
        return fact.deps[Facet::Validity];
    };
    let interface = fact.deps[Facet::Member];
    let Term::Family { signature, .. } = db.node(family) else { return interface };
    let children = db.children(fact.children);
    let Some(Children::Bindings(bindings)) = children.as_deref() else { return interface };
    db.union(interface, formation(db, signature, bindings))
}

pub(crate) fn formation(db: &Db<'_>, signature: SignatureId, bindings: &[(SymbolId, Fact)]) -> Dep {
    let mut proof = Dep::default();
    for (index, (symbol, actual)) in bindings.iter().enumerate() {
        let slot = {
            let store = db.store();
            let Some(formal) = store.signature_of(signature).formals.get(index) else { break };
            if *symbol != formal.symbol {
                break;
            }
            formal.slot.clone()
        };
        proof = db.union(proof, actual.deps[Facet::Validity]);
        if let Slot::Fixed { constraint, domain, .. } = slot {
            proof = db.union(proof, actual.deps[Facet::Kind]);
            if let Some(term) = constraint {
                let context = crate::compatible::context(db, domain, term);
                let facet = FaultKind::Constraint.admission_failure_facet(context);
                proof = db.union(proof, actual.deps[facet]);
            }
        }
    }
    proof
}

fn supports(db: &Db<'_>, answer: Eval<Fact>, owned: &[u32]) -> Eval<Fact> {
    let (value, proof) = match answer {
        Ok(fact) => {
            if db.store().contains_dependent(fact.term) {
                return Err(db.pending());
            }
            (true, success_proof(db, fact))
        }
        Err(Stop::Failed(report)) => {
            let mut store = db.store();
            let decision = store.db.classify(&report.reasons, owned);
            if !decision.soft {
                // Keep the chosen hard fault even when closing an earlier
                // condition makes that earlier one unconditional as well.
                return Err(Stop::Failed(q::FailureReport {
                    reasons: store.db.close(&report.reasons),
                    reported: if db.is_sealed(&report.reported) {
                        report.reported
                    } else {
                        db.seal(decision.fault)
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
        Box::pin(condition(cx, pos, env, roots, true)).await?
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
            checks.push(Truth::Failed(db.mandatory(&report)));
            if report.reasons.has_limit() {
                reported = report.reported;
            }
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
