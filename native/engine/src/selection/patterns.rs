//! A pattern is a fixed list of primary slots. Each variadic slot is a
//! sequence with a concrete prefix and, optionally, a symbolic final tail.
use crate::{
    binding, catalogue as q,
    db::{Cx, Db, Eval, Fact, Stop},
    expansion,
};
use garns_decl::cst::{after_token, nodes};
use garns_kernel::{
    self as k, EnvironmentId, FaultKind, PackId, Slot, Term, TermId, declarations::kinds::Kind,
    dependence::Dep,
};

pub(super) async fn request(
    cx: &Cx<'_, '_>,
    signature: k::SignatureId,
    site: q::Site,
    environment: q::Environment,
    defaults: bool,
) -> Eval<PackId> {
    let db = cx.db();
    let key = q::Patterns { signature: db.signature_id(signature), site, environment, defaults };
    let answer = cx.get(key, cx.label(site, q::Phase::Source)).await;
    match &*answer {
        q::Outcome::Known { value, .. } => Ok(db.pid(*value)),
        q::Outcome::Pending(p) => Err(Stop::Pending(*p)),
        q::Outcome::Failed(report) => Err(Stop::Failed(report.clone())),
    }
}

pub(crate) async fn patterns(cx: &Cx<'_, '_>, key: q::Patterns) -> q::Outcome<q::Pack> {
    let db = cx.db();
    let loc = db.loc(key.site);
    let Some(bracket) = expansion::operands(db, loc.at) else {
        return super::stop(db.fail(FaultKind::SpecializationPattern, key.site, Dep::default()));
    };
    let args = nodes(bracket).map(|a| db.site(a, loc.scope)).collect();
    match complete(cx, key, Items::Written(args)).await {
        Ok(pack) => q::Outcome::Known { value: db.pack_id(pack), deps: Default::default() },
        Err(err) => super::stop(err),
    }
}

enum Items {
    Written(Vec<q::Site>),
    Forwarded(Vec<TermId>, Option<TermId>),
}

fn variable(db: &Db<'_>, term: TermId) -> TermId {
    let term = db.unalias(term);
    if let Term::FamilyView { family, formal, .. } = db.node(term)
        && matches!(db.node(family),Term::FamilyVariable{symbol,..} if symbol==formal)
    {
        return family;
    }
    term
}

async fn element(cx: &Cx<'_, '_>, site: q::Site, env: EnvironmentId, slot: Option<&Slot>) -> Eval<TermId> {
    let db = cx.db();
    let environment = db.env(env);
    let query = q::Reference { site, environment, mode: q::ReferenceMode::Pattern, effects: false };
    // A list can require the element type supplied by earlier patterns.
    // Dependent element types produce an obligation for concrete replay.
    let formed = if crate::scalar::list_length(db, site).is_some()
        || crate::reference::recursive::empty_literal(db, db.loc(site).at)
    {
        binding::form(cx, site, env, slot, env).await
    } else {
        cx.read(query, site).await
    };
    let value = match formed {
        Ok(fact) => variable(db, fact.term),
        Err(Stop::Pending(_)) => db.intern(Term::PendingValue { syntax: site.0, environment: env }),
        Err(error) => return Err(error),
    };
    Ok(value)
}

async fn sequence(cx: &Cx<'_, '_>, rest: &[q::Site], env: EnvironmentId) -> Eval<TermId> {
    let db = cx.db();
    let mut fixed = Vec::new();
    let mut tail = None;
    for (i, &site) in rest.iter().enumerate() {
        let loc = db.loc(site);
        if db.g().is(loc.at, "pack_expansion") {
            let bad = || db.fail(FaultKind::PackPattern, site, Dep::default());
            if i + 1 != rest.len() {
                return Err(bad());
            }
            let node = nodes(loc.at).next().ok_or_else(bad)?;
            let term = element(cx, db.site(node, loc.scope), env, None).await?;
            if !matches!(db.node(term), Term::DependentPack(_)) {
                return Err(bad());
            }
            tail = Some(term);
        } else {
            fixed.push(element(cx, site, env, None).await?);
        }
    }
    let fixed = db.pattern_pack(&fixed);
    Ok(db.intern(Term::Sequence { fixed, tail }))
}

async fn complete(cx: &Cx<'_, '_>, key: q::Patterns, items: Items) -> Eval<PackId> {
    let db = cx.db();
    let signature = db.store().signature_of(db.signature(key.signature)).clone();
    let arity = || db.fail(FaultKind::SpecializationArity, key.site, Dep::default());
    let fixed = signature.fixed_len();
    let length = match &items {
        Items::Written(args) => args.len(),
        Items::Forwarded(args, tail) => {
            if !signature.has_pack() && tail.is_some() {
                return Err(arity());
            }
            args.len()
        }
    };
    if (!signature.has_pack() && length > fixed)
        || (length < fixed
            && (!key.defaults
                || signature.formals[length..fixed]
                    .iter()
                    .any(|f| !matches!(f.slot, Slot::Fixed { default: Some(_), .. }))))
    {
        return Err(arity());
    }
    let mut values = Vec::with_capacity(signature.formals.len());
    let env = db.eid(key.environment);
    let mut local = env;
    for (index, formal) in signature.formals.iter().enumerate() {
        if formal.slot == Slot::Pack {
            values.push(match &items {
                Items::Written(args) => sequence(cx, args.get(index..).unwrap_or_default(), env).await?,
                Items::Forwarded(terms, tail) => {
                    let fixed = db.pattern_pack(terms.get(index..).unwrap_or_default());
                    db.intern(Term::Sequence { fixed, tail: *tail })
                }
            });
            continue;
        }
        let (value, at) = match &items {
            Items::Written(args) if index < length => {
                (element(cx, args[index], local, Some(&formal.slot)).await?, args[index])
            }
            Items::Forwarded(args, _) if index < length => (args[index], key.site),
            _ => (binding::form_default(cx, formal, local).await?.term, key.site),
        };
        let value = variable(db, value);
        let mut slot = formal.slot.clone();
        if let Slot::Fixed { constraint, .. } = &mut slot {
            *constraint = None;
        }
        if !db.store().requires_replay(value) {
            let admission = db.store().admit(&slot, value);
            admission
                .map_err(|error| db.fail(error.specialization_pattern_failure().kind, at, Dep::default()))?;
        }
        // Kind admission alone cannot distinguish Text from Integer. A closed
        // value must also fit the primary slot after earlier patterns have
        // supplied their bindings. Symbolic values are checked by replay.
        if matches!(formal.slot, Slot::Fixed { domain, constraint: Some(_), .. }
            if domain == k::Domain::only(k::Category::Value))
            && !db.store().contains_dependent(value)
        {
            let (bound, _) = binding::slot_for(cx, formal.symbol, local, at).await?;
            if matches!(bound, Slot::Fixed { constraint: Some(t), .. }
                if !db.store().contains_dependent(t))
            {
                binding::admit(cx, &bound, Fact::closed(value), local, at).await?;
            }
        }
        local = db.store().extend_environment(local, vec![(formal.symbol, value)]);
        values.push(value);
    }
    Ok(db.pattern_pack(&values))
}

fn forward(db: &Db<'_>, signature: k::SignatureId, arguments: PackId) -> Items {
    let store = db.store();
    let mut args: Vec<_> = store.elements(arguments).collect();
    let mut tail = None;
    if store.signature_of(signature).has_pack()
        && let Some(last) = args.pop()
    {
        match *store.term(last) {
            Term::Sequence { fixed, tail: remaining } => {
                args.extend(store.elements(fixed));
                tail = remaining;
            }
            Term::Pack(pack) => args.extend(store.elements(pack)),
            _ => args.push(last),
        }
    }
    Items::Forwarded(args, tail)
}

pub(crate) fn pattern_member(db: &Db<'_>, key: q::Reference, receiver: TermId, name: &str) -> Eval<Fact> {
    let name = db.store().name(name);
    let template = db.intern(Term::Member { receiver, name });
    let term = db.intern(Term::PendingReference { syntax: key.site.0, steps: 1, template });
    Ok(Fact::closed(term))
}

pub(crate) async fn pattern_application(
    cx: &Cx<'_, '_>,
    key: q::Reference,
    receiver: TermId,
    site: q::Site,
) -> Eval<Fact> {
    let db = cx.db();
    let mut family = variable(db, receiver);
    let mut supplied = None;
    let (symbol, outer, arguments) = loop {
        let (id, signature, outer, next) = match db.node(family) {
            Term::FamilyVariable { symbol, signature } => (symbol, signature, db.eid(key.environment), None),
            Term::Family { symbol, environment, signature } => (symbol, signature, environment, None),
            Term::FamilyView { formal, signature, environment, family } => {
                (formal, signature, environment, Some(family))
            }
            _ => return Err(db.fail(FaultKind::SpecializationPattern, site, Dep::default())),
        };
        let arguments = if let Some(items) = supplied {
            complete(
                cx,
                q::Patterns {
                    signature: db.signature_id(signature),
                    site,
                    environment: db.env(outer),
                    defaults: true,
                },
                items,
            )
            .await?
        } else {
            request(cx, signature, site, key.environment, true).await?
        };
        if let Some(next) = next {
            supplied = Some(forward(db, signature, arguments));
            family = variable(db, next);
        } else {
            break (id, outer, arguments);
        }
    };
    let decl = db.symbol(symbol);
    let kind = decl.kind();
    let category = match kind {
        Kind::Type | Kind::ValueType | Kind::BuiltinType => k::Category::Type,
        Kind::Intent => k::Category::Intent,
        Kind::Concept => k::Category::Concept,
        _ => k::Category::Module,
    };
    let template = db.intern(Term::Application { family, arguments, category });
    if !matches!(kind, Kind::Type | Kind::NameAlias) {
        return Ok(Fact::closed(template));
    }
    let Some(body) = decl.origin.node().and_then(|n| after_token(n, "=")) else {
        return Ok(Fact::closed(template));
    };
    let pairs = decl.formals.iter().copied().zip(db.store().elements(arguments)).collect();
    let local = db.store().owned_environment(outer, symbol, pairs);
    let rhs = db.site(body, decl.members().unwrap_or(decl.scope));
    let target = element(cx, rhs, local, None).await?;
    let result = if kind == Kind::Type {
        db.intern(Term::Declared { reference: template, target, transparent: true })
    } else if db.store().requires_replay(target) {
        db.intern(Term::PendingReference { syntax: key.site.0, steps: 1, template })
    } else {
        target
    };
    Ok(Fact::closed(result))
}

// A projected member of an explicit, known constructor can carry its
// owner's arguments. A bare X.Item remains a non-deduced lookup.
pub(super) fn projected_owner(store: &k::Store, term: TermId) -> Option<TermId> {
    let Term::PendingReference { template, .. } = *store.term(term) else { return None };
    let Term::Member { receiver, .. } = *store.term(template) else { return None };
    let Term::Application { family, .. } = *store.term(receiver) else { return None };
    matches!(store.term(family), Term::Family { .. }).then_some(receiver)
}
