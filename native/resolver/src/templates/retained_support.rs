//! Positive scalar module support probes split preparation from child selection.
//! The shared runtime supplies the child result; these leaves never run a driver.
use super::capture_uses::CandidateState;
use super::reference_uses::{UseContext, UseFailure};
use super::resolve::Answer;
use super::retained_candidate::{RetainedObligation, RetainedOutcome, RetainedStage};
use super::retained_requirements::RequirementOutcome;
use super::uses::EvidenceId;
use super::*;
use crate::declarations::model::{Diagnostic, ScopeId, SymbolId};
use garns_syntax::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SupportOutcome {
    True,
    False,
    Pending,
    Hard,
}

#[derive(Clone, Copy)]
pub(super) struct SupportChild {
    pub application: TermId,
    pub primary: SymbolId,
    pub environment: EnvironmentId,
}

#[derive(Clone)]
pub(super) struct PreparedSupport<'a> {
    pub application: TermId,
    pub primary: SymbolId,
    pub family: TermId,
    pub arguments: PackId,
    pub environment: EnvironmentId,
    pub context: UseContext,
    pub formation: EvidenceId,
    pub parent_seed: u32,
    pub source: &'a Value,
    pub scope: ScopeId,
    pub caller_environment: EnvironmentId,
}

#[derive(Clone)]
pub(super) struct SupportResult<'a> {
    pub stage: RetainedStage,
    /// The actual preparation/child diagnostic before probe-local rejection.
    pub child_failure: Option<Diagnostic>,
    pub outcome: SupportOutcome,
    pub child: Option<SupportChild>,
    pub source: &'a Value,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
}

/// M4: a preparation in progress: the binder state between graph requests.
pub(super) struct SupportRun<'a> {
    pub primary: SymbolId,
    pub outer: EnvironmentId,
    pub signature: SignatureId,
    pub state: super::source_binding::SourceBindingState<'a>,
    pub source: &'a Value,
    pub scope: ScopeId,
    pub caller_environment: EnvironmentId,
    pub parent_seed: u32,
}

pub(super) enum SupportPreparation<'a> {
    Child(PreparedSupport<'a>),
    Complete(SupportResult<'a>),
}

impl<'a> Session<'a> {
    /// A probe preparation's result: a pending formed actual completes as an
    /// obligation, a failure is classified for the probe, otherwise the child.
    pub(super) fn retained_support_preparation(
        &mut self,
        prepared: std::result::Result<PreparedSupport<'a>, UseFailure>,
        primary: SymbolId,
        source: &'a Value,
        scope: ScopeId,
        caller_environment: EnvironmentId,
    ) -> Answer<SupportPreparation<'a>> {
        match prepared {
            Ok(prepared) if self.store.contains_dependent(prepared.application) => {
                // A formed but unresolved actual is an obligation, not a concrete
                // child selection. Its edge records formation only; no child
                // selection record or supported-body result is manufactured.
                Ok(SupportPreparation::Complete(SupportResult {
                    stage: RetainedStage {
                        execution_complete: true,
                        state: CandidateState::Pending,
                        outcome: Some(RetainedOutcome::Pending),
                        evidence: prepared.formation,
                        canonical_cause: None,
                        failure: None,
                        failure_at_callsite: false,
                        contextual_failure: false,
                        obligations: vec![RetainedObligation {
                            stage: CandidateState::GuardRejected,
                            source: source as *const Value as usize,
                            scope,
                            environment: caller_environment,
                        }],
                    },
                    child_failure: None,
                    outcome: SupportOutcome::Pending,
                    child: Some(SupportChild {
                        application: prepared.application,
                        primary,
                        environment: prepared.environment,
                    }),
                    source,
                    scope,
                    environment: caller_environment,
                }))
            }
            Ok(prepared) => Ok(SupportPreparation::Child(prepared)),
            Err(failure) => self
                .retained_support_failure(failure, None, source, scope, caller_environment)
                .map(SupportPreparation::Complete),
        }
    }

    /// M4: begin a preparation whose binder a graph driver may advance one
    /// step at a time, supplying graph-formed arguments and defaults.
    pub(super) fn retained_support_begin(
        &mut self,
        primary: SymbolId,
        outer: EnvironmentId,
        signature: SignatureId,
        actuals: &[&'a Value],
        source: &'a Value,
        scope: ScopeId,
        caller_environment: EnvironmentId,
        context: UseContext,
        depth: usize,
        parent_seed: u32,
    ) -> std::result::Result<SupportRun<'a>, UseFailure> {
        let state = self.source_binding_start(
            signature,
            actuals,
            caller_environment,
            outer,
            context,
            context,
            source,
            scope,
            depth + 1,
            self.core.symbol(primary).kind() == crate::declarations::kinds::Kind::Concept,
            crate::intern::Map::default(),
        )?;
        Ok(SupportRun {
            primary,
            outer,
            signature,
            state,
            source,
            scope,
            caller_environment,
            parent_seed,
        })
    }

    pub(super) fn retained_support_end(
        &mut self,
        run: SupportRun<'a>,
    ) -> std::result::Result<PreparedSupport<'a>, UseFailure> {
        let SupportRun {
            primary,
            outer,
            signature,
            state,
            source,
            scope,
            caller_environment,
            parent_seed,
        } = run;
        let (binding, context, supplied) = self.source_binding_finish(state)?;
        self.retained_support_bound(
            primary,
            outer,
            signature,
            (binding, context, supplied),
            source,
            scope,
            caller_environment,
            parent_seed,
        )
    }
    pub(super) fn retained_support_bound(
        &mut self,
        primary: SymbolId,
        outer: EnvironmentId,
        signature: SignatureId,
        bound: (Binding, UseContext, super::uses::UsePackId),
        source: &'a Value,
        scope: ScopeId,
        caller_environment: EnvironmentId,
        parent_seed: u32,
    ) -> std::result::Result<PreparedSupport<'a>, UseFailure> {
        let closed = self.uses.closed();
        let (binding, context, supplied) = bound;
        let family = self.store.intern(Term::Family {
            symbol: primary,
            environment: outer,
            signature,
        });
        let Binding::Bound {
            arguments,
            environment: local,
        } = binding
        else {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new("E_INTERNAL", "atomic support binding remained incomplete"),
                    source,
                    scope,
                ),
                evidence: closed,
            });
        };
        // Formation validity and exactly the properties read by scalar admission.
        // These are returned uses, not another admission or expression evaluation.
        let mut formation = closed;
        let count = self.store.signature_of(signature).formals.len();
        for index in 0..count {
            self.store.counters.support_formation_slots += 1;
            let slot = self.store.signature_of(signature).formals[index]
                .slot
                .clone();
            let argument = self
                .use_element(supplied, index)
                .expect("bound scalar has an argument use");
            let value = self.uses.get(argument);
            formation = self.uses.join(formation, value.validity_evidence);
            if slot != Slot::Pack {
                formation = self.uses.join(formation, value.kind_evidence);
            }
            if let Slot::Fixed {
                domain,
                constraint: Some(_),
                ..
            } = slot
            {
                let admission = if domain == Domain::only(Category::Value) {
                    rules::AdmissionContext::Value
                } else {
                    rules::AdmissionContext::General
                };
                let facet = rules::admission_failure_facet("E_CONSTRAINT", admission);
                formation = self.uses.join(formation, facet.project(&value));
            }
        }
        let environment =
            self.store
                .owned_environment(outer, primary, self.store.bindings(local).to_vec());
        let application = self.store.intern(Term::Application {
            family,
            arguments,
            category: super::resolve::category(self.core.symbol(primary).kind()).unwrap(),
        });
        self.application_environments
            .insert(application, environment);
        Ok(PreparedSupport {
            application,
            primary,
            family,
            arguments,
            environment,
            context,
            formation,
            parent_seed,
            source,
            scope,
            caller_environment,
        })
    }

    /// The child selection has already been published by the shared runtime.
    pub(super) fn retained_support_finish(
        &mut self,
        prepared: PreparedSupport<'a>,
        child_result: Answer<(SymbolId, EnvironmentId)>,
        depth: usize,
    ) -> Answer<SupportResult<'a>> {
        let boundary = self.substitution.enter_token(prepared.context.token);
        let result = self.retained_support_finish_leaf(prepared, child_result, depth);
        self.substitution.leave(boundary);
        result
    }

    fn retained_support_finish_leaf(
        &mut self,
        prepared: PreparedSupport<'a>,
        child_result: Answer<(SymbolId, EnvironmentId)>,
        depth: usize,
    ) -> Answer<SupportResult<'a>> {
        let child = SupportChild {
            application: prepared.application,
            primary: prepared.primary,
            environment: prepared.environment,
        };
        if let Err(diagnostic) = child_result {
            let original = diagnostic.clone();
            let recipe = self
                .retained_failure_recipe(prepared.application)
                .unwrap_or(self.guard_proofs.closed_recipe());
            let (cause, dependent) = self.retained_support_compose(&prepared, recipe, depth + 1)?;
            let failure = UseFailure {
                diagnostic,
                evidence: if dependent {
                    self.uses.token(prepared.context.token)
                } else {
                    self.uses.closed()
                },
            };
            let mut result = self.retained_support_failure(
                failure,
                Some(child),
                prepared.source,
                prepared.scope,
                prepared.caller_environment,
            )?;
            // The hard inner boundary closes both the permission channel and the
            // canonical cause imported by an enclosing support operation.
            result.stage.evidence = self.uses.closed();
            result.stage.canonical_cause = Some(if result.outcome == SupportOutcome::False {
                cause
            } else {
                self.guard_proofs.closed_recipe()
            });
            result.child_failure = Some(original);
            return Ok(result);
        }
        let pending = self.retained_selection_pending(prepared.application);
        let child_recipe = self.retained_support_interface_recipe(&prepared, pending)?;
        let (child_cause, _) = self.retained_support_compose(&prepared, child_recipe, depth + 1)?;
        let formation = self.retained_support_formation_recipe(&prepared, depth + 1)?;
        let cause = self.guard_proofs.join(child_cause, formation);
        self.sync_retained_set_metrics();
        let evidence = self.uses.closed();
        let (outcome, state, candidate_outcome, obligations) = if pending {
            (
                SupportOutcome::Pending,
                CandidateState::Pending,
                Some(RetainedOutcome::Pending),
                vec![RetainedObligation {
                    stage: CandidateState::GuardRejected,
                    source: prepared.source as *const Value as usize,
                    scope: prepared.scope,
                    environment: prepared.caller_environment,
                }],
            )
        } else {
            (
                SupportOutcome::True,
                CandidateState::GuardRejected,
                None,
                Vec::new(),
            )
        };
        Ok(SupportResult {
            stage: RetainedStage {
                execution_complete: true,
                state,
                outcome: candidate_outcome,
                evidence,
                canonical_cause: Some(cause),
                failure: None,
                failure_at_callsite: false,
                contextual_failure: false,
                obligations,
            },
            child_failure: None,
            outcome,
            child: Some(child),
            source: prepared.source,
            scope: prepared.scope,
            environment: prepared.caller_environment,
        })
    }

    /// Project actual interface/selection witnesses, never the selected member's
    /// provenance or a union of supplied value identities.
    fn retained_support_interface_recipe(
        &mut self,
        prepared: &PreparedSupport<'a>,
        pending: bool,
    ) -> Answer<super::guard_proofs::RecipeId> {
        self.retained_selection_interface_recipe(
            prepared.application,
            pending,
            prepared.source,
            prepared.scope,
        )
    }

    pub(super) fn retained_selection_interface_recipe(
        &mut self,
        application: TermId,
        pending: bool,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<super::guard_proofs::RecipeId> {
        let recipe = if let Some(&recipe) = self.retained_interface_proofs.get(&application) {
            recipe
        } else {
            let completed = self
                .retained_selections
                .get(&application)
                .cloned()
                .ok_or_else(|| {
                    self.diagnostic(
                        Failure::new("E_INTERNAL", "support child has no retained selection"),
                        at,
                        scope,
                    )
                })?;
            let choice = self
                .selection_decisions
                .get(&application)
                .cloned()
                .ok_or_else(|| {
                    self.diagnostic(
                        Failure::new("E_INTERNAL", "support child has no retained choice"),
                        at,
                        scope,
                    )
                })?;
            if completed.candidates.len() != choice.candidates.len() {
                return self.fail(
                    "E_INTERNAL",
                    "support child candidate records disagree",
                    at,
                    scope,
                );
            }
            let mut recipe = self.guard_proofs.closed_recipe();
            for requirement in [&completed.entry, &completed.fallback] {
                self.store.counters.support_interface_visits += 1;
                if (requirement.outcome == RequirementOutcome::True
                    || (pending && requirement.outcome == RequirementOutcome::Pending))
                    && let Some(cause) = requirement.cause
                {
                    recipe = self.guard_proofs.join(recipe, cause);
                }
            }
            for (candidate, decision) in completed.candidates.iter().zip(&choice.candidates) {
                self.store.counters.support_interface_visits += 1;
                if candidate.candidate != decision.candidate {
                    return self.fail(
                        "E_INTERNAL",
                        "support child candidate order changed",
                        at,
                        scope,
                    );
                }
                if decision.needed_for_choice {
                    recipe = self.guard_proofs.join(recipe, candidate.cause);
                }
            }
            self.retained_interface_proofs.insert(application, recipe);
            recipe
        };
        self.sync_retained_set_metrics();
        Ok(recipe)
    }

    fn retained_support_failure(
        &mut self,
        failure: UseFailure,
        child: Option<SupportChild>,
        source: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
    ) -> Answer<SupportResult<'a>> {
        let semantic = Failure::new(failure.diagnostic.code, failure.diagnostic.message.clone());
        let rejected = self
            .substitution
            .can_reject(&semantic, failure.evidence, &mut self.uses, &mut self.store)
            .map_err(|error| self.diagnostic(error, source, scope))?;
        Ok(SupportResult {
            stage: RetainedStage {
                execution_complete: true,
                state: CandidateState::GuardRejected,
                outcome: Some(if rejected {
                    RetainedOutcome::Rejected
                } else {
                    RetainedOutcome::Hard
                }),
                // A hard inner probe cannot lend an outer token to a later
                // consumer and become a soft failure outside its own boundary.
                evidence: if rejected {
                    failure.evidence
                } else {
                    self.uses.closed()
                },
                canonical_cause: None,
                failure: (!rejected).then(|| failure.diagnostic.clone()),
                failure_at_callsite: false,
                contextual_failure: false,
                obligations: Vec::new(),
            },
            child_failure: Some(failure.diagnostic),
            outcome: if rejected {
                SupportOutcome::False
            } else {
                SupportOutcome::Hard
            },
            child,
            source,
            scope,
            environment,
        })
    }
}

#[cfg(test)]
mod tests {
    include!("retained_support/tests.rs");
}
