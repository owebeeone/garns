//! Canonical choice and diagnostic completion from retained producer outcomes.
use super::*;
use garns_values::{Constant, validity::ValidType};

pub(super) async fn concept_task<'run, 'a: 'run>(
    context: TaskContext<'run, Key, Output>,
    key: Key,
    host: Rc<RefCell<&'run mut Session<'a>>>,
    _jobs: Jobs<'a>,
    job: Rc<Job<'a>>,
) -> Output {
    if let Some(record) = host.borrow().retained_concepts.get(&key.application) {
        if record.value.reusable {
            return Output::Value(Rc::new(ValueUse {
                canonical: record.value.clone(),
                dependent: [false; 6],
            }));
        }
    }
    let plan = &job.plan;
    let cached = {
        let session = host.borrow();
        if let Some(error) = session.retained_failure(key.application, plan.at, plan.scope) {
            Some(Err(error))
        } else if session.retained_selection_reusable(key.application) {
            session.selected.get(&key.application).copied().map(Ok)
        } else {
            None
        }
    };
    let selected = if let Some(result) = cached {
        result
    } else {
        let output = context
            .request(Key {
                operation: Operation::Selection,
                ..key
            })
            .await;
        let Output::Selection(result) = output.as_ref() else {
            unreachable!()
        };
        host.borrow_mut().publish_retained_selection(
            key.application,
            plan,
            result,
            plan.at,
            plan.scope,
            !job.external_selection,
        )
    };
    let (selected, environment) = match selected {
        Ok(selected) => selected,
        Err(error) => {
            let mut session = host.borrow_mut();
            let cause = session
                .retained_failure_recipe(key.application)
                .unwrap_or_else(|| session.guard_proofs.closed_recipe());
            let mut value = RetainedValue::failed(cause, error);
            if let Some(record) = session.retained_selections.get(&key.application) {
                value.reusable = record.reusable;
                value.execution_complete = record.execution_complete;
            }
            return session.complete_retained_concept(
                key,
                plan,
                plan.primary,
                plan.environment,
                cause,
                value,
                None,
            );
        }
    };
    let pending = host.borrow().retained_selection_pending(key.application);
    let interface = host.borrow_mut().retained_selection_interface_recipe(
        key.application,
        pending,
        plan.at,
        plan.scope,
    );
    let mut interface = match interface {
        Ok(recipe) => recipe,
        Err(error) => {
            let mut session = host.borrow_mut();
            let closed = session.guard_proofs.closed_recipe();
            return session.complete_retained_concept(
                key,
                plan,
                selected,
                environment,
                closed,
                RetainedValue::failed(closed, error),
                None,
            );
        }
    };
    if pending {
        let mut session = host.borrow_mut();
        let mut value =
            RetainedValue::pending(session.guard_proofs.closed_recipe(), ValidType::BOOLEAN);
        let record = &session.retained_selections[&key.application];
        if session.store.contains_dependent(plan.actual) {
            value
                .obligations
                .push(super::super::retained_candidate::RetainedObligation {
                    stage: CandidateState::Pending,
                    source: plan.at as *const Value as usize,
                    scope: plan.scope,
                    environment: plan.environment,
                });
        }
        value
            .obligations
            .extend(record.entry.obligations.iter().cloned());
        value
            .obligations
            .extend(record.fallback.obligations.iter().cloned());
        for candidate in &record.candidates {
            value
                .obligations
                .extend(candidate.obligations.iter().cloned());
        }
        return session.complete_retained_concept(
            key,
            plan,
            selected,
            environment,
            interface,
            value,
            None,
        );
    }
    let (scope, entry, body) = {
        let mut session = host.borrow_mut();
        let view = session.core.symbol(selected);
        let scope = view.members().unwrap_or(view.scope);
        let entry = if selected != plan.primary {
            session.guard_expression(selected, true)
        } else {
            Ok(None)
        };
        (scope, entry, session.retained_concept_body(selected))
    };
    if let Err(error) = entry.as_ref().map(|_| ()).and(body.as_ref().map(|_| ())) {
        let mut session = host.borrow_mut();
        let closed = session.guard_proofs.closed_recipe();
        return session.complete_retained_concept(
            key,
            plan,
            selected,
            environment,
            interface,
            RetainedValue::failed(closed, error.clone()),
            None,
        );
    }
    if let Some(source) = entry.unwrap() {
        let frame = {
            let mut session = host.borrow_mut();
            session.store.counters.retained_entry_requirements += 1;
            session.retained_concept_frame(key.application, selected, environment, source, scope)
        };
        let value = match frame {
            Ok(frame) => {
                tasks::evaluate(
                    &context,
                    key,
                    &host,
                    &job,
                    EvaluationOwner::ConceptEntry,
                    frame,
                )
                .await
            }
            Err(error) => Rc::new(ValueUse::closed(RetainedValue::failed(
                host.borrow().guard_proofs.closed_recipe(),
                error,
            ))),
        };
        let mut session = host.borrow_mut();
        if value.failure.is_some() || value.value != Some(Constant::Boolean(true)) {
            let mut value = value.canonical.as_ref().clone();
            if value.value == Some(Constant::Boolean(false)) {
                value.failure = Some(session.diagnostic(
                    Failure::new(
                        "E_TEMPLATE_REQUIREMENT",
                        format!(
                            "family requirement is false for {}",
                            session.core.symbol(selected).name
                        ),
                    ),
                    plan.at,
                    plan.scope,
                ));
            }
            if value.failure.is_some() {
                value.facets = [session.guard_proofs.closed_recipe(); 6];
            } else {
                interface = session.guard_proofs.join(interface, value.facets[0]);
            }
            return session.complete_retained_concept(
                key,
                plan,
                selected,
                environment,
                interface,
                value,
                None,
            );
        }
        interface = session.guard_proofs.join(interface, value.facets[0]);
    }
    let body = body.unwrap();
    let frame = {
        let mut session = host.borrow_mut();
        session.store.counters.retained_concept_bodies += 1;
        session.retained_concept_frame(key.application, selected, environment, body, scope)
    };
    let value = match frame {
        Ok(frame) => {
            tasks::evaluate(&context, key, &host, &job, EvaluationOwner::Concept, frame).await
        }
        Err(error) => Rc::new(ValueUse::closed(RetainedValue::failed(
            host.borrow().guard_proofs.closed_recipe(),
            error,
        ))),
    };
    let mut session = host.borrow_mut();
    let mut value = value.canonical.as_ref().clone();
    if value.failure.is_none() {
        let choice = session.retained_concept_choice_recipe(key.application);
        value.facets[0] = session.guard_proofs.join(choice, value.facets[0]);
    } else {
        // Selected body failures cross the hard concept-body boundary. A later
        // supports caller must not borrow body inputs to reclassify that error.
        value.facets = [session.guard_proofs.closed_recipe(); 6];
    }
    session.complete_retained_concept(
        key,
        plan,
        selected,
        environment,
        interface,
        value,
        Some((body, scope)),
    )
}

impl<'a> Session<'a> {
    pub(super) fn retained_concept_choice_recipe(
        &mut self,
        application: TermId,
    ) -> super::super::guard_proofs::RecipeId {
        let completed = self.retained_selections[&application].clone();
        let decision = self.selection_decisions[&application].clone();
        let mut cause = self.guard_proofs.closed_recipe();
        for (candidate, decision) in completed.candidates.iter().zip(&decision.candidates) {
            self.store.counters.support_interface_visits += 1;
            if decision.needed_for_choice {
                cause = self.guard_proofs.join(cause, candidate.cause);
            }
        }
        cause
    }

    fn complete_retained_concept(
        &mut self,
        key: Key,
        plan: &Plan<'a>,
        selected: SymbolId,
        environment: EnvironmentId,
        interface: super::super::guard_proofs::RecipeId,
        mut value: RetainedValue,
        body: Option<(&'a Value, ScopeId)>,
    ) -> Output {
        if let Some(error) = &value.failure {
            if let Some(projected) = plan.project_cycle(error) {
                value.failure = Some(projected);
                value.reusable = false;
                value.execution_complete = false;
            }
        }
        if matches!(value.value, Some(Constant::Boolean(_))) {
            // A concept's completed result has fixed Boolean kind/type. Its
            // truth and validity may depend on inputs; the result type cannot.
            for index in [1, 2, 4, 5] {
                value.facets[index] = self.guard_proofs.closed_recipe();
            }
            value.ty = ValidType::BOOLEAN;
        }
        if value.failure.is_none() {
            value.facets[3] = self.guard_proofs.join(value.facets[3], interface);
        }
        let failure_at_callsite = value.failure.as_ref().is_some_and(|error| {
            !matches!(error.code, "E_ALIAS_CYCLE" | "E_CONCEPT_CYCLE")
                && error.source_node == Some(plan.at as *const Value as usize)
        });
        if failure_at_callsite {
            let error = value.failure.as_mut().unwrap();
            error.file.clear();
            error.line = 0;
            error.column = 0;
            error.source_node = None;
        }
        let value = Rc::new(value);
        self.retained_concepts.insert(
            key.application,
            Rc::new(RetainedConcept {
                application: key.application,
                primary: plan.primary,
                selected,
                environment,
                source: plan.at as *const Value as usize,
                scope: plan.scope,
                body_source: body.map(|(source, _)| source as *const Value as usize),
                body_scope: body.map(|(_, scope)| scope),
                failure_at_callsite,
                interface,
                value: value.clone(),
            }),
        );
        self.retained_concept_inputs
            .insert((selected, environment), key.application);
        Output::Value(Rc::new(ValueUse {
            canonical: value,
            dependent: [false; 6],
        }))
    }

    pub(super) fn finish_retained_selection(
        &mut self,
        plan: &Plan<'a>,
        work: &SelectionWork,
        record: &mut RetainedSelection,
        decision: &mut SelectionDecision,
    ) -> Answer<(SymbolId, EnvironmentId)> {
        let (primary, environment, at, scope) =
            (plan.primary, plan.environment, plan.at, plan.scope);
        let results = &work.candidates;
        if self.store.contains_dependent(plan.actual) {
            decision.outcome = SelectionOutcome::Pending;
            return Ok((primary, environment));
        }
        if matches!(
            work.entry.outcome,
            RequirementOutcome::False | RequirementOutcome::Failure
        ) {
            record.failure_cause = SelectionFailureCause::EntryRequirement;
            return Err(self.retained_requirement_diagnostic(&work.entry, primary, at, scope));
        }
        if let Some(error) = results.iter().find(|c| c.outcome == RetainedOutcome::Hard) {
            record.reusable &= !error.contextual_failure;
            record.execution_complete &= !error.contextual_failure;
            record.failure_cause = SelectionFailureCause::Candidate(error.candidate);
            let mut diagnostic = error
                .failure
                .clone()
                .expect("hard candidate has its failure");
            if error.failure_at_callsite {
                diagnostic =
                    self.diagnostic(Failure::new(diagnostic.code, diagnostic.message), at, scope);
            }
            return Err(diagnostic);
        }
        // A reached fallback operation failure has its own cause. Only D19's
        // false fallback after registered exhaustion combines rejection witnesses.
        if work.fallback.outcome == RequirementOutcome::Failure {
            record.failure_cause = SelectionFailureCause::PrimaryRequirement;
            return Err(self.retained_requirement_diagnostic(&work.fallback, primary, at, scope));
        }
        if work.fallback.outcome == RequirementOutcome::False {
            if plan.candidates.is_empty() {
                record.failure_cause = SelectionFailureCause::PrimaryRequirement;
                return Err(self.retained_requirement_diagnostic(
                    &work.fallback,
                    primary,
                    at,
                    scope,
                ));
            }
            record.failure_cause = SelectionFailureCause::ExhaustionPlusPrimary;
            decision.outcome = SelectionOutcome::NoImplementation;
            return self.fail(
                "E_NO_SPECIALIZATION",
                format!(
                    "no matching implementation for {}",
                    self.core.symbol(primary).name
                ),
                at,
                scope,
            );
        }
        let ranking = work
            .ranking
            .as_deref()
            .expect("unblocked selection was ranked once");
        if matches!(ranking, Selection::None) && plan.declaration_only {
            record.failure_cause = SelectionFailureCause::Exhaustion;
            decision.outcome = SelectionOutcome::NoImplementation;
            return self.fail(
                "E_NO_SPECIALIZATION",
                format!(
                    "no matching implementation for {}",
                    self.core.symbol(primary).name
                ),
                at,
                scope,
            );
        }
        if work.entry.outcome == RequirementOutcome::Pending
            || work.fallback.outcome == RequirementOutcome::Pending
        {
            decision.outcome = SelectionOutcome::Pending;
            return Ok((primary, environment));
        }
        match ranking {
            Selection::None => {
                decision.outcome = SelectionOutcome::Primary;
                Ok((primary, environment))
            }
            Selection::Ambiguous(candidates) => {
                if candidates.iter().any(|id| {
                    results.iter().any(|r| {
                        r.candidate == SymbolId::from_index(*id as usize)
                            && r.outcome == RetainedOutcome::Pending
                    })
                }) {
                    decision.outcome = SelectionOutcome::Pending;
                    return Ok((primary, environment));
                }
                decision.outcome = SelectionOutcome::Ambiguous(candidates.clone());
                self.fail(
                    "E_SPECIALIZATION_AMBIGUOUS",
                    format!(
                        "no unique most-specific specialization for {}",
                        self.core.symbol(primary).name
                    ),
                    at,
                    scope,
                )
            }
            Selection::Unique { candidate, .. } => {
                let candidate = *candidate;
                let selected = SymbolId::from_index(candidate as usize);
                let result = results.iter().find(|r| r.candidate == selected).unwrap();
                if result.outcome == RetainedOutcome::Pending {
                    decision.outcome = SelectionOutcome::Pending;
                    return Ok((primary, environment));
                }
                let members = self.core.symbol(selected).members().unwrap();
                for &formal in &self.core.symbol(primary).formals {
                    let view = self.core.symbol(formal);
                    if view.visibility == Visibility::Public
                        && self.core.names(members).contains(&view.name)
                    {
                        return self.fail(
                            "E_DUPLICATE",
                            format!(
                                "duplicate member {} from the primary public formal",
                                view.name
                            ),
                            at,
                            scope,
                        );
                    }
                }
                let winner = plan
                    .candidates
                    .iter()
                    .find(|c| c.candidate.id == candidate)
                    .unwrap()
                    .candidate;
                for (other, record) in plan
                    .candidates
                    .iter()
                    .map(|c| &c.candidate)
                    .zip(&mut decision.candidates)
                {
                    if other.id == candidate || record.state == CandidateState::PatternRejected {
                        continue;
                    }
                    let dominated = if matches!(
                        record.state,
                        CandidateState::Viable | CandidateState::Pending
                    ) {
                        true
                    } else {
                        self.store.counters.ordering_pairs += 1;
                        self.store
                            .subsumes(other.pattern, winner.pattern)
                            .map_err(|e| self.diagnostic(e, at, scope))?
                            && !self
                                .store
                                .subsumes(winner.pattern, other.pattern)
                                .map_err(|e| self.diagnostic(e, at, scope))?
                    };
                    record.needed_for_choice = !dominated;
                }
                decision.outcome = SelectionOutcome::Selected(selected);
                Ok((selected, result.environment))
            }
        }
    }

    fn retained_requirement_diagnostic(
        &self,
        requirement: &RetainedRequirement,
        primary: SymbolId,
        at: &'a Value,
        scope: ScopeId,
    ) -> Diagnostic {
        if let Some(diagnostic) = &requirement.failure {
            if !requirement.failure_at_callsite {
                return diagnostic.clone();
            }
            let mut projected = self.diagnostic(
                Failure::new(diagnostic.code, diagnostic.message.clone()),
                at,
                scope,
            );
            projected.related = diagnostic.related.clone();
            projected.cycle_origin = diagnostic.cycle_origin.clone();
            return projected;
        }
        self.diagnostic(
            Failure::new(
                "E_TEMPLATE_REQUIREMENT",
                format!(
                    "{} requirement is false for {}",
                    if requirement.phase == RequirementPhase::Entry {
                        "family"
                    } else {
                        "template"
                    },
                    self.core.symbol(primary).name
                ),
            ),
            at,
            scope,
        )
    }
}
