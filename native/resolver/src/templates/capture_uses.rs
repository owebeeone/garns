//! Causal projection consumes the record retained by authoritative selection.
//! Records contain semantic identities and input paths, never a caller's token.
use super::guard_projection::ProjectionCaller;
use super::matching::MatchRecord;
use super::reference_uses::{UseContext, UseFailure};
use super::uses::EvidenceId;
use super::*;
use crate::declarations::model::{Entity, ScopeId, SymbolId};
use crate::intern::map;
use garns_syntax::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CandidateState {
    PatternRejected,
    AdmissionRejected,
    ReplayRejected,
    GuardRejected,
    Pending,
    Viable,
}

#[derive(Clone, Debug)]
pub(super) struct CandidateDecision {
    pub candidate: SymbolId,
    pub matching: MatchRecord,
    pub state: CandidateState,
    /// A strictly dominated candidate is retained for audit but cannot change the choice.
    pub needed_for_choice: bool,
    /// A hard failure ends selection at this stage; it is never a candidate rejection.
    pub failure: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub(super) enum SelectionOutcome {
    Pending,
    Primary,
    Selected(SymbolId),
    NoImplementation,
    Ambiguous(Vec<u32>),
    HardFailure(&'static str),
}

#[derive(Clone, Debug)]
pub(super) struct SelectionDecision {
    pub primary: SymbolId,
    pub outcome: SelectionOutcome,
    pub candidates: Vec<CandidateDecision>,
}

impl<'a> Session<'a> {
    pub(super) fn selected_context_use(
        &mut self,
        term: TermId,
        primary: SymbolId,
        selected: SymbolId,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<(UseContext, EvidenceId), UseFailure> {
        if self.retained_selections.contains_key(&term) {
            return self.retained_context_use(
                term,
                selected,
                environment,
                context,
                at,
                scope,
                depth,
            );
        }
        let closed = self.uses.closed();
        let record = self
            .selection_decisions
            .get(&term)
            .cloned()
            .ok_or_else(|| UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_INTERNAL",
                        "selected application lost its authoritative decision",
                    ),
                    at,
                    scope,
                ),
                evidence: closed,
            })?;
        let recorded_selected = match record.outcome {
            SelectionOutcome::Primary => Some(primary),
            SelectionOutcome::Selected(symbol) => Some(symbol),
            _ => None,
        };
        if record.primary != primary || recorded_selected != Some(selected) {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new("E_INTERNAL", "selected application changed its primary"),
                    at,
                    scope,
                ),
                evidence: closed,
            });
        }
        let mut selected_context = context;
        let mut evidence = closed;
        for candidate in &record.candidates {
            if !candidate.needed_for_choice {
                continue;
            }
            let (candidate_context, cause) = self.candidate_context_use(
                term,
                candidate,
                environment,
                context,
                at,
                scope,
                depth + 1,
            )?;
            evidence = self.uses.join(evidence, cause);
            if candidate.candidate == selected {
                selected_context = candidate_context;
            }
        }
        Ok((selected_context, evidence))
    }

    fn candidate_context_use(
        &mut self,
        term: TermId,
        recipe: &CandidateDecision,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<(UseContext, EvidenceId), UseFailure> {
        let closed = self.uses.closed();
        let site = self.use_site(at, scope);
        let caller = ProjectionCaller {
            context,
            semantic: environment,
            site,
        };
        let mut bindings = map();
        for &(symbol, path) in &recipe.matching.captures {
            self.store.counters.selection_projections += 1;
            let argument = self
                .guard_projected_input(path, caller, depth + 1)
                .map_err(|failure| UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence: closed,
                })?;
            bindings.insert(symbol, argument);
        }
        let mut evidence = closed;
        for &(path, facet) in &recipe.matching.causes {
            self.store.counters.selection_projections += 1;
            let argument = self
                .guard_projected_input(path, caller, depth + 1)
                .map_err(|failure| UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence: closed,
                })?;
            let cause = facet.project(&self.uses.get(argument));
            evidence = self.uses.join(evidence, cause);
        }
        if !recipe.matching.matched {
            return Ok((context, evidence));
        }
        if recipe.matching.replay {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "non-deduced selected checks need replay-use recipes",
                    ),
                    at,
                    scope,
                ),
                evidence: closed,
            });
        }
        let candidate = recipe.candidate;
        let candidate_environment = self
            .candidate_environments
            .get(&(term, candidate))
            .copied()
            .flatten()
            .ok_or_else(|| UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "failed selected admission needs complete use recipes",
                    ),
                    at,
                    scope,
                ),
                evidence: closed,
            })?;
        let mut context = UseContext {
            environment: self.uses.extend_environment(
                context.environment,
                bindings
                    .iter()
                    .map(|(&symbol, &argument)| (symbol, argument))
                    .collect(),
            ),
            ..context
        };
        for formal in self.core.symbol(candidate).formals.clone() {
            let Entity::Formal(view) = &self.core.symbol(formal).entity else {
                unreachable!();
            };
            let (default, prefix) = (view.default, view.constraint_scope);
            let slot = self
                .slot_for(formal, candidate_environment, at, scope, depth + 1)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?;
            if let Slot::Fixed {
                constraint: Some(constraint),
                ..
            } = slot
                && (self.store.contains_dependent(constraint)
                    || self.constant_type(constraint).is_none())
            {
                return Err(UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new(
                            "E_CONSTANT_UNSUPPORTED",
                            "selected structural constraints need admission-use recipes",
                        ),
                        at,
                        scope,
                    ),
                    evidence: closed,
                });
            }
            if let Some(&argument) = bindings.get(&formal) {
                if matches!(
                    slot,
                    Slot::Fixed {
                        constraint: Some(_),
                        ..
                    }
                ) {
                    evidence = self
                        .uses
                        .join(evidence, self.uses.get(argument).type_evidence);
                }
            } else {
                let default = default.expect("selected undeduced parameter has a default");
                let argument = self.form_actual_use(
                    default,
                    Some(&slot),
                    prefix,
                    candidate_environment,
                    context,
                    depth + 1,
                )?;
                let value = self.uses.get(argument);
                evidence = self.uses.join(evidence, value.validity_evidence);
                evidence = self.uses.join(evidence, value.kind_evidence);
                if matches!(
                    slot,
                    Slot::Fixed {
                        constraint: Some(_),
                        ..
                    }
                ) {
                    evidence = self.uses.join(evidence, value.type_evidence);
                }
                bindings.insert(formal, argument);
                context.environment = self
                    .uses
                    .extend_environment(context.environment, vec![(formal, argument)]);
            }
        }
        context.environment = self
            .uses
            .extend_environment(caller.context.environment, bindings.into_iter().collect());
        if let Some(expression) = self
            .guard_expression(candidate, false)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: closed,
            })?
        {
            if !self.guard_proof_supported(expression)
                || (recipe.state == CandidateState::Viable
                    && !self.evaluated_guard_only(expression))
            {
                return Err(UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new(
                            "E_CONSTANT_UNSUPPORTED",
                            "selected successful support guards need exact interface proofs",
                        ),
                        at,
                        scope,
                    ),
                    evidence: closed,
                });
            }
            let view = self.core.symbol(candidate);
            let local = view.members().unwrap_or(view.scope);
            let (outcome, proof) = self.condition_proof_use(
                expression,
                local,
                candidate_environment,
                context,
                at,
                depth + 1,
            )?;
            if outcome == Some(false) && recipe.state == CandidateState::GuardRejected {
                return Ok((caller.context, proof));
            }
            if outcome != Some(true) || recipe.state == CandidateState::GuardRejected {
                return Err(UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new(
                            "E_CONSTANT_UNSUPPORTED",
                            "pending selected conditions need symbolic use selection",
                        ),
                        at,
                        scope,
                    ),
                    evidence: closed,
                });
            }
            evidence = self.uses.join(evidence, proof);
        } else if recipe.state == CandidateState::GuardRejected {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "selected admission decisions need complete use recipes",
                    ),
                    at,
                    scope,
                ),
                evidence: closed,
            });
        }
        Ok((context, evidence))
    }
}
