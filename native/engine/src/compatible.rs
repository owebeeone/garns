//! Compatibility is keyed by the underlying pair. Evidence from the caller
//! belongs to this admission, never to a shared proof about two terms.
use crate::{
    binding, catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop},
};
use garns_decl::cst::descendant_tokens;
use crate::db::Detail;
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
        if matches!(db.node(constraint), Term::Surface(_)) && db.store().equivalent(definition, required) {
            return Ok(());
        }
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
            let detail = match db.diagnostic(&report.reported).2 {
                d @ (Detail::RequiredMember(_) | Detail::FamilyMember(_)) => d,
                _ => Detail::Plain,
            };
            Err(db.fail_with(fault, site, db.union(actual.deps[facet], expected.deps[facet]), detail))
        }
    }
}

// Name aliases and transparent type declarations do not introduce
// fields. Value declarations and intents still have their own domains.
pub(crate) fn record_target(db: &Db<'_>, mut term: TermId) -> TermId {
    loop {
        term = db.unalias(term);
        match db.node(term) {
            Term::Declared { reference, target, transparent: true }
                if kind(db, reference) == Some(Kind::Type) => term = target,
            _ => return term,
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
    if matches!(decl.kind(), Kind::Field | Kind::Source | Kind::View) {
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

// Compare the field's outer constructor, including the declaration
// modifier on use fields. Only transparent type declarations unwrap.
fn field_contract(db: &Db<'_>, field: SymbolId, ty: TermId) -> (bool, TermId) {
    let g = db.g();
    let optional = db.symbol(field).origin.node().is_some_and(|at| {
        g.token_named(g.first(at, "field_block").unwrap_or(at), "KW_OPTIONAL").is_some()
    });
    let mut root = db.unalias(ty);
    while let Term::Declared { target, transparent: true, .. } = db.node(root) {
        root = db.unalias(target);
    }
    if let Term::Application { family, arguments, .. } = db.node(root)
        && let Term::Family { symbol, .. } = db.node(family)
        && Some(symbol) == db.core.intrinsic("optional")
        && let Some(inner) = db.store().element(arguments, 0)
    {
        return (true, inner);
    }
    (optional, ty)
}

// Ownership belongs to the resource through which the field was
// selected. Its identity carrier may reference a different resource.
async fn identity_role(cx: &Cx<'_, '_>, actual: TermId, required: TermId) -> Eval<()> {
    let db = cx.db();
    if db.store().contains_dependent(actual) || db.store().contains_dependent(required) {
        return Ok(());
    }
    let Term::Bound { symbol, environment, category: Category::Role } = db.node(actual) else {
        return Err(mismatch(db));
    };
    let owner = db.store().environment_owner(environment).ok_or_else(|| mismatch(db))?;
    if db.symbol(owner).kind() != Kind::Target {
        return Err(mismatch(db));
    }
    let resource = db.store().binding(environment, owner).ok_or_else(|| mismatch(db))?;
    if kind(db, required) != Some(Kind::ResourceKind) && !db.store().equivalent(resource, required) {
        return Err(mismatch(db));
    }
    let mut ty = member(cx, (symbol, environment)).await?;
    loop {
        // For carrier inspection even a nominal value wrapper exposes
        // its payload. It does not become structurally assignable to it.
        ty = db.unalias(ty);
        if let Term::Declared { target, .. } = db.node(ty) {
            ty = target;
            continue;
        }
        let Term::Application { family, arguments, .. } = db.node(ty) else {
            return if db.store().contains_dependent(ty) { Ok(()) } else { Err(mismatch(db)) };
        };
        let Term::Family { symbol, .. } = db.node(family) else { return Err(mismatch(db)) };
        if Some(symbol) == db.core.intrinsic("identity") {
            return Ok(());
        }
        if Some(symbol) != db.core.intrinsic("optional") {
            return Err(mismatch(db));
        }
        ty = db.store().element(arguments, 0).ok_or_else(|| mismatch(db))?;
    }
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
                if matches!(&decl.entity, Entity::Formal(f) if matches!(f.role, garns_kernel::declarations::model::FormalRole::Family { .. }))
                    && matches!(db.node(db.unalias(actual)), Term::Component { .. }) {
                    return Err(db.fail_with(FaultKind::Constraint, q::Site(0), Dep::default(), Detail::FamilyMember(id)));
                }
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
                let a = a.ok_or_else(|| db.fail_with(FaultKind::Constraint, q::Site(0), Dep::default(), Detail::RequiredMember(e)))?;
                if matches!(db.symbol(e).entity, Entity::Formal(_)) {
                    required = bind_member(cx, (a, actual), (e, required)).await?;
                    pending.push(Obligation::Members { actual, required, pairs });
                    continue;
                }
                let kind = db.symbol(e).kind();
                if db.symbol(a).kind() != kind && kind != Kind::Type {
                    return Err(mismatch(db));
                }
                if matches!(kind, Kind::Source | Kind::View) {
                    let left = db.symbol(a).origin.node().ok_or_else(|| mismatch(db))?;
                    let right = db.symbol(e).origin.node().ok_or_else(|| mismatch(db))?;
                    let marks = |node| garns_decl::cst::has_token(node, "contextual");
                    let keys = |node| db.g().first(node, "collection_key").map(|key|
                        descendant_tokens(key).map(|t| t.text.as_str()).collect::<Vec<_>>());
                    if (marks(left) && !marks(right)) || keys(left) != keys(right) {
                        return Err(mismatch(db));
                    }
                }
                let mut left = member(cx, (a, actual)).await?;
                let mut right = member(cx, (e, required)).await?;
                if kind == Kind::Field {
                    let (actual_optional, actual_type) = field_contract(db, a, left);
                    let (expected_optional, expected_type) = field_contract(db, e, right);
                    if actual_optional != expected_optional {
                        return Err(mismatch(db));
                    }
                    left = actual_type;
                    right = expected_type;
                }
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
        if let Term::Member { receiver, name } = db.node(expected)
            && db.store().name_text(name) == "IdentityRole"
            && db.store().category(receiver) == Some(Category::Target)
        {
            identity_role(cx, actual, receiver).await?;
            continue;
        }
        if let Term::Nominal { symbol, category: Category::Record } = db.node(record_target(db, expected))
            && db.core.intrinsic("{}") == Some(symbol)
        {
            let record = record_target(db, actual);
            // A pending payload does not change the outer constructor.
            // Only unresolved aliases, members and record-capable variables
            // can still become records on substitution.
            let admits = match db.node(record) {
                Term::PendingApplication { family, .. } => {
                    matches!(kind(db, family), Some(Kind::Type | Kind::NameAlias | Kind::Record))
                }
                Term::Variable { domain, .. } => domain.accepts(Category::Record),
                Term::Member { .. } | Term::PendingReference { .. } => true,
                _ => db.store().category(record) == Some(Category::Record),
            };
            if admits {
                continue;
            }
            return Err(mismatch(db));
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
        // Intent ancestry is nominal. Check it on its own path so a
        // repeated parent in a sibling obligation does not look cyclic.
        if kind(db, actual) == Some(Kind::Intent)
            && (kind(db, expected) == Some(Kind::Intent)
                || matches!(db.node(expected), Term::Family { .. })
                    && kind(db, expected) == Some(Kind::ValueType))
        {
            let mut term = actual;
            let mut path = HashSet::new();
            while kind(db, term) == Some(Kind::Intent) && !db.store().equivalent(term, expected) {
                let (id, env) = owner(cx, term).await?;
                if !path.insert(id) {
                    return Err(mismatch(db));
                }
                let decl = db.symbol(id);
                let ty = decl.declaration().and_then(|d| d.declared_type).ok_or_else(|| mismatch(db))?;
                let parent = cx.expr(db.site(ty, decl.members().unwrap_or(decl.scope)), env).await?;
                term = db.unalias(parent.term);
            }
            pending.push(Obligation::Pair(term, expected, structural));
            continue;
        }
        let category = db.store().category(actual);
        let expected = match db.node(expected) {
            Term::Surface(inner) if matches!(category, Some(Category::Module | Category::Component)) => {
                let required = db.unalias(inner);
                let (symbol, env) = owner(cx, actual).await?;
                let decl = db.symbol(symbol);
                let mut inherited = false;
                if let Some(at) = decl.origin.node() {
                    for spec in db.g().named(at, "base_spec") {
                        let Some(base) = db.g().first(spec, "type_ref") else { continue };
                        let site = db.site(base, decl.members().unwrap_or(decl.scope));
                        let provided = cx.expr(site, env).await?;
                        if db.store().equivalent(provided.term, required) {
                            inherited = true;
                            break;
                        }
                    }
                }
                if inherited {
                    continue;
                }
                required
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
        let required = db.symbol(e).members().ok_or_else(|| mismatch(db))?;
        // An external resource exposes a synthetic key field from its
        // identity clause, in the resource owner's environment.
        if db.symbol(a).kind() == Kind::Target && db.symbol(e).kind() == Kind::Signature
            && db.symbol(a).declaration().is_some_and(|d| d.modifiers.contains(Modifier::Extern))
        {
            let g = db.g();
            let resource = db.symbol(a);
            let extent = resource.origin.node().and_then(|n| g.first(n,"resource_extent"))
                .ok_or_else(|| mismatch(db))?;
            let body = g.first(extent,"conformed_resource_extent").unwrap_or(extent);
            let ty = g.first(body,"resource_body").and_then(|n| g.first(n,"identity_clause"))
                .and_then(|n| g.first(n,"type_ref")).ok_or_else(|| mismatch(db))?;
            for (name, field) in db.core.names(required).iter() {
                if name != "key" || db.symbol(field).kind() != Kind::Field {
                    return Err(mismatch(db));
                }
                let key_type = cx.expr(db.site(ty, resource.scope), left).await?.term;
                let field_type = member(cx, (field, right)).await?;
                let (optional, field_type) = field_contract(db, field, field_type);
                if optional {
                    return Err(mismatch(db));
                }
                pending.push(Obligation::Pair(key_type, field_type, false));
            }
            continue;
        }
        let provided = db.symbol(a).members().ok_or_else(|| mismatch(db))?;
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
