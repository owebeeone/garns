//! Canonical choice and diagnostic completion from retained producer outcomes.
use super::*;

impl<'a> Session<'a> {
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
        if matches!(
            work.entry.outcome,
            RequirementOutcome::False | RequirementOutcome::Failure
        ) {
            record.failure_cause = SelectionFailureCause::EntryRequirement;
            return Err(self.retained_requirement_diagnostic(&work.entry, primary, at, scope));
        }
        if let Some(error) = results.iter().find(|c| c.outcome == RetainedOutcome::Hard) {
            record.reusable = !error.contextual_failure;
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
