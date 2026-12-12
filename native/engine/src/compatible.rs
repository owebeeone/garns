//! Compatibility is keyed by the underlying pair. Evidence from the caller
//! belongs to this admission, never to a shared proof about two terms.
use crate::{
    catalogue as q,
    db::{Cx, Db, Eval, Fact, Scalar, Stop},
    reference,
};
use garns_kernel::{
    Category, Domain, EnvironmentId, FaultKind, Term, TermId,
    declarations::{
        kinds::{Kind, Visibility},
        model::SymbolId,
    },
    dependence::Dep,
    faults::AdmissionContext,
};
use std::collections::HashSet;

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
        term = constant_type(db, term, ty)?;
    }
    let context = if value {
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
    };
    let request =
        q::Compatible::new(db.term(term), db.term(constraint), |item| db.term(db.unalias(db.tid(item))));
    let answer = cx.get(request, cx.label(site, q::Phase::Source)).await;
    match answer.as_ref() {
        q::Outcome::Known { .. } => Ok(()),
        q::Outcome::Pending(id) => Err(Stop::Pending(*id)),
        q::Outcome::Failed(report) => {
            let mut fault = db.fault(&report.reported);
            if db.issue(&report.reported).1 != q::Site(0) || !fault.structural_constraint_non_match() {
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

// Values has already checked homogeneity. Rebuild the applied list type
// from the element, so two distinct lists of the same type share the proof.
fn constant_type(db: &Db<'_>, term: TermId, ty: TermId) -> Eval<TermId> {
    let Term::Nominal { symbol, .. } = db.node(ty) else {
        return Ok(ty);
    };
    if db.core.intrinsic("list") != Some(symbol) {
        return Ok(ty);
    }
    let Some(Scalar::List(items)) = db.scalar(term) else {
        return Ok(ty);
    };
    let Some(first) = items.first() else { return Ok(ty) };
    let Term::Constant { ty: element, .. } = db.node(db.unalias(*first)) else {
        return Ok(ty);
    };
    let environment = db.empty();
    let signature = reference::signature(db, symbol, environment)?;
    let family = db.intern(Term::Family { symbol, environment, signature });
    let arguments = db.store().pack([element]);
    Ok(db.intern(Term::Application { family, arguments, category: Category::Type }))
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

type Owner = (SymbolId, EnvironmentId);

async fn owner(cx: &Cx<'_, '_>, term: TermId) -> Eval<Owner> {
    let db = cx.db();
    match db.node(term) {
        Term::Nominal { symbol, .. } => Ok((symbol, db.empty())),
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
    Member(Owner, Owner),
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
            Obligation::Member(supplied, required) => {
                let kind = db.symbol(required.0).kind();
                if db.symbol(supplied.0).kind() != kind && kind != Kind::Type {
                    return Err(mismatch(db));
                }
                let left = member(cx, supplied).await?;
                let right = member(cx, required).await?;
                let nested = matches!(
                    kind,
                    Kind::Module | Kind::Record | Kind::Signature | Kind::ValueType | Kind::Context
                );
                pending.push(Obligation::Pair(left, right, nested));
                continue;
            }
        };
        if !seen.insert((actual, expected, structural)) {
            continue;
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
        let start = pending.len();
        for (name, requirement) in db.core.names(required).iter() {
            if db.symbol(requirement).visibility != Visibility::Public {
                continue;
            }
            let supplied = db
                .core
                .names(provided)
                .get(name)
                .filter(|&id| db.symbol(id).visibility == Visibility::Public)
                .ok_or_else(|| mismatch(db))?;
            pending.push(Obligation::Member((supplied, left), (requirement, right)));
        }
        pending[start..].reverse();
    }
    Ok(())
}
