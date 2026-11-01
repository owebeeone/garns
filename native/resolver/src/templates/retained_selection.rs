//! Retained selection and scalar concept/condition continuations share one driver.
//! Selection gates concept bodies; actual calls suspend at explicit dependencies.
//! Matching, scalar admission and bounded scalar operations are synchronous leaves.
//! General references, packs and unsupported expressions stay outside preflight.
use super::capture_uses::{CandidateDecision, CandidateState, SelectionDecision, SelectionOutcome};
use super::execution::{LocalFuture, Runtime, StallCause, TaskContext};
use super::resolve::Answer;
use super::retained_candidate::{
    CandidateFrame, RetainedCandidate, RetainedOutcome, RetainedStage,
};
use super::retained_eligibility::SupportGuard;
use super::retained_expression_plan::{ExprId, ExpressionKind};
use super::retained_requirements::{RequirementOutcome, RequirementPhase, RetainedRequirement};
use super::retained_values::{RetainedConcept, RetainedValue, ValueUse};
use super::*;
use crate::declarations::kinds::{Kind, Visibility};
use crate::declarations::model::{Diagnostic, Id, ScopeId, SymbolId};
use garns_syntax::Value;
use std::cell::{Cell, RefCell};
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
    cycle_projection: RefCell<Option<cycle_projection::Projection>>,
    selection_reusable: Cell<bool>,
    selection_complete: Cell<bool>,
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
    Source(source_task::Source),
    Selection,
    Concept,
    /// A public member alias: false requests its value, true its support result.
    /// Both use the same member producer and preserve canonical child causes.
    Member(u32, bool),
    Expression(EvaluationOwner, ExprId),
    Call(EvaluationOwner, ExprId, usize),
    EntryRequirement,
    FallbackRequirement,
    Candidate(usize),
    Formal(usize, usize),
    /// M3: a formal's admission slot in one candidate environment.
    Slot(SymbolId),
    /// M3: a callee family's signature in its declaration environment.
    Signature(SymbolId),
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
    Use(std::result::Result<uses::UseId, super::reference_uses::UseFailure>),
    Term(Answer<TermId>),
    Stage(Answer<()>),
    Check(Answer<RetainedStage>),
    Candidate(Answer<Rc<RetainedCandidate>>),
    Requirement(Answer<Rc<RetainedRequirement>>),
    Selection(Answer<SelectionWork>),
    Value(Rc<ValueUse>),
    Slot(Answer<Slot>),
    Signature(Answer<SignatureId>),
}

fn failed_output(
    operation: Operation,
    error: Diagnostic,
    closed: super::guard_proofs::RecipeId,
    closed_evidence: super::uses::EvidenceId,
) -> Output {
    match operation {
        Operation::Source(source_task::Source::Causal(_)) => {
            Output::Use(Err(super::reference_uses::UseFailure {
                diagnostic: error,
                evidence: closed_evidence,
            }))
        }
        Operation::Source(source_task::Source::Signature(_, _)) => Output::Signature(Err(error)),
        Operation::Source(_) => Output::Term(Err(error)),
        Operation::Selection => Output::Selection(Err(error)),
        Operation::Candidate(_) => Output::Candidate(Err(error)),
        Operation::Formal(_, _) => Output::Stage(Err(error)),
        Operation::Slot(_) => Output::Slot(Err(error)),
        Operation::Signature(_) => Output::Signature(Err(error)),
        Operation::EntryRequirement | Operation::FallbackRequirement => {
            Output::Requirement(Err(error))
        }
        Operation::Replay(_, _) | Operation::Guard(_) => Output::Check(Err(error)),
        Operation::Concept
        | Operation::Member(_, _)
        | Operation::Expression(_, _)
        | Operation::Call(_, _, _) => {
            let mut value = RetainedValue::failed(closed, error);
            value.execution_complete = false;
            Output::Value(Rc::new(ValueUse::closed(value)))
        }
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
    evaluations: Rc<RefCell<crate::intern::Map<EvaluationOwner, Rc<EvaluationFrame<'a>>>>>,
    /// The ordinary select_body caller publishes/counts this root selection.
    external_selection: bool,
    call_targets: RefCell<crate::intern::Map<Operation, (TermId, bool)>>,
}
type Jobs<'a> = Rc<RefCell<crate::intern::Map<TermId, Rc<Job<'a>>>>>;

mod source_contract;
mod source_patterns;
mod source_task;
mod source_uses;
pub(super) use source_task::SourceKey;
mod argument_task;
mod call_task;
mod completion;
mod cycle_projection;
mod member_task;
mod scalar_task;
mod source_binding_task;
mod source_index;
mod source_registration;
mod source_scalar;
mod source_signature;
mod support_task;
mod tasks;
mod value_task;
mod value_types;
use tasks::task;
pub(super) use value_types::*;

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
        // A cycle names its authored closing call, even when that syntax also
        // happened to be the first demand site that constructed this job.
        let caller_origin = !matches!(diagnostic.code, "E_ALIAS_CYCLE" | "E_CONCEPT_CYCLE")
            && diagnostic.source_node == Some(at as *const Value as usize);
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
            .retained_concepts
            .get(&term)
            .is_some_and(|record| !record.value.reusable)
        {
            let previous = self.retained_concepts.remove(&term).unwrap();
            let input = (previous.selected, previous.environment);
            if self.retained_concept_inputs.get(&input) == Some(&term) {
                self.retained_concept_inputs.remove(&input);
            }
        }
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
                support: guard
                    .and_then(|guard| self.retained_support_guard(guard, local))
                    .filter(|support| self.core.symbol(support.primary).kind() == Kind::Module),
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
            cycle_projection: RefCell::new(None),
            selection_reusable: Cell::new(true),
            selection_complete: Cell::new(true),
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
        Ok(Rc::new(Job {
            plan,
            frames,
            evaluations: Rc::new(RefCell::new(crate::intern::map())),
            external_selection: false,
            call_targets: RefCell::new(crate::intern::map()),
        }))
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
        let mut job = self.retained_job(
            term,
            primary,
            environment,
            at,
            scope,
            self.retained_depth().saturating_sub(1),
        )?;
        let plan = job.plan.clone();
        let operation = if self.core.symbol(primary).kind() == Kind::Concept {
            Rc::get_mut(&mut job).unwrap().external_selection = true;
            Operation::Concept
        } else {
            Operation::Selection
        };
        let output = self.run_retained_job(term, job, operation);
        match output.as_ref() {
            Output::Selection(Ok(work)) => {
                self.complete_retained_work(term, &plan, work.clone(), decision)
            }
            Output::Selection(Err(error)) => {
                let error = plan.project_cycle(error).unwrap_or_else(|| error.clone());
                self.retain_aborted_selection(term, &plan, &error);
                Err(error)
            }
            Output::Value(value) => {
                if let Some(completed) = self.selection_decisions.get(&term) {
                    *decision = completed.as_ref().clone();
                }
                if let Some(&selected) = self.selected.get(&term) {
                    // A body failure belongs to concept evaluation, not selection.
                    Ok(selected)
                } else if let Some(error) = &value.failure {
                    let caller_origin = self
                        .retained_concepts
                        .get(&term)
                        .is_some_and(|record| record.failure_at_callsite);
                    if caller_origin {
                        let mut projected = self.diagnostic(
                            Failure::new(error.code, error.message.clone()),
                            at,
                            scope,
                        );
                        projected.related = error.related.clone();
                        Err(projected)
                    } else {
                        Err(error.clone())
                    }
                } else {
                    self.fail("E_INTERNAL", "concept producer has no selection", at, scope)
                }
            }
            _ => unreachable!(),
        }
    }

    pub(super) fn ensure_retained_concept(
        &mut self,
        term: TermId,
        primary: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<Rc<RetainedConcept>> {
        if let Some(record) = self.retained_concepts.get(&term) {
            if record.value.reusable {
                return Ok(record.clone());
            }
        }
        let job = self.retained_job(
            term,
            primary,
            environment,
            at,
            scope,
            self.retained_depth().saturating_sub(1),
        )?;
        self.run_retained_job(term, job, Operation::Concept);
        self.retained_concepts.get(&term).cloned().ok_or_else(|| {
            self.diagnostic(
                Failure::new("E_INTERNAL", "concept producer did not retain its outcome"),
                at,
                scope,
            )
        })
    }

    /// M1 root entry: the value of `name` on a selected module application,
    /// evaluated as one retained job whose nested member calls join its graph.
    pub(super) fn retained_member_value(
        &mut self,
        term: TermId,
        primary: SymbolId,
        environment: EnvironmentId,
        name: &str,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<Rc<RetainedValue>> {
        let name = self.retained_member_names.intern(name.to_owned()).0;
        if let Some(value) = self.retained_members.get(&(term, name, false)) {
            return Ok(value.clone());
        }
        let job = self.retained_job(
            term,
            primary,
            environment,
            at,
            scope,
            self.retained_depth().saturating_sub(1),
        )?;
        self.store.counters.retained_member_roots += 1;
        let output = self.run_retained_job(term, job, Operation::Member(name, false));
        match output.as_ref() {
            Output::Value(value) => Ok(value.canonical.clone()),
            _ => unreachable!("a member root produces a value"),
        }
    }

    fn run_retained_job(
        &mut self,
        term: TermId,
        job: Rc<Job<'a>>,
        operation: Operation,
    ) -> Rc<Output> {
        if self.source_active {
            let error = self.diagnostic(
                Failure::new(
                    "E_SCHEDULER_UNSUPPORTED",
                    "nested scheduler driver is not migrated",
                ),
                job.plan.at,
                job.plan.scope,
            );
            return Rc::new(failed_output(
                operation,
                error,
                self.guard_proofs.closed_recipe(),
                self.uses.closed(),
            ));
        }
        let environment = job.plan.environment;
        let primary = job.plan.primary;
        let jobs = Rc::new(RefCell::new(crate::intern::map()));
        jobs.borrow_mut().insert(term, job.clone());
        self.store.counters.retained_runs += 1;
        self.route_selections.entry(primary).or_default().0 += 1;
        if self.retained_active > 0 {
            // A run started inside a running job is a nested driver: visible.
            self.legacy_route("nested-run", job.plan.at, job.plan.scope)
                .expect("source entry rejected above");
        }
        self.run_graph(
            Key {
                application: term,
                environment,
                operation,
            },
            jobs,
        )
    }

    fn run_graph(&mut self, root_key: Key, jobs: Jobs<'a>) -> Rc<Output> {
        // A run may start while legacy resolution certifies another family;
        // execution-time planning must never see that preflight's context.
        let preflight = (
            self.retained_preflight_family.replace(None),
            self.retained_member_calls.replace(false),
            self.retained_member_application.replace(false),
            self.deferred_member_bracket.take(),
            std::mem::take(&mut self.retained_formal_reads_scratch),
            std::mem::take(&mut self.retained_bound_reads_scratch),
        );
        self.retained_active += 1;
        let (results, metrics, cycle_visits) = {
            let host = Rc::new(RefCell::new(&mut *self));
            let factory_host = host.clone();
            let factory_jobs = jobs.clone();
            let mut runtime = Runtime::new(move |context, key| {
                task(context, key, factory_host.clone(), factory_jobs.clone())
            });
            let root = runtime.demand(root_key);
            let mut cycle_contexts = crate::intern::map();
            let mut cycle_visits = 0;
            let mut source_cycles = crate::intern::map();
            let retirement = runtime.run_closed_selective(|key, cause| {
                if let StallCause::Cycle(members) = &cause {
                    let identity = Rc::as_ptr(members) as *const Key as usize;
                    let (_, error) = source_cycles.entry(identity).or_insert_with(|| {
                        let error = source_task::cycle_error(
                            &host.borrow(),
                            &jobs.borrow(),
                            members,
                            &mut cycle_visits,
                        );
                        (members.clone(), error)
                    });
                    if let Some(error) = error {
                        return Some(failed_output(
                            key.operation,
                            error.clone(),
                            host.borrow().guard_proofs.closed_recipe(),
                            host.borrow().uses.closed(),
                        ));
                    }
                }
                if let Operation::Source(source) = key.operation {
                    return Some(source_task::stalled(&host.borrow(), source, cause));
                }
                let failed_job = jobs.borrow()[&key.application].clone();
                let (failure, origin, scope, contextual, cycle_origin) = match cause {
                    StallCause::Cycle(members) => {
                        let identity = Rc::as_ptr(&members) as *const Key as usize;
                        let (_, contextual, origin) =
                            cycle_contexts.entry(identity).or_insert_with(|| {
                                let origin = std::sync::Arc::new(());
                                let contextual = cycle_projection::prepare(
                                    &host.borrow(),
                                    &jobs.borrow(),
                                    &members,
                                    &origin,
                                    &mut cycle_visits,
                                );
                                (members.clone(), contextual, origin)
                            });
                        let Some(contextual) = *contextual else {
                            return Some(failed_output(
                                key.operation,
                                host.borrow().diagnostic(
                                    Failure::new(
                                        "E_INTERNAL",
                                        "cyclic retained calls have no authored projection",
                                    ),
                                    failed_job.plan.at,
                                    failed_job.plan.scope,
                                ),
                                host.borrow().guard_proofs.closed_recipe(),
                                host.borrow().uses.closed(),
                            ));
                        };
                        let (source, scope, _) = cycle_projection::origin(
                            &host.borrow(),
                            &failed_job,
                            key.operation,
                            &mut cycle_visits,
                        )?;
                        let (source, scope) = if let Operation::Guard(index) = key.operation {
                            let candidate = &failed_job.plan.candidates[index];
                            failed_job.frames[index]
                                .borrow_mut()
                                .as_mut()
                                .unwrap()
                                .execution_complete = false;
                            if contextual {
                                (source, scope)
                            } else {
                                (candidate.support.as_ref()?.source, candidate.scope)
                            }
                        } else {
                            (source, scope)
                        };
                        let concept = contextual
                            && failed_job
                                .call_targets
                                .borrow()
                                .get(&key.operation)
                                .is_some_and(|&(_, concept)| concept);
                        (
                            Failure::new(
                                if concept {
                                    "E_CONCEPT_CYCLE"
                                } else {
                                    "E_ALIAS_CYCLE"
                                },
                                "cyclic retained selection dependency",
                            ),
                            source,
                            scope,
                            contextual,
                            contextual.then(|| origin.clone()),
                        )
                    }
                    StallCause::SchedulerInvariant => (
                        Failure::new(
                            "E_INTERNAL",
                            "retained selection dependency has no producer",
                        ),
                        failed_job.plan.at,
                        failed_job.plan.scope,
                        false,
                        None,
                    ),
                };
                let mut error = host.borrow().diagnostic(failure, origin, scope);
                error.cycle_origin = cycle_origin;
                let closed = host.borrow().guard_proofs.closed_recipe();
                let mut output = failed_output(
                    key.operation,
                    error.clone(),
                    closed,
                    host.borrow().uses.closed(),
                );
                match &mut output {
                    Output::Value(value) => {
                        Rc::get_mut(&mut Rc::get_mut(value).unwrap().canonical)
                            .unwrap()
                            .reusable = !contextual;
                    }
                    Output::Check(_) if matches!(key.operation, Operation::Guard(_)) => {
                        output = Output::Check(Ok(RetainedStage {
                            execution_complete: false,
                            state: CandidateState::GuardRejected,
                            outcome: Some(RetainedOutcome::Hard),
                            evidence: host.borrow().uses.closed(),
                            canonical_cause: Some(closed),
                            failure: Some(error),
                            failure_at_callsite: false,
                            contextual_failure: contextual,
                            obligations: Vec::new(),
                        }));
                    }
                    _ => {}
                }
                Some(output)
            });
            if retirement.is_err() {
                // Every admitted semantic cycle crosses a call or support guard. Failure
                // to cut one is a runtime/adapter invariant fault, not a reason
                // to retry legacy evaluation or leave a live closed-run stall.
                runtime.run_closed(|key, _| {
                    if let Operation::Source(source) = key.operation {
                        return source_task::stalled(
                            &host.borrow(),
                            source,
                            StallCause::SchedulerInvariant,
                        );
                    }
                    let failed_job = jobs.borrow()[&key.application].clone();
                    let error = host.borrow().diagnostic(
                        Failure::new(
                            "E_INTERNAL",
                            "retained selection cycle has no retiring call",
                        ),
                        failed_job.plan.at,
                        failed_job.plan.scope,
                    );
                    let closed = host.borrow().guard_proofs.closed_recipe();
                    failed_output(key.operation, error, closed, host.borrow().uses.closed())
                });
            }
            debug_assert_eq!(runtime.lifecycle(), Default::default());
            let result = runtime
                .result(root)
                .expect("closed selection has an outcome");
            (result, runtime.metrics(), cycle_visits)
        };
        self.retained_active -= 1;
        self.retained_preflight_family.set(preflight.0);
        self.retained_member_calls.set(preflight.1);
        self.retained_member_application.set(preflight.2);
        self.deferred_member_bracket = preflight.3;
        self.retained_formal_reads_scratch = preflight.4;
        self.retained_bound_reads_scratch = preflight.5;
        self.store.counters.retained_tasks += metrics.unique_tasks;
        self.store.counters.retained_polls += metrics.polls;
        self.store.counters.retained_requests += metrics.requests;
        self.store.counters.retained_join_slots += metrics.join_slot_updates;
        self.store.counters.retained_notifications += metrics.notifications;
        self.store.counters.retained_stall_passes += metrics.stall_passes;
        self.store.counters.retained_stall_graph_visits +=
            metrics.stall_graph_visits + cycle_visits;
        self.store.counters.retained_peak_live_tasks = self
            .store
            .counters
            .retained_peak_live_tasks
            .max(metrics.peak_live_tasks as u64);
        self.sync_retained_set_metrics();
        results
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
            execution_complete: plan.selection_complete.get()
                && work
                    .candidates
                    .iter()
                    .all(|candidate| candidate.execution_complete),
            reusable: plan.selection_reusable.get(),
            candidates: work.candidates.clone(),
            entry: work.entry.clone(),
            fallback: work.fallback.clone(),
            failure_cause: SelectionFailureCause::Closed,
            failure: None,
        };
        let result = self
            .finish_retained_selection(plan, &work, &mut record, decision)
            .map_err(|error| {
                if let Some(projected) = plan.project_cycle(&error) {
                    record.reusable = false;
                    record.execution_complete = false;
                    projected
                } else {
                    error
                }
            });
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
        self.publish_retained_selection(term, plan, result, at, scope, true)
    }

    fn publish_retained_selection(
        &mut self,
        term: TermId,
        plan: &Plan<'a>,
        result: &Answer<SelectionWork>,
        at: &'a Value,
        scope: ScopeId,
        count: bool,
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
        let result = result
            .and_then(|work| self.complete_retained_work(term, plan, work, &mut decision))
            .map_err(|error| plan.project_cycle(&error).unwrap_or(error));
        if let Err(error) = &result {
            self.retain_aborted_selection(term, plan, error);
            if !matches!(
                decision.outcome,
                SelectionOutcome::Ambiguous(_) | SelectionOutcome::NoImplementation
            ) {
                decision.outcome = SelectionOutcome::HardFailure(error.code);
            }
        }
        if count {
            self.store.counters.selection_records += 1;
        }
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
                    reusable: plan.selection_reusable.get() && plan.project_cycle(error).is_none(),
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
