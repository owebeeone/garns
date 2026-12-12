//! Application selection. Each producer describes failures in its own frame.
//! Candidate checks cross the capture boundary before classification (DR-12).
use crate::{
    catalogue::{self as q, CandidateOutcome as Verdict, CheckStage as Stage, Outcome},
    db::{Cx, Db, Eval, Fact, Scalar, Stop, Uses},
    scalar,
};
use garns_decl::{
    cst::{first_text, nodes},
    declarations::model::SymbolId,
};
use garns_kernel::{self as k, Facet, FaultKind, Term, dependence::Dep};
use std::rc::Rc;

mod deduction;

/// Immutable payload behind a frame's obligations handle. Paths are primary
/// input paths, including occurrences under applications and pack slices.
#[derive(Clone, Default, Eq, PartialEq, Hash)]
pub(crate) struct Data {
    pattern: Option<k::TermId>,
    uses: Vec<(SymbolId, Uses)>,
    rejected: Option<q::Failure>,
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

fn clause(db: &Db<'_>, id: SymbolId, entry: bool) -> Option<q::Site> {
    let role = if entry { "template_requires_all_clause" } else { "template_requires_clause" };
    let symbol = db.symbol(id);
    let guard = db.g().first(symbol.origin.node()?, role)?;
    Some(db.site(nodes(guard).next()?, symbol.members()?))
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

fn roots(db: &Db<'_>, symbol: SymbolId) -> Vec<u32> {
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

async fn guard(cx: &Cx<'_, '_>, frame: &q::BoundFrame, at: q::Site, owned: &[u32]) -> Eval<Stage> {
    let db = cx.db();
    let checked = scalar::requirement(cx, at, db.eid(frame.environment), owned).await;
    let result = project(db, frame, checked)?;
    match db.scalar(result.term) {
        Some(Scalar::Bool(true)) => Ok(Stage::Passed(result.deps)),
        Some(Scalar::Bool(false)) => {
            Ok(Stage::Rejected(failure(db, FaultKind::TemplateRequirement, result.deps[Facet::Value])))
        }
        _ => Err(db.fail(FaultKind::ConstantOperandType, at, result.deps[Facet::Type])),
    }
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
        let value = project(db, frame, cx.expr(syntax, db.eid(frame.environment)).await)?;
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
    match clause(db, id, false) {
        Some(guard_at) => guard(cx, frame, guard_at, &roots(db, id)).await,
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
    if store.db.causes(&report.reasons) != Dep::default() {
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
            Err(error) => return classify(db, call, error),
        }
    }
    if let Some(at) = clause(db, id, false) {
        let index = if first_text(db.loc(at).at) == Some("supports") {
            q::CheckIndex::SupportGuard
        } else {
            q::CheckIndex::Guard
        };
        let result = cx.get(stage(index), cx.label(at, q::Phase::Source)).await;
        match inspect(db, &[result], &mut cause) {
            Ok(Some(f)) => return Verdict::Rejected(f),
            Ok(None) => {}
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

fn rank(db: &Db<'_>, candidates: &[Verdict]) -> Eval<k::Selection> {
    let mut matched = Vec::new();
    for (index, verdict) in candidates.iter().enumerate() {
        match verdict {
            Verdict::Selected { frame, .. } => {
                let pattern = db
                    .data(frame.obligations)
                    .pattern
                    .ok_or_else(|| db.fail(FaultKind::SpecializationPattern, CALLER, Dep::default()))?;
                matched.push((k::Candidate { id: index as u32, pattern }, k::intern::map()));
            }
            Verdict::Hard(report) => return Err(Stop::Failed(report.clone())),
            Verdict::Pending(_) | Verdict::Rejected(_) => {}
        }
    }
    if let Some(Verdict::Pending(p)) = candidates.iter().find(|v| matches!(v, Verdict::Pending(_))) {
        return Err(Stop::Pending(*p));
    }
    let ranked = db.store().rank(matched);
    ranked.map_err(|error| db.fail(error.kind, CALLER, Dep::default()))
}

async fn requirement(
    cx: &Cx<'_, '_>,
    frame: &q::BoundFrame,
    id: SymbolId,
    entry: bool,
    progress: &mut Progress,
) -> Eval<Dep> {
    let db = cx.db();
    let Some(at) = clause(db, id, entry) else {
        return Ok(Dep::default());
    };
    let owned = db.owner(db.eid(frame.environment));
    let stage = match guard(cx, frame, at, &owned).await {
        Ok(stage) => stage,
        Err(Stop::Failed(report)) => Stage::Failed(report),
        Err(Stop::Pending(p)) => Stage::Pending(p),
    };
    let result = match &stage {
        Stage::Passed(uses) => Ok(uses[Facet::Value]),
        Stage::Skipped => Ok(Dep::default()),
        Stage::Pending(p) => Err(Stop::Pending(*p)),
        Stage::Failed(report) => Err(Stop::Failed(report.clone())),
        Stage::Rejected(reasons) => {
            let cause = db.store().db.causes(reasons);
            Err(db.fail(FaultKind::TemplateRequirement, CALLER, cause))
        }
    };
    if entry {
        progress.entry = Some(stage);
    } else {
        progress.fallback = Some(stage);
    }
    result
}

async fn choose(cx: &Cx<'_, '_>, app: q::Term, progress: &mut Progress) -> Eval<(Winner, Dep)> {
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
    let entry = requirement(cx, frame, primary, true, progress).await?;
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
        match rank(db, &progress.candidates)? {
            k::Selection::None => {}
            k::Selection::Ambiguous(_) => {
                return Err(db.fail(FaultKind::SpecializationAmbiguous, CALLER, Dep::default()));
            }
            k::Selection::Unique { candidate, .. } => {
                let i = candidate as usize;
                if let Verdict::Selected { frame, cause } = &progress.candidates[i] {
                    return Ok(((db.sym(ids[i]), frame.clone()), db.union(entry, *cause)));
                }
                return Err(db.fail(FaultKind::Internal, CALLER, Dep::default()));
            }
        }
    }
    // An exhausted declaration-only family has no fallback. With a body,
    // D-19 combines rejection evidence only for a false fallback requirement.
    let mut rejected = Vec::new();
    for verdict in &progress.candidates {
        if let Verdict::Rejected(reasons) = verdict {
            rejected.push(reasons.clone());
        }
    }
    if !db.symbol(primary).declaration().is_some_and(|d| d.declaration_only) {
        match requirement(cx, frame, primary, false, progress).await {
            Ok(fallback) => {
                let mut cause = db.union(entry, fallback);
                for reasons in &rejected {
                    let dep = db.store().db.causes(reasons);
                    cause = db.union(cause, dep);
                }
                return Ok(((db.sym(primary), Rc::new(frame.clone())), cause));
            }
            Err(error) => match &progress.fallback {
                Some(Stage::Rejected(f)) if !rejected.is_empty() => rejected.push(f.clone()),
                _ => return Err(error),
            },
        }
    }
    let Stop::Failed(mut report) = db.fail(FaultKind::NoSpecialization, CALLER, Dep::default()) else {
        return Err(db.pending());
    };
    report.reasons = db.store().db.any(report.reported.clone(), &rejected);
    Err(Stop::Failed(report))
}

pub(crate) async fn selection(cx: &Cx<'_, '_>, key: q::Selection) -> q::SelectionRecord {
    let mut progress = Progress::default();
    let choice = match choose(cx, key.application, &mut progress).await {
        Ok((value, cause)) => Outcome::Known { value, deps: choice(cause) },
        Err(error) => stop(error),
    };
    q::SelectionRecord {
        entry: progress.entry,
        candidates: progress.candidates.into(),
        fallback: progress.fallback,
        choice,
    }
}
