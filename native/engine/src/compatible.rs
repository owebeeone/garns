//! Compatibility is keyed by the underlying pair. Evidence from the caller
//! belongs to this admission, never to a shared proof about two terms.
use crate::{
    binding, catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop},
};
use garns_decl::cst::descendant_tokens;
use garns_kernel::{
    Category, Domain, EnvironmentId, FaultKind, Term, TermId,
    declarations::{
        kinds::{Kind, Modifier, Visibility},
        model::{Entity, SymbolId},
    },
    dependence::Dep,
    faults::AdmissionContext,
};
use std::collections::HashSet;

pub(crate) fn context(db: &Db<'_>, domain: Domain, constraint: TermId) -> AdmissionContext {
    let constraint = db.unalias(constraint);
    if domain == Domain::only(Category::Value) {
        AdmissionContext::Value
    } else if matches!(db.node(constraint), Term::Surface(_))
        || matches!(
            kind(db, constraint),
            Some(Kind::Signature | Kind::Record | Kind::Context | Kind::ValueType)
        )
    {
        AdmissionContext::Structural
    } else {
        AdmissionContext::General
    }
}

pub(crate) async fn check(
    cx: &Cx<'_, '_>,
    actual: Fact,
    expected: Fact,
    domain: Domain,
    site: q::Site,
) -> Eval<()> {
    let db = cx.db();
    let mut term = db.unalias(actual.term);
    let constraint = db.unalias(expected.term);
    let value = domain == Domain::only(Category::Value);
    if value && let Term::Constant { ty, .. } = db.node(term) {
        term = ty;
    }
    // A component is an instance of its applied module. Test nominal
    // requirements against that definition without changing the bound value.
    let component = domain == Domain::only(Category::Component);
    let definition = match db.node(term) {
        Term::Component { definition, .. } if component => db.unalias(definition),
        _ => term,
    };
    let required = match db.node(constraint) {
        Term::Surface(inner) => db.unalias(inner),
        _ => constraint,
    };
    if (component || domain == Domain::only(Category::Module))
        && kind(db, required) == Some(Kind::Module)
        && let Term::Application { family, .. } = db.node(definition)
        && let Term::Family {
            symbol,
            environment,
            ..
        } = db.node(family)
    {
        // A zero-parameter module and its implicit empty application
        // describe the same surface only in the same enclosing frame.
        if db.symbol(symbol).formals.is_empty() {
            let identical = match db.node(required) {
                Term::Nominal { symbol: id, .. } => id == symbol && environment == db.empty(),
                Term::Bound {
                    symbol: id,
                    environment: frame,
                    ..
                } => id == symbol && frame == environment,
                _ => false,
            };
            if identical {
                return Ok(());
            }
        }
        if required == constraint && component {
            if matches!(db.node(required), Term::Family { .. }) && required != family {
                return Err(db.fail(FaultKind::Constraint, site, Dep::default()));
            }
            term = definition;
        }
    }
    let context = context(db, domain, constraint);
    let request =
        q::Compatible::new(db.term(term), db.term(constraint), |item| db.term(db.unalias(db.tid(item))));
    let answer = cx.get(request, cx.label(site, q::Phase::Source)).await;
    match answer.as_ref() {
        q::Outcome::Known { .. } => Ok(()),
        q::Outcome::Pending(id) => Err(Stop::Pending(*id)),
        q::Outcome::Failed(report) => {
            if db.issue(&report.reported) == (FaultKind::ConstantUnsupported, q::Site(0)) {
                return Err(db.fail(FaultKind::ConstantUnsupported, site, Dep::default()));
            }
            let mut fault = db.fault(&report.reported);
            if db.issue(&report.reported).1 != q::Site(0)
                || !(fault.structural_constraint_non_match() || fault.family_signature_non_match())
            {
                return Err(Stop::Failed(report.clone()));
            }
            // A scalar intent is nominal. Checking the primitive payload type
            // does not run a predicate or make the mismatch payload-dependent.
            if value && kind(db, constraint) == Some(Kind::BuiltinType) {
                fault = FaultKind::ConstantOperandType;
            }
            let facet = fault.admission_failure_facet(context);
            Err(db.fail(fault, site, db.union(actual.deps[facet], expected.deps[facet])))
        }
    }
}

fn kind(db: &Db<'_>, mut term: TermId) -> Option<Kind> {
    loop {
        match db.node(db.unalias(term)) {
            Term::Declared { reference, .. } => term = reference,
            Term::Application { family, .. } => term = family,
            Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } | Term::Family { symbol, .. } => {
                return Some(db.symbol(symbol).kind());
            }
            _ => return None,
        }
    }
}

// Site zero means the requester. The diagnostic gains a concrete application
// position and deciding facet only on consumption of a negative proof.
fn mismatch(db: &Db<'_>) -> Stop {
    db.fail(FaultKind::Constraint, q::Site(0), Dep::default())
}

// Even an open target may promise a particular resource shape. Leave other
// dependent constraints to normal substitution in the defining frame.
fn keyless_target(db: &Db<'_>, actual: TermId) -> Option<bool> {
    match db.node(actual) {
        Term::Nominal { symbol, .. } | Term::Bound { symbol, .. }
            if db.symbol(symbol).kind() == Kind::Target =>
        {
            Some(db.symbol(symbol).is_keyless_resource())
        }
        Term::Variable { symbol, .. } => {
            let Entity::Formal(formal) = &db.symbol(symbol).entity else { return None };
            let mut at = formal.constraint?;
            while matches!(db.g().rule(at), "boolean_sequence" | "grouped" | "type_expr") {
                at = crate::scalar::singleton(at)?;
            }
            if db.g().is(at, "keyless_resource_type") {
                return Some(true);
            }
            let path = garns_decl::declarations::references::spine(db.g(), at).ok()??;
            (path.steps.is_empty()
                && db.core.lookup(path.name?, formal.constraint_scope)? == db.core.intrinsic("resource")?)
                .then_some(false)
        }
        _ => None,
    }
}

type Owner = (SymbolId, EnvironmentId);

async fn owner(cx: &Cx<'_, '_>, term: TermId) -> Eval<Owner> {
    let db = cx.db();
    match db.node(term) {
        Term::Nominal { symbol, .. } => Ok((symbol, db.empty())),
        Term::Component { instance, .. } => Ok(crate::creation::owner(db, instance)),
        Term::Bound { symbol, environment, .. } | Term::Family { symbol, environment, .. } => {
            Ok((symbol, environment))
        }
        Term::Application { family, .. } => {
            let Term::Family { symbol, .. } = db.node(family) else {
                return Err(mismatch(db));
            };
            let decl = db.symbol(symbol);
            let Some(node) = decl.origin.node() else {
                return Err(mismatch(db));
            };
            let site = db.site(node, decl.scope);
            let query = q::Selection { application: db.term(term) };
            let answer = cx.get(query, cx.label(site, q::Phase::Source)).await;
            match &answer.choice {
                q::Outcome::Known { value: (selected, frame), .. } => {
                    Ok((db.sid(*selected), db.eid(frame.environment)))
                }
                q::Outcome::Pending(id) => Err(Stop::Pending(*id)),
                q::Outcome::Failed(report) => Err(Stop::Failed(report.clone())),
            }
        }
        _ => Err(mismatch(db)),
    }
}

async fn member(cx: &Cx<'_, '_>, (symbol, environment): Owner) -> Eval<TermId> {
    let db = cx.db();
    let decl = db.symbol(symbol);
    if decl.kind() == Kind::Field {
        let ty = decl.declaration().and_then(|d| d.declared_type).ok_or_else(|| mismatch(db))?;
        let site = db.site(ty, decl.members().unwrap_or(decl.scope));
        return Ok(cx.expr(site, environment).await?.term);
    }
    let node = decl.origin.node().ok_or_else(|| mismatch(db))?;
    let site = db.site(node, decl.scope);
    let request = q::Reference {
        site,
        environment: db.env(environment),
        mode: q::ReferenceMode::Symbol(db.sym(symbol)),
        effects: false,
    };
    Ok(cx.read(request, site).await?.term)
}

enum Obligation {
    Pair(TermId, TermId, bool),
    MemberComplete(SymbolId),
    Members { actual: EnvironmentId, required: EnvironmentId, pairs: Vec<(Option<SymbolId>, SymbolId)> },
}

/// Public parameters constitute an ordered structural interface. A dependent
/// constraint can use an earlier required parameter. An applied contract also
/// fixes the selected value at each such position.
async fn bind_member(cx: &Cx<'_, '_>, supplied: Owner, required: Owner) -> Eval<EnvironmentId> {
    let db = cx.db();
    let (id, env) = required;
    let decl = db.symbol(id);
    let at = db.site(decl.origin.node().ok_or_else(|| mismatch(db))?, decl.scope);
    let actual = member(cx, supplied).await?;
    let (slot, _) = binding::slot_for(cx, id, env, at).await?;
    if let Err(error) = binding::admit(cx, &slot, Fact::closed(actual), env, at).await {
        if let Stop::Failed(report) = &error {
            let (kind, source) = db.issue(&report.reported);
            if source == at && kind.family_signature_non_match() {
                return Err(db.fail(kind, q::Site(0), Dep::default()));
            }
            if source == at && kind.structural_constraint_non_match() {
                return Err(mismatch(db));
            }
        }
        return Err(error);
    }
    let selected = db.store().binding(env, id);
    if let Some(value) = selected
        && !db.store().equivalent(actual, value)
    {
        return Err(mismatch(db));
    }
    let local = db.store().extend_environment(env, vec![(id, actual)]);
    Ok(local)
}

/// Discharge structural obligations in declaration order. A coinductive
/// assumption is local to this root pair and cannot complete a child query.
pub(crate) async fn compatible(cx: &Cx<'_, '_>, key: q::Compatible) -> Eval<()> {
    let db = cx.db();
    let (actual, expected) = key.terms();
    let mut pending = vec![Obligation::Pair(db.tid(actual), db.tid(expected), false)];
    let mut seen = HashSet::new();
    while let Some(next) = pending.pop() {
        let (actual, expected, structural) = match next {
            Obligation::Pair(actual, expected, structural) => {
                (db.unalias(actual), db.unalias(expected), structural)
            }
            Obligation::MemberComplete(id) => {
                // DR-10 preserves the token check after matching a required
                // member. Admission never evaluates the member condition.
                if let Some(node) = db.symbol(id).origin.node()
                    && descendant_tokens(node).any(|token| token.text == "requires")
                {
                    return Err(db.fail(FaultKind::ConstantUnsupported, q::Site(0), Dep::default()));
                }
                continue;
            }
            Obligation::Members { actual, mut required, mut pairs } => {
                let Some((a, e)) = pairs.pop() else { continue };
                let a = a.ok_or_else(|| mismatch(db))?;
                if matches!(db.symbol(e).entity, Entity::Formal(_)) {
                    required = bind_member(cx, (a, actual), (e, required)).await?;
                    pending.push(Obligation::Members { actual, required, pairs });
                    continue;
                }
                let kind = db.symbol(e).kind();
                if db.symbol(a).kind() != kind && kind != Kind::Type {
                    return Err(mismatch(db));
                }
                let left = member(cx, (a, actual)).await?;
                let right = member(cx, (e, required)).await?;
                let nested = matches!(
                    kind,
                    Kind::Module | Kind::Record | Kind::Signature | Kind::ValueType | Kind::Context
                );
                pending.push(Obligation::Members { actual, required, pairs });
                pending.push(Obligation::MemberComplete(e));
                pending.push(Obligation::Pair(left, right, nested));
                continue;
            }
        };
        if !seen.insert((actual, expected, structural)) {
            continue;
        }
        // Use ordinary mismatch evidence. Only candidate admission may
        // discard a captured argument that fails its resource constraint.
        if let Term::Nominal { symbol, .. } = db.node(expected)
            && db.symbol(symbol).kind() == Kind::ResourceKind
            && let Some(keyless) = keyless_target(db, actual)
        {
            if keyless == (Some(symbol) == db.core.intrinsic("keyless resource")) {
                continue;
            }
            return Err(mismatch(db));
        }
        {
            let store = db.store();
            if store.equivalent(actual, expected)
                || store.contains_dependent(actual)
                || store.contains_dependent(expected)
            {
                continue;
            }
        }
        if let Term::Nominal { symbol, .. } = db.node(expected)
            && Some(symbol) == db.core.intrinsic("external resource")
        {
            if let Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } = db.node(actual)
                && db.symbol(symbol).kind() == Kind::Target
                && db.symbol(symbol).declaration().is_some_and(|d| d.modifiers.contains(Modifier::Extern))
            {
                continue;
            }
            return Err(mismatch(db));
        }
        let category = db.store().category(actual);
        let expected = match db.node(expected) {
            Term::Surface(inner) if matches!(category, Some(Category::Module | Category::Component)) => {
                db.unalias(inner)
            }
            Term::Family { symbol, .. }
                if matches!(db.node(actual), Term::Application{family,..}
                if matches!(db.node(family),Term::Family{symbol:other,..} if other==symbol)) =>
            {
                continue;
            }
            _ if structural || kind(db, expected) == Some(Kind::Signature) => expected,
            _ if matches!(kind(db, expected), Some(Kind::Record | Kind::ValueType | Kind::Context))
                && kind(db, expected) == kind(db, actual) =>
            {
                expected
            }
            _ => return Err(mismatch(db)),
        };
        let (a, left) = owner(cx, actual).await?;
        let (e, right) = owner(cx, expected).await?;
        let provided = db.symbol(a).members().ok_or_else(|| mismatch(db))?;
        let required = db.symbol(e).members().ok_or_else(|| mismatch(db))?;
        let mut pairs = Vec::new();
        for (name, requirement) in db.core.names(required).iter() {
            if db.symbol(requirement).visibility != Visibility::Public {
                continue;
            }
            let supplied = db
                .core
                .names(provided)
                .get(name)
                .filter(|&id| db.symbol(id).visibility == Visibility::Public);
            pairs.push((supplied, requirement));
        }
        pairs.reverse();
        pending.push(Obligation::Members { actual: left, required: right, pairs });
    }
    Ok(())
}
