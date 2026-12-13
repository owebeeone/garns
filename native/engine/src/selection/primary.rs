//! R18 and D-19. An unknown entry postpones publication. Independent
//! candidate and fallback failures still precede that deferral.
use super::{CALLER, Progress, Winner, clause, guard};
use crate::{
    catalogue::{self as q, CandidateOutcome as Verdict, CheckStage as Stage},
    db::{Cx, Detail, Eval, Stop},
};
use garns_kernel::{Facet, FaultKind, declarations::model::SymbolId, dependence::Dep};
use std::rc::Rc;

async fn requirement(
    cx: &Cx<'_, '_>,
    frame: &q::BoundFrame,
    id: SymbolId,
    entry: bool,
    progress: &mut Progress,
) -> Eval<Dep> {
    let db = cx.db();
    let Some(at) = clause(db, id, entry)? else {
        return Ok(Dep::default());
    };
    let phase = if entry { q::Phase::Entry } else { q::Phase::Fallback };
    let stage = match guard(cx, frame, at, q::ValueMode::SupportCall, phase).await {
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
            let detail = Detail::Requirement { symbol: id, entry };
            Err(db.fail_with(FaultKind::TemplateRequirement, CALLER, cause, detail))
        }
    };
    if entry {
        progress.entry = Some(stage);
    } else {
        progress.fallback = Some(stage);
    }
    result
}

pub(super) async fn entry(
    cx: &Cx<'_, '_>,
    frame: &q::BoundFrame,
    primary: SymbolId,
    progress: &mut Progress,
) -> Eval<Dep> {
    match requirement(cx, frame, primary, true, progress).await {
        Err(Stop::Pending(_)) => Ok(Dep::default()),
        result => result,
    }
}

pub(super) async fn fallback(
    cx: &Cx<'_, '_>,
    frame: &q::BoundFrame,
    primary: SymbolId,
    entry: Dep,
    progress: &mut Progress,
) -> Eval<(Winner, Dep, Dep)> {
    let db = cx.db();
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
                let mut cause = Dep::default();
                for reasons in &rejected {
                    let dep = db.store().db.causes(reasons);
                    cause = db.union(cause, dep);
                }
                let interface = db.union(db.union(entry, fallback), cause);
                return Ok(((db.sym(primary), Rc::new(frame.clone())), interface, cause));
            }
            Err(error) => match &progress.fallback {
                Some(Stage::Rejected(f)) if !rejected.is_empty() => rejected.push(f.clone()),
                _ => return Err(error),
            },
        }
    }
    let diagnostic = (FaultKind::NoSpecialization, CALLER, Detail::NoMatch(primary));
    let mut report = db.failure(diagnostic, Dep::default());
    report.reasons = db.store().db.any(report.reported.clone(), &rejected);
    Err(Stop::Failed(report))
}
