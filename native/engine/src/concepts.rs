//! Concept selection, Boolean truth and application validity (R13–R18).
//! Selection failures remain open until a caller consumes the answer.
//! The selected declaration's own entry and body close failures here.
use crate::{
    catalogue as q,
    db::{Cx, Db, Detail, Eval, Fact, Scalar, Stop, Uses},
    projection::Children,
    requirements, selection,
};
use garns_decl::{
    cst::after_token,
    declarations::{kinds::Kind, model::SymbolId},
};
use garns_kernel::{Facet, FaultKind, SignatureId, Term, TermId, dependence::Dep};

const CALLER: q::Site = q::Site(0);

fn declaration(db: &Db<'_>, mut term: TermId) -> Option<(SymbolId, SignatureId)> {
    let store = db.store();
    loop {
        match store.term(store.unalias(term)) {
            Term::Family { symbol, signature, .. } if db.symbol(*symbol).kind() == Kind::Concept => {
                return Some((*symbol, *signature));
            }
            Term::FamilyView { family, .. } => term = *family,
            _ => return None,
        }
    }
}

pub(crate) fn consume(
    db: &Db<'_>,
    receiver: TermId,
    mode: q::ReferenceMode,
    answer: Eval<Fact>,
) -> Eval<Fact> {
    if matches!(&answer, Ok(f) if f.children == 0) {
        return answer;
    }
    let Some((_, signature)) = declaration(db, receiver) else { return answer };
    let mut value = match answer {
        Err(error) if mode == q::ReferenceMode::Probe => return Err(error),
        Err(error) => return Err(db.close(error)),
        Ok(fact) => fact,
    };
    // R3b. Successful admission contributes to a direct supports probe only.
    // A later user of this Boolean has no access to the call's arguments.
    if mode == q::ReferenceMode::Probe
        && let Some(Children::Bindings(bindings)) = db.children(value.children).as_deref()
    {
        let formation = requirements::formation(db, signature, bindings);
        value.deps[Facet::Validity] = db.union(value.deps[Facet::Validity], formation);
    }
    value.children = 0;
    Ok(value)
}

/// A bare concept in a Boolean expression can use its default arguments.
/// Use the ordinary application query so admission and defaults run once.
pub(crate) async fn implicit(cx: &Cx<'_, '_>, key: q::Reference, result: Eval<Fact>) -> Eval<Fact> {
    let db = cx.db();
    let receiver = result?;
    if !matches!(key.environment, q::Environment::Linked(_))
        || !matches!(
            key.mode,
            q::ReferenceMode::Ordinary | q::ReferenceMode::Probe | q::ReferenceMode::Form(_)
        )
    {
        return Ok(receiver);
    }
    let Some((symbol, _)) = declaration(db, receiver.term) else { return Ok(receiver) };
    // A bare generic probe asks whether the family is a valid reference.
    // Only explicit brackets or value consumption request its defaults.
    if key.mode == q::ReferenceMode::Probe && !db.symbol(symbol).formals.is_empty() {
        return Ok(receiver);
    }
    let request = q::Apply {
        receiver: db.term(db.unalias(receiver.term)),
        site: key.site,
        environment: key.environment,
        formed: None,
        effects: key.effects,
    };
    let answer = cx.read(request, key.site).await;
    db.through(receiver, consume(db, receiver.term, key.mode, answer))
}

/// Substitute once at the use site. Canonical answers refer only to the
/// primary's inputs and inherited bindings, never to this call's arguments.
pub(crate) async fn complete(
    cx: &Cx<'_, '_>,
    app: TermId,
    uses: &[(SymbolId, Fact)],
    site: q::Site,
) -> Eval<Fact> {
    let db = cx.db();
    let application = db.term(app);
    let answer = cx.get(q::Concept { application }, cx.label(site, q::Phase::Concept)).await;
    if matches!(&*answer, q::Outcome::Pending(_)) {
        // An undecided selection cannot expose even a possible body's frame.
        // A selected, open body keeps that frame and the caller's syntax.
        let record = cx.get(q::Selection { application }, cx.label(site, q::Phase::ConceptEntry)).await;
        let term = match &record.choice {
            q::Outcome::Known { value: (_, frame), .. } => {
                Term::PendingValue { syntax: site.0, environment: db.eid(frame.environment) }
            }
            q::Outcome::Pending(_) => {
                let Term::Application { family, arguments, .. } = db.node(app) else {
                    return Err(db.fail(FaultKind::Internal, site, Dep::default()));
                };
                return Ok(Fact::closed(db.pending_application(family, arguments)));
            }
            q::Outcome::Failed(_) => return Err(db.fail(FaultKind::Internal, site, Dep::default())),
        };
        return Ok(Fact::closed(db.intern(term)));
    }
    let mut value = db.anchor(db.substitute(db.decode_value(&answer), uses), site)?;
    if uses.iter().any(|(_, input)| input.deps != Uses::default()) {
        value.children = db.children_id(Children::Bindings(uses.to_vec()));
    }
    Ok(value)
}

pub(crate) async fn concept(cx: &Cx<'_, '_>, key: q::Concept) -> q::Outcome<q::ValueId> {
    cx.db().encode_value(evaluate(cx, key.application).await)
}

async fn evaluate(cx: &Cx<'_, '_>, application: q::Term) -> Eval<Fact> {
    let db = cx.db();
    let invalid = || db.fail(FaultKind::Internal, CALLER, Dep::default());
    let Term::Application { family, .. } = db.node(db.tid(application)) else {
        return Err(invalid());
    };
    let (primary, _) = declaration(db, family).ok_or_else(invalid)?;
    let symbol = db.symbol(primary);
    let syntax = symbol.origin.node().ok_or_else(invalid)?;
    let label = cx.label(db.site(syntax, symbol.scope), q::Phase::ConceptEntry);
    let selection = cx.get(q::Selection { application }, label).await;
    let (selected, frame, deps) = match &selection.choice {
        q::Outcome::Known { value: (id, frame), deps } => (db.sid(*id), frame, *deps),
        q::Outcome::Pending(id) => return Err(Stop::Pending(*id)),
        q::Outcome::Failed(report) => return Err(Stop::Failed(report.clone())),
    };
    let mut answer =
        selected_body(cx, frame, selected, selected != primary).await.map_err(|e| db.close(e))?;
    answer.deps[Facet::Validity] = db.union(answer.deps[Facet::Validity], deps[Facet::Member]);
    answer.deps[Facet::Value] = db.union(answer.deps[Facet::Value], deps[Facet::Value]);
    Ok(answer)
}

async fn selected_body(
    cx: &Cx<'_, '_>,
    frame: &q::BoundFrame,
    selected: SymbolId,
    specialized: bool,
) -> Eval<Fact> {
    let db = cx.db();
    let symbol = db.symbol(selected);
    let syntax = symbol.origin.node().ok_or_else(|| db.fail(FaultKind::Internal, CALLER, Dep::default()))?;
    let scope = symbol.members().unwrap_or(symbol.scope);
    let body = after_token(syntax, "=")
        .ok_or_else(|| db.fail(FaultKind::ConstantInvalidValue, db.site(syntax, scope), Dep::default()))?;

    let mut deps = Uses::default();
    // Selection already checked the primary entry. A specialization's own
    // requires-all is checked just before entering this one selected body.
    if specialized && let Some(clause) = db.g().first(syntax, "template_requires_all_clause") {
        let check = requirements::call(
            cx,
            db.site(clause, scope),
            frame.environment,
            q::ValueMode::ConceptCall,
            q::Phase::ConceptEntry,
        )
        .await;
        let entry = selection::project(db, frame, check)?;
        if db.scalar(entry.term) != Some(Scalar::Bool(true)) {
            let detail = Detail::Requirement { symbol: selected, entry: true };
            return Err(db.fail_with(FaultKind::TemplateRequirement, CALLER, Dep::default(), detail));
        }
        deps[Facet::Validity] = entry.deps[Facet::Value];
    }
    let checked = requirements::call(
        cx,
        db.site(body, scope),
        frame.environment,
        q::ValueMode::ConceptCall,
        q::Phase::Concept,
    )
    .await;
    let truth = selection::project(db, frame, checked)?;
    // The result has fixed Boolean kind, type and shape. A false result is
    // still valid, and never reopens specialization or fallback selection.
    deps[Facet::Value] = truth.deps[Facet::Value];
    deps[Facet::Validity] = db.union(deps[Facet::Validity], truth.deps[Facet::Validity]);
    Ok(Fact::new(db.unalias(truth.term), deps))
}
