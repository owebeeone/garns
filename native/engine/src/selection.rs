//! Application selection. Each producer describes failures in its own frame.
//! Candidate checks cross the capture boundary before classification (DR-12).
use crate::{
    catalogue::{self as q, CandidateOutcome as Verdict, CheckStage as Stage, Outcome},
    db::{Cx, Db, Eval, Fact, Scalar, Stop, Uses},
    requirements,
};
use garns_decl::{
    cst::{first_text, nodes},
    declarations::model::SymbolId,
};
use garns_kernel::{self as k, Facet, FaultKind, Term, dependence::Dep};
use std::rc::Rc;

mod deduction;
mod ordering;
mod patterns;
mod primary;
mod registration;
pub(crate) use patterns::{pattern_application, pattern_member, patterns};
pub(crate) use registration::{register, registration};

/// Immutable payload behind a frame's obligations handle. Paths are primary
/// input paths, including occurrences under applications and pack slices.
#[derive(Clone, Default, Eq, PartialEq, Hash)]
pub(crate) struct Data {
    pattern: Option<k::TermId>,
    uses: Vec<(SymbolId, Uses)>,
    rejected: Option<q::Failure>,
    mismatch: bool,
    replay: Vec<(q::Site, k::TermId, k::Path)>,
}

pub(crate) fn project(db: &Db<'_>, frame: &q::BoundFrame, result: Eval<Fact>) -> Eval<Fact> {
    let data = db.data(frame.obligations);
    if data.uses.is_empty() {
        return result;
    }
    db.project(result, &data.uses)
}

#[derive(Clone, Copy)]
struct Call {
    primary: SymbolId,
    outer: k::EnvironmentId,
    args: k::PackId,
}

const CALLER: q::Site = q::Site(0);

fn application(db: &Db<'_>, key: q::Term) -> Eval<Call> {
    let Term::Application { mut family, arguments, .. } = db.node(db.tid(key)) else {
        return Err(db.fail(FaultKind::SchedulerUnsupported, CALLER, Dep::default()));
    };
    loop {
        match db.node(db.unalias(family)) {
            Term::Family { symbol, environment, .. } => {
                return Ok(Call { primary: symbol, outer: environment, args: arguments });
            }
            Term::FamilyView { family: inner, .. } => family = inner,
            _ => return Err(db.fail(FaultKind::FamilyArgumentKind, CALLER, Dep::default())),
        }
    }
}

fn site(db: &Db<'_>, id: SymbolId) -> q::Site {
    let symbol = db.symbol(id);
    symbol.origin.node().map_or(CALLER, |at| db.site(at, symbol.scope))
}

fn clause(db: &Db<'_>, id: SymbolId, entry: bool) -> Eval<Option<q::Site>> {
    let role = if entry { "template_requires_all_clause" } else { "template_requires_clause" };
    let symbol = db.symbol(id);
    let Some(node) = symbol.origin.node() else { return Ok(None) };
    let mut guards = db.g().named(node, role);
    let Some(guard) = guards.next() else { return Ok(None) };
    if let Some(extra) = guards.next() {
        return Err(db.fail(FaultKind::TemplateRequirement, db.site(extra, symbol.scope), Dep::default()));
    }
    let scope = symbol.members().unwrap_or(symbol.scope);
    Ok(nodes(guard).next().map(|expr| db.site(expr, scope)))
}

fn failure(db: &Db<'_>, kind: FaultKind, cause: Dep) -> q::Failure {
    let Stop::Failed(report) = db.fail(kind, CALLER, cause) else {
        panic!("a diagnostic must carry an issue")
    };
    report.reasons
}

fn stop<T>(error: Stop) -> Outcome<T> {
    match error {
        Stop::Pending(id) => Outcome::Pending(id),
        Stop::Failed(report) => Outcome::Failed(report),
    }
}

pub(crate) fn roots(db: &Db<'_>, symbol: SymbolId) -> Vec<u32> {
    db.symbol(symbol).formals.iter().map(|&formal| db.sym(formal).0).collect()
}

fn choice(cause: Dep) -> Uses {
    let mut uses = Uses::default();
    uses[Facet::Member] = cause;
    uses
}

pub(crate) async fn bound(cx: &Cx<'_, '_>, key: q::Bound) -> Outcome<q::BoundFrame> {
    let db = cx.db();
    let call = match application(db, key.application) {
        Err(error) => return stop(error),
        Ok(call) => call,
    };
    let symbol = db.sid(key.candidate);
    let (environment, data, cause) = if call.primary == symbol {
        let mut store = db.store();
        let pairs = db.symbol(symbol).formals.iter().copied().zip(store.elements(call.args)).collect();
        (store.owned_environment(call.outer, symbol, pairs), Data::default(), Dep::default())
    } else {
        match deduction::prepare(cx, call, symbol).await {
            Ok(built) => built,
            Err(error) => return stop(error),
        }
    };
    Outcome::Known {
        value: q::BoundFrame { environment: db.env(environment), obligations: db.obligations(data) },
        deps: choice(cause),
    }
}

async fn guard(
    cx: &Cx<'_, '_>,
    frame: &q::BoundFrame,
    at: q::Site,
    mode: q::ValueMode,
    phase: q::Phase,
) -> Eval<Stage> {
    let db = cx.db();
    let checked = requirements::call(cx, at, frame.environment, mode, phase).await;
    let result = project(db, frame, checked)?;
    match db.scalar(result.term) {
        Some(Scalar::Bool(true)) => Ok(Stage::Passed(result.deps)),
        Some(Scalar::Bool(false)) => {
            Ok(Stage::Rejected(failure(db, FaultKind::TemplateRequirement, result.deps[Facet::Value])))
        }
        _ => Err(db.fail(FaultKind::ConstantOperandType, at, result.deps[Facet::Type])),
    }
}

// References without a bracket application never pass through primary
// selection. Their entry and local conditions still apply at each use.
pub(crate) async fn require_nullary(
    cx: &Cx<'_, '_>,
    id: SymbolId,
    env: k::EnvironmentId,
    site: q::Site,
) -> Eval<()> {
    let db = cx.db();
    for entry in [true, false] {
        if let Some(at) = clause(db, id, entry)? {
            let phase = if entry { q::Phase::Entry } else { q::Phase::Fallback };
            let result = requirements::call(cx, at, db.env(env), q::ValueMode::SupportCall, phase).await?;
            match db.scalar(result.term) {
                Some(Scalar::Bool(true)) => {}
                Some(Scalar::Bool(false)) => {
                    let detail = crate::db::Detail::Requirement { symbol: id, entry };
                    return Err(db.fail_with(FaultKind::TemplateRequirement, site, result.deps[Facet::Value], detail));
                }
                _ => return Err(db.fail(FaultKind::ConstantOperandType, at, result.deps[Facet::Type])),
            }
        }
    }
    Ok(())
}

async fn perform(cx: &Cx<'_, '_>, key: q::Check) -> Eval<Stage> {
    let db = cx.db();
    let id = db.sid(key.candidate);
    let at = site(db, id);
    let bound = q::Bound { application: key.application, candidate: key.candidate };
    let response = cx.get(bound, cx.label(at, q::Phase::Source)).await;
    let frame = match &*response {
        Outcome::Known { value, .. } => value,
        Outcome::Pending(p) => return Err(Stop::Pending(*p)),
        Outcome::Failed(f) => return Err(Stop::Failed(f.clone())),
    };
    if let q::CheckIndex::Replay(index) = key.index {
        let data = db.data(frame.obligations);
        let (syntax, actual, path) = data.replay[index as usize];
        // Replay under the actual's admitted type, including a list type
        // that depended on an earlier specialization variable.
        let mode = match db.node(db.unalias(actual)) {
            Term::Constant { ty, .. } => q::ReferenceMode::Form(Some(db.type_id(ty))),
            _ => q::ReferenceMode::Ordinary,
        };
        let query =
            q::Reference { site: syntax, environment: frame.environment, mode, effects: cx.effects() };
        let value = project(db, frame, cx.read(query, syntax).await)?;
        let read = db.store().db.atom(path, Facet::Value);
        let cause = db.union(read, value.deps[Facet::Value]);
        if !db.store().equivalent(value.term, actual) {
            return Ok(Stage::Rejected(failure(db, FaultKind::NoSpecialization, cause)));
        }
        let mut deps = value.deps;
        deps[Facet::Value] = cause;
        return Ok(Stage::Passed(deps));
    }
    // A candidate's supports probe owns its own defaults. All ordinary
    // failures are instead classified after projection into the primary.
    match clause(db, id, false)? {
        Some(guard_at) => {
            guard(cx, frame, guard_at, q::ValueMode::ScalarCall(key.candidate.0), q::Phase::Candidate(0))
                .await
        }
        None => Ok(Stage::Skipped),
    }
}

pub(crate) async fn check(cx: &Cx<'_, '_>, key: q::Check) -> Stage {
    match perform(cx, key).await {
        Ok(stage) => stage,
        Err(Stop::Failed(report)) => Stage::Failed(report),
        Err(Stop::Pending(id)) => Stage::Pending(id),
    }
}

fn classify(db: &Db<'_>, call: Call, error: Stop) -> Verdict {
    let mut report = match error {
        Stop::Pending(id) => return Verdict::Pending(id),
        Stop::Failed(report) => report,
    };
    let owned = roots(db, call.primary);
    let mut store = db.store();
    // A closed inner probe already chose its first hard issue.
    if !db.is_sealed(&report.reported) {
        let result = store.db.classify(&report.reasons, &owned);
        if result.soft {
            return Verdict::Rejected(report.reasons);
        }
        report.reported = result.fault;
    }
    Verdict::Hard(report)
}

fn inspect(db: &Db<'_>, stages: &[Rc<Stage>], cause: &mut Dep) -> Eval<Option<q::Failure>> {
    let mut rejected = None;
    let mut error = None;
    for stage in stages {
        let problem = match &**stage {
            Stage::Pending(id) => Stop::Pending(*id),
            Stage::Failed(report) => Stop::Failed(report.clone()),
            Stage::Rejected(f) => {
                let reasons = match rejected {
                    None => f.clone(),
                    Some(earlier) => db.store().db.and(&earlier, f),
                };
                rejected = Some(reasons);
                continue;
            }
            Stage::Passed(uses) => {
                *cause = db.union(*cause, uses[Facet::Value]);
                continue;
            }
            Stage::Skipped => continue,
        };
        error = Some(match error {
            None => problem,
            Some(earlier) => db.merge(earlier, problem),
        });
    }
    match error {
        Some(stop) => Err(stop),
        None => Ok(rejected),
    }
}

pub(crate) async fn candidate(cx: &Cx<'_, '_>, key: q::Candidate) -> Verdict {
    let db = cx.db();
    let q::Candidate { application: app, candidate } = key;
    let call = match application(db, app) {
        Ok(call) => call,
        Err(Stop::Failed(f)) => return Verdict::Hard(f),
        Err(Stop::Pending(p)) => return Verdict::Pending(p),
    };
    let id = db.sid(candidate);
    let bound = q::Bound { application: app, candidate };
    let answer = cx.get(bound, cx.label(site(db, id), q::Phase::Source)).await;
    let (frame, mut cause) = match &*answer {
        Outcome::Known { value, deps } => (value, deps[Facet::Member]),
        Outcome::Pending(p) => return Verdict::Pending(*p),
        Outcome::Failed(f) => return classify(db, call, Stop::Failed(f.clone())),
    };
    let data = db.data(frame.obligations);
    if let Some(reasons) = &data.rejected {
        return Verdict::Rejected(reasons.clone());
    }
    let stage = |index| q::Check { application: app, candidate, index };
    if !data.replay.is_empty() {
        let checks = data
            .replay
            .iter()
            .enumerate()
            .map(|(n, &(at, ..))| (stage(q::CheckIndex::Replay(n as u32)), cx.label(at, q::Phase::Source)))
            .collect();
        let checks = cx.all(checks).await;
        match inspect(db, &checks, &mut cause) {
            Ok(Some(f)) => return Verdict::Rejected(f),
            Ok(None) => {}
            Err(Stop::Pending(_)) => return Verdict::Pending(frame.obligations),
            Err(error) => return classify(db, call, error),
        }
    }
    let guard = match clause(db, id, false) {
        Ok(site) => site,
        Err(error) => return classify(db, call, error),
    };
    if let Some(at) = guard {
        let index = if first_text(db.loc(at).at) == Some("supports") {
            q::CheckIndex::SupportGuard
        } else {
            q::CheckIndex::Guard
        };
        let result = cx.get(stage(index), cx.label(at, q::Phase::Source)).await;
        match inspect(db, &[result], &mut cause) {
            Ok(Some(f)) => return Verdict::Rejected(f),
            Ok(None) => {}
            Err(Stop::Pending(_)) => return Verdict::Pending(frame.obligations),
            Err(error) => return classify(db, call, error),
        }
    }
    // An alias substitutes its target in the immediate context. Only
    // failures that project back to this candidate can remove it.
    if db.symbol(call.primary).kind() == k::declarations::kinds::Kind::NameAlias {
        let reference = Fact::closed(db.tid(app));
        let target = crate::reference::definition(cx, id, db.eid(frame.environment), site(db, id), reference).await;
        match project(db, frame, target) {
            Ok(_) => {}
            Err(Stop::Pending(_)) => return Verdict::Pending(frame.obligations),
            Err(error) => return classify(db, call, error),
        }
    }
    Verdict::Selected { frame: Rc::new(frame.clone()), cause }
}

type Winner = (q::Symbol, Rc<q::BoundFrame>);

#[derive(Default)]
struct Progress {
    entry: Option<Stage>,
    candidates: Vec<Verdict>,
    fallback: Option<Stage>,
}

// D-20(2b). An unresolved guard participates in subsumption. A
// more specific known winner can make a pending guard irrelevant.
fn rank(db: &Db<'_>, args: k::PackId, candidates: &[Verdict]) -> Eval<k::Selection> {
    let mut matched = Vec::new();
    let mut incomplete = false;
    for (index, verdict) in candidates.iter().enumerate() {
        let id = match verdict {
            Verdict::Selected { frame, .. } => frame.obligations,
            Verdict::Hard(report) => return Err(Stop::Failed(report.clone())),
            Verdict::Pending(q::Obligations(0)) => {
                incomplete = true;
                continue;
            }
            Verdict::Pending(id) => *id,
            Verdict::Rejected(_) => continue,
        };
        let pattern = db
            .data(id)
            .pattern
            .ok_or_else(|| db.fail(FaultKind::SpecializationPattern, CALLER, Dep::default()))?;
        matched.push((k::Candidate { id: index as u32, pattern }, k::intern::map()));
    }
    if incomplete {
        return Err(db.pending());
    }
    let ranked = ordering::rank(db, args, candidates, matched);
    let ranked = ranked.map_err(|error| db.fail(error.kind, CALLER, Dep::default()))?;
    let pending = |id: u32| matches!(candidates[id as usize], Verdict::Pending(_));
    if match &ranked {
        k::Selection::Unique { candidate, .. } => pending(*candidate),
        k::Selection::Ambiguous(ids) => ids.iter().copied().any(pending),
        k::Selection::None => false,
    } {
        return Err(db.pending());
    }
    Ok(ranked)
}

// Rejected alternatives affect the choice unless they were strictly
// dominated independent of their replay, admission or guard. A structural
// mismatch itself has deciding input positions. Never rematch a candidate.
async fn winner(
    cx: &Cx<'_, '_>,
    app: q::Term,
    ids: &[SymbolId],
    votes: &[Verdict],
    index: usize,
) -> Eval<(Winner, Dep)> {
    let db = cx.db();
    let invalid = || db.fail(FaultKind::Internal, CALLER, Dep::default());
    let Verdict::Selected { frame, cause } = &votes[index] else { return Err(invalid()) };
    let pattern = db.data(frame.obligations).pattern.ok_or_else(invalid)?;
    let mut evidence = *cause;
    for (&id, verdict) in ids.iter().zip(votes) {
        let Verdict::Rejected(reasons) = verdict else { continue };
        let query = q::Bound { application: app, candidate: db.sym(id) };
        let bound = cx.get(query, cx.label(site(db, id), q::Phase::Source)).await;
        if let Outcome::Known { value, .. } = &*bound {
            let data = db.data(value.obligations);
            if !data.mismatch {
                let pair = vec![
                    (k::Candidate { id: 0, pattern }, k::intern::map()),
                    (k::Candidate { id: 1, pattern: data.pattern.ok_or_else(invalid)? }, k::intern::map()),
                ];
                let dominance = db.store().rank(pair);
                let result = dominance.map_err(|err| db.fail(err.kind, CALLER, Dep::default()))?;
                if matches!(result, k::Selection::Unique { candidate: 0, .. }) {
                    continue;
                }
            }
        }
        let rejected = db.store().db.causes(reasons);
        evidence = db.union(evidence, rejected);
    }
    let selected = db.symbol(ids[index]);
    let members = db.core.names(selected.members().ok_or_else(invalid)?);
    let primary = application(db, app)?.primary;
    let Term::Pack(pattern_args) = db.node(pattern) else {
        return Err(invalid());
    };
    for (index, &formal) in db.symbol(primary).formals.iter().enumerate() {
        let f = db.symbol(formal);
        if f.visibility == k::declarations::kinds::Visibility::Public
            && let Some(local) = members.get(&f.name)
        {
            // A direct capture of this exact primary argument is the same
            // binding. Nested patterns or equal values at other positions
            // must never authorize shadowing the public primary formal.
            let capture = { db.store().elements(pattern_args).nth(index) };
            if selected.formals.contains(&local)
                && let Some(term) = capture
                && matches!(db.node(term), Term::Variable { symbol, .. } if symbol == local)
            {
                continue;
            }
            return Err(db.fail(FaultKind::Duplicate, CALLER, Dep::default()));
        }
    }
    Ok(((db.sym(ids[index]), frame.clone()), evidence))
}

async fn choose(cx: &Cx<'_, '_>, app: q::Term, progress: &mut Progress) -> Eval<(Winner, Dep, Dep)> {
    let db = cx.db();
    let call = application(db, app)?;
    let primary = call.primary;
    let actual = db.intern(Term::Pack(call.args));
    if db.store().contains_dependent(actual) {
        return Err(db.pending());
    }
    let key = q::Bound { application: app, candidate: db.sym(primary) };
    let answer = cx.get(key, cx.label(site(db, primary), q::Phase::Entry)).await;
    let frame = match &*answer {
        Outcome::Known { value, .. } => value,
        Outcome::Pending(p) => return Err(Stop::Pending(*p)),
        Outcome::Failed(report) => return Err(Stop::Failed(report.clone())),
    };
    let entry = primary::entry(cx, frame, primary, progress).await?;
    let ids = db.candidates.get(&primary).map_or(&[][..], Vec::as_slice);
    if !ids.is_empty() {
        let queries = ids
            .iter()
            .enumerate()
            .map(|(i, &id)| {
                let query = q::Candidate { application: app, candidate: db.sym(id) };
                (query, cx.label(site(db, id), q::Phase::Candidate(i as u32)))
            })
            .collect();
        progress.candidates = cx.all(queries).await.into_iter().map(|v| (*v).clone()).collect();
        match rank(db, call.args, &progress.candidates)? {
            k::Selection::None => {}
            k::Selection::Ambiguous(_) => {
                if let Some(Stage::Pending(id)) = progress.entry {
                    return Err(Stop::Pending(id));
                }
                return Err(db.fail(FaultKind::SpecializationAmbiguous, CALLER, Dep::default()));
            }
            k::Selection::Unique { candidate, .. } => {
                let (value, cause) = winner(cx, app, ids, &progress.candidates, candidate as usize).await?;
                return Ok((value, db.union(entry, cause), cause));
            }
        }
    }
    primary::fallback(cx, frame, primary, entry, progress).await
}

pub(crate) async fn selection(cx: &Cx<'_, '_>, key: q::Selection) -> q::SelectionRecord {
    let mut progress = Progress::default();
    let choice = match choose(cx, key.application, &mut progress).await {
        Ok((value, cause, needed)) => match progress.entry {
            Some(Stage::Pending(id)) => Outcome::Pending(id),
            _ => {
                let mut deps = choice(cause);
                deps[Facet::Value] = needed;
                Outcome::Known { value, deps }
            }
        },
        Err(error) => stop(error),
    };
    q::SelectionRecord {
        entry: progress.entry,
        candidates: progress.candidates.into(),
        fallback: progress.fallback,
        choice,
    }
}
