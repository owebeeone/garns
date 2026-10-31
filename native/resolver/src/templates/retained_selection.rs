//! Bounded retained selection: scalar capture/default/admission/replay, evaluated
//! candidate guards, and primary entry/fallback requirements. Positive module
//! support guards await other eligible selections on this same driver.
//! Arithmetic, matching and scalar admission remain synchronous leaves; compound
//! support guards and general references stay outside.
use super::capture_uses::{CandidateDecision, CandidateState, SelectionDecision, SelectionOutcome};
use super::execution::{LocalFuture, Runtime, StallCause, TaskContext};
use super::resolve::Answer;
use super::retained_candidate::{
    CandidateFrame, RetainedCandidate, RetainedOutcome, RetainedStage,
};
use super::retained_eligibility::SupportGuard;
use super::retained_requirements::{RequirementOutcome, RequirementPhase, RetainedRequirement};
use super::*;
use crate::declarations::kinds::Visibility;
use crate::declarations::model::{Diagnostic, Id, ScopeId, SymbolId};
use garns_syntax::Value;
use std::cell::RefCell;
use std::rc::Rc;

pub(super) struct RetainedSelection {
    /// False for an early producer/framework failure: placeholder requirement
    /// metadata is not an assertion that no work was reached before the failure.
    pub execution_complete: bool,
    /// Contextual work-depth failures remain audit records, never reusable answers.
    pub reusable: bool,
    pub candidates: Vec<Rc<RetainedCandidate>>,
    pub entry: Rc<RetainedRequirement>,
    pub fallback: Rc<RetainedRequirement>,
    pub failure_cause: SelectionFailureCause,
    failure: Option<RetainedFailure>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SelectionFailureCause {
    Closed,
    EntryRequirement,
    Candidate(SymbolId),
    PrimaryRequirement,
    Exhaustion,
    ExhaustionPlusPrimary,
}

struct RetainedFailure {
    diagnostic: Diagnostic,
    caller_origin: bool,
}

impl RetainedSelection {
    pub(super) fn failure_snapshot(&self) -> Option<(&Diagnostic, bool)> {
        self.failure
            .as_ref()
            .map(|failure| (&failure.diagnostic, failure.caller_origin))
    }
}

struct CandidatePlan<'a> {
    candidate: Candidate,
    symbol: SymbolId,
    formals: Vec<SymbolId>,
    guard: Option<&'a Value>,
    support: Option<SupportGuard<'a>>,
    scope: ScopeId,
}
struct Plan<'a> {
    depth: usize,
    primary: SymbolId,
    requirement_scope: ScopeId,
    entry: Option<&'a Value>,
    fallback: Option<&'a Value>,
    declaration_only: bool,
    environment: EnvironmentId,
    at: &'a Value,
    scope: ScopeId,
    roots: Vec<SymbolId>,
    actual: TermId,
    candidates: Vec<CandidatePlan<'a>>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Operation {
    Selection,
    EntryRequirement,
    FallbackRequirement,
    Candidate(usize),
    Formal(usize, usize),
    Replay(usize, usize),
    Guard(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Key {
    application: TermId,
    environment: EnvironmentId,
    operation: Operation,
}
enum Output {
    Stage(Answer<()>),
    Check(Answer<RetainedStage>),
    Candidate(Answer<Rc<RetainedCandidate>>),
    Requirement(Answer<Rc<RetainedRequirement>>),
    Selection(Answer<SelectionWork>),
}

fn failed_output(operation: Operation, error: Diagnostic) -> Output {
    match operation {
        Operation::Selection => Output::Selection(Err(error)),
        Operation::Candidate(_) => Output::Candidate(Err(error)),
        Operation::Formal(_, _) => Output::Stage(Err(error)),
        Operation::EntryRequirement | Operation::FallbackRequirement => {
            Output::Requirement(Err(error))
        }
        Operation::Replay(_, _) | Operation::Guard(_) => Output::Check(Err(error)),
    }
}

#[derive(Clone)]
struct SelectionWork {
    candidates: Vec<Rc<RetainedCandidate>>,
    entry: Rc<RetainedRequirement>,
    fallback: Rc<RetainedRequirement>,
    ranking: Option<Rc<Selection>>,
}
type Frames = Rc<Vec<RefCell<Option<CandidateFrame>>>>;
struct Job<'a> {
    plan: Rc<Plan<'a>>,
    frames: Frames,
}
type Jobs<'a> = Rc<RefCell<crate::intern::Map<TermId, Rc<Job<'a>>>>>;

mod completion;
mod support_task;
mod tasks;
use tasks::task;

fn save_stage_failure(session: &mut Session<'_>, frames: &Frames, index: usize, result: &Output) {
    let Output::Stage(Err(error)) = result else {
        return;
    };
    let mut frame = frames[index].borrow_mut();
    let frame = frame.as_mut().unwrap();
    if frame.outcome != Some(RetainedOutcome::Hard) {
        frame.outcome = Some(RetainedOutcome::Hard);
        frame.failure = Some(error.clone());
        frame.contextual_failure = false;
        frame.evidence = session.uses.closed();
        frame.canonical_cause = None;
    }
}

impl<'a> Session<'a> {
    pub(super) fn retained_selection_reusable(&self, term: TermId) -> bool {
        self.retained_selections
            .get(&term)
            .is_some_and(|record| record.reusable)
    }
    pub(super) fn retained_failure(
        &self,
        term: TermId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Option<Diagnostic> {
        let record = self.retained_selections.get(&term)?;
        if !record.reusable {
            return None;
        }
        let failure = record.failure.as_ref()?;
        if failure.caller_origin {
            let mut diagnostic = self.diagnostic(
                Failure::new(failure.diagnostic.code, failure.diagnostic.message.clone()),
                at,
                scope,
            );
            diagnostic.related = failure.diagnostic.related.clone();
            Some(diagnostic)
        } else {
            Some(failure.diagnostic.clone())
        }
    }

    pub(super) fn retain_selection_failure(
        &mut self,
        term: TermId,
        diagnostic: &Diagnostic,
        at: &'a Value,
    ) {
        let Some(record) = self.retained_selections.get_mut(&term) else {
            return;
        };
        // The record is completed before selection returns it to any consumer.
        let record = Rc::get_mut(record).expect("unfinished selection has one owner");
        let caller_origin = diagnostic.source_node == Some(at as *const Value as usize);
        let mut diagnostic = diagnostic.clone();
        if caller_origin {
            diagnostic.file.clear();
            diagnostic.line = 0;
            diagnostic.column = 0;
            diagnostic.source_node = None;
        }
        record.failure = Some(RetainedFailure {
            diagnostic,
            caller_origin,
        });
    }

    fn start_retained_candidate(
        &mut self,
        plan: &Plan<'a>,
        index: usize,
    ) -> Answer<CandidateFrame> {
        let candidate = &plan.candidates[index];
        let paths_before = self.guard_proofs.paths.len();
        let attempt = self.store.deduce_recorded(
            candidate.candidate.pattern,
            plan.actual,
            &plan.roots,
            &mut self.guard_proofs.paths,
        );
        let (deduction, matching, failure) = match attempt {
            Ok((deduction, matching)) => (deduction, matching, None),
            Err((failure, matching)) => (None, matching, Some(failure)),
        };
        self.store.counters.selection_candidates += 1;
        self.store.counters.selection_causes += matching.causes.len() as u64;
        self.store.counters.selection_paths +=
            (self.guard_proofs.paths.len() - paths_before) as u64;
        let mut frame = self.retained_candidate_start(
            candidate.symbol,
            plan.environment,
            plan.environment,
            deduction,
            matching,
            plan.at,
            plan.scope,
        )?;
        if let Some(failure) = failure {
            frame.outcome = Some(RetainedOutcome::Hard);
            frame.failure = Some(self.diagnostic(failure, plan.at, plan.scope));
        }
        Ok(frame)
    }

    fn retained_job(
        &mut self,
        term: TermId,
        primary: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<Rc<Job<'a>>> {
        if self
            .retained_selections
            .get(&term)
            .is_some_and(|record| !record.reusable)
        {
            // A contextual abort is an audit record, not a semantic cache entry.
            // Replace only this application's records; independent completed work
            // and other applications' aggregate proofs remain available.
            self.retained_selections.remove(&term);
            self.retained_failure_proofs.remove(&term);
            self.retained_interface_proofs.remove(&term);
            self.selection_decisions.remove(&term);
            self.selected.remove(&term);
        }
        let candidates = self
            .registries
            .get(&primary)
            .map(|registry| registry.candidates().to_vec())
            .unwrap_or_default();
        let mut plans = Vec::with_capacity(candidates.len());
        for &candidate in &candidates {
            let symbol = SymbolId::from_index(candidate.id as usize);
            let guard = self.guard_expression(symbol, false)?;
            let view = self.core.symbol(symbol);
            let local = view.members().unwrap_or(view.scope);
            plans.push(CandidatePlan {
                candidate,
                symbol,
                guard,
                support: guard.and_then(|guard| self.retained_support_guard(guard, local)),
                scope: local,
                formals: view.formals.clone(),
            });
        }
        let Term::Application { arguments, .. } = *self.store.term(term) else {
            unreachable!()
        };
        let actual = self.store.intern(Term::Pack(arguments));
        let entry = self.guard_expression(primary, true)?;
        let fallback = self.guard_expression(primary, false)?;
        let primary_view = self.core.symbol(primary);
        let plan = Rc::new(Plan {
            depth,
            primary,
            requirement_scope: primary_view.members().unwrap_or(primary_view.scope),
            entry,
            fallback,
            declaration_only: primary_view
                .declaration()
                .is_some_and(|d| d.declaration_only),
            environment,
            at,
            scope,
            roots: self.core.symbol(primary).formals.clone(),
            actual,
            candidates: plans,
        });
        let frames = Rc::new(
            (0..candidates.len())
                .map(|_| RefCell::new(None))
                .collect::<Vec<_>>(),
        );
        self.store.counters.retained_plan_entries += 1;
        Ok(Rc::new(Job { plan, frames }))
    }

    pub(super) fn select_body_retained(
        &mut self,
        term: TermId,
        primary: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
        decision: &mut SelectionDecision,
    ) -> Answer<(SymbolId, EnvironmentId)> {
        let job = self.retained_job(
            term,
            primary,
            environment,
            at,
            scope,
            self.retained_depth().saturating_sub(1),
        )?;
        let plan = job.plan.clone();
        let jobs = Rc::new(RefCell::new(crate::intern::map()));
        jobs.borrow_mut().insert(term, job);
        self.store.counters.retained_runs += 1;
        let (results, metrics) = {
            let host = Rc::new(RefCell::new(&mut *self));
            let factory_host = host.clone();
            let factory_jobs = jobs.clone();
            let mut runtime = Runtime::new(move |context, key| {
                task(context, key, factory_host.clone(), factory_jobs.clone())
            });
            let root = runtime.demand(Key {
                application: term,
                environment,
                operation: Operation::Selection,
            });
            let retirement = runtime.run_closed_selective(|key, cause| {
                let failed_job = jobs.borrow()[&key.application].clone();
                let (failure, origin, scope) = match cause {
                    StallCause::Cycle(_) => {
                        let Operation::Guard(index) = key.operation else {
                            return None;
                        };
                        let candidate = &failed_job.plan.candidates[index];
                        let support = candidate.support.as_ref()?;
                        failed_job.frames[index]
                            .borrow_mut()
                            .as_mut()
                            .unwrap()
                            .execution_complete = false;
                        (
                            Failure::new("E_ALIAS_CYCLE", "cyclic retained selection dependency"),
                            support.source,
                            candidate.scope,
                        )
                    }
                    StallCause::SchedulerInvariant => (
                        Failure::new(
                            "E_INTERNAL",
                            "retained selection dependency has no producer",
                        ),
                        failed_job.plan.at,
                        failed_job.plan.scope,
                    ),
                };
                let error = host.borrow().diagnostic(failure, origin, scope);
                Some(failed_output(key.operation, error))
            });
            if retirement.is_err() {
                // Every admitted semantic cycle crosses a support guard. Failure
                // to cut one is a runtime/adapter invariant fault, not a reason
                // to retry legacy evaluation or leave a live closed-run stall.
                runtime.run_closed(|key, _| {
                    let failed_job = jobs.borrow()[&key.application].clone();
                    let error = host.borrow().diagnostic(
                        Failure::new(
                            "E_INTERNAL",
                            "retained selection cycle has no retiring guard",
                        ),
                        failed_job.plan.at,
                        failed_job.plan.scope,
                    );
                    failed_output(key.operation, error)
                });
            }
            debug_assert_eq!(runtime.lifecycle(), Default::default());
            let result = runtime
                .result(root)
                .expect("closed selection has an outcome");
            let Output::Selection(results) = &*result else {
                unreachable!()
            };
            (results.clone(), runtime.metrics())
        };
        self.store.counters.retained_tasks += metrics.unique_tasks;
        self.store.counters.retained_polls += metrics.polls;
        self.store.counters.retained_requests += metrics.requests;
        self.store.counters.retained_join_slots += metrics.join_slot_updates;
        self.store.counters.retained_notifications += metrics.notifications;
        self.store.counters.retained_stall_passes += metrics.stall_passes;
        self.store.counters.retained_stall_graph_visits += metrics.stall_graph_visits;
        self.store.counters.retained_peak_live_tasks = self
            .store
            .counters
            .retained_peak_live_tasks
            .max(metrics.peak_live_tasks as u64);
        let result = match results {
            Ok(work) => self.complete_retained_work(term, &plan, work, decision),
            Err(error) => {
                self.retain_aborted_selection(term, &plan, &error);
                Err(error)
            }
        };
        self.sync_retained_set_metrics();
        result
    }

    fn complete_retained_work(
        &mut self,
        term: TermId,
        plan: &Plan<'a>,
        work: SelectionWork,
        decision: &mut SelectionDecision,
    ) -> Answer<(SymbolId, EnvironmentId)> {
        let results = &work.candidates;
        for candidate in results {
            decision.candidates.push(CandidateDecision {
                candidate: candidate.candidate,
                matching: candidate.matching.clone(),
                state: candidate.state,
                needed_for_choice: true,
                failure: (candidate.outcome == RetainedOutcome::Hard)
                    .then(|| candidate.failure.as_ref().unwrap().code),
            });
            self.candidate_environments.insert(
                (term, candidate.candidate),
                (candidate.outcome != RetainedOutcome::Rejected).then_some(candidate.environment),
            );
        }
        let mut record = RetainedSelection {
            execution_complete: work
                .candidates
                .iter()
                .all(|candidate| candidate.execution_complete),
            reusable: true,
            candidates: work.candidates.clone(),
            entry: work.entry.clone(),
            fallback: work.fallback.clone(),
            failure_cause: SelectionFailureCause::Closed,
            failure: None,
        };
        let result = self.finish_retained_selection(plan, &work, &mut record, decision);
        self.retained_failure_proofs.remove(&term);
        self.retained_interface_proofs.remove(&term);
        self.retained_selections.insert(term, Rc::new(record));
        self.sync_retained_set_metrics();
        result
    }

    fn publish_retained_child(
        &mut self,
        term: TermId,
        plan: &Plan<'a>,
        result: &Answer<SelectionWork>,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<(SymbolId, EnvironmentId)> {
        if let Some(failure) = self.retained_failure(term, at, scope) {
            return Err(failure);
        }
        if self.retained_selection_reusable(term) {
            return Ok(self.selected[&term]);
        }
        // Copy the shared producer payload only for the first publication. Later
        // waiters project the cached record without traversing its candidates.
        if let Ok(work) = result {
            self.store.counters.retained_publication_rows += work.candidates.len() as u64;
        }
        let result = result.clone();
        let mut decision = SelectionDecision {
            primary: plan.primary,
            outcome: SelectionOutcome::Pending,
            candidates: Vec::new(),
        };
        let result =
            result.and_then(|work| self.complete_retained_work(term, plan, work, &mut decision));
        if let Err(error) = &result {
            self.retain_aborted_selection(term, plan, error);
            if !matches!(
                decision.outcome,
                SelectionOutcome::Ambiguous(_) | SelectionOutcome::NoImplementation
            ) {
                decision.outcome = SelectionOutcome::HardFailure(error.code);
            }
        }
        self.store.counters.selection_records += 1;
        self.selection_decisions.insert(term, Rc::new(decision));
        if let Ok(selected) = result {
            self.selected.insert(term, selected);
            return Ok(selected);
        }
        // Producer diagnostics may have been anchored at another support demand.
        self.retained_failure(term, at, scope).map_or(result, Err)
    }

    fn retain_aborted_selection(&mut self, term: TermId, plan: &Plan<'a>, error: &Diagnostic) {
        if !self.retained_selections.contains_key(&term) {
            let entry = self.retained_requirement_unreached(
                plan.primary,
                plan.environment,
                RequirementPhase::Entry,
                plan.entry,
            );
            let fallback = self.retained_requirement_unreached(
                plan.primary,
                plan.environment,
                RequirementPhase::Fallback,
                plan.fallback,
            );
            self.retained_selections.insert(
                term,
                Rc::new(RetainedSelection {
                    execution_complete: false,
                    reusable: true,
                    candidates: Vec::new(),
                    entry,
                    fallback,
                    failure_cause: SelectionFailureCause::Closed,
                    failure: None,
                }),
            );
        }
        self.retain_selection_failure(term, error, plan.at);
    }
}
