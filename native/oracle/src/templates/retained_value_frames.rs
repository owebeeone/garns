//! Canonical value frames and record conversion; these operations never evaluate
//! a condition, default or selected body for a second time.
use super::capture_uses::CandidateState;
use super::guard_projection::{ProjectionCaller, ProjectionSeed};
use super::reference_uses::UseContext;
use super::resolve::Answer;
use super::retained_candidate::{
    CandidateFrame, RetainedObligation, RetainedOutcome, RetainedStage,
};
use super::retained_requirements::{RequirementOutcome, RequirementPhase, RetainedRequirement};
use super::retained_selection::EvaluationFrame;
use super::retained_values::{RetainedValue, ValueUse};
use super::*;
use crate::declarations::model::{Entity, ScopeId, SymbolId};
use crate::intern::map;
use garns_syntax::Value;
use garns_values::{Constant, ConstantType};
use std::rc::Rc;

impl<'a> Session<'a> {
    pub(super) fn retained_evaluation_frame(
        &mut self,
        environment: EnvironmentId,
        source: &'a Value,
        scope: ScopeId,
        expected: Option<ConstantType>,
    ) -> Rc<EvaluationFrame<'a>> {
        let token = self.substitution.fresh_token();
        let seed = self.guard_proofs.seeds.len() as u32;
        let site = self.use_site(source, scope);
        self.guard_proofs
            .seeds
            .push(ProjectionSeed::new(token, site));
        self.guard_proofs.context_seeds.insert(token, seed);
        let context = UseContext {
            token,
            environment: self.guard_projection_environment(environment, None, seed),
        };
        Rc::new(EvaluationFrame {
            environment,
            context,
            seed,
            source,
            scope,
            expected,
            root_expr: None,
            member: false,
            value: false,
        })
    }

    pub(super) fn retained_concept_frame(
        &mut self,
        term: TermId,
        selected: SymbolId,
        environment: EnvironmentId,
        source: &'a Value,
        scope: ScopeId,
    ) -> Answer<Rc<EvaluationFrame<'a>>> {
        let input = self.application_environments[&term];
        let mut frame =
            self.retained_evaluation_frame(input, source, scope, Some(ConstantType::BOOLEAN));
        let frame_mut = Rc::get_mut(&mut frame).unwrap();
        frame_mut.environment = environment;
        let record = self.retained_selections[&term].clone();
        let Some(candidate) = record
            .candidates
            .iter()
            .find(|candidate| candidate.candidate == selected)
        else {
            return Ok(frame);
        };
        let caller = ProjectionCaller {
            context: frame_mut.context,
            semantic: input,
            site: self.use_site(source, scope),
        };
        let mut bindings = Vec::new();
        let closed = self.uses.closed();
        let mut memo = map();
        for &(symbol, path) in &candidate.matching.captures {
            let argument = self
                .guard_projected_input(path, caller, 0)
                .map_err(|failure| self.diagnostic(failure, source, scope))?;
            bindings.push((symbol, argument));
        }
        for default in &candidate.defaults {
            let mut facets = [closed; 6];
            for (slot, recipe) in facets.iter_mut().zip(default.facets) {
                *slot = self
                    .instantiate_guard_proof(recipe, caller, &mut memo, 0)
                    .map_err(|failure| self.diagnostic(failure, source, scope))?;
            }
            let Entity::Formal(formal) = &self.core.symbol(default.symbol).entity else {
                unreachable!()
            };
            let at = formal.default.unwrap();
            let site = self.use_site(at, formal.constraint_scope);
            let argument = self.uses.derived(uses::ArgumentUse {
                term: default.term,
                site,
                evidence: facets[0],
                kind_evidence: facets[1],
                type_evidence: facets[2],
                validity_evidence: facets[3],
                shape_evidence: facets[4],
                member_evidence: facets[5],
                environment: self.uses.empty_environment(),
                pack: None,
                family: None,
                target: None,
            });
            bindings.push((default.symbol, argument));
        }
        frame_mut.context.environment = self
            .uses
            .extend_environment(frame_mut.context.environment, bindings);
        Ok(frame)
    }

    pub(super) fn retained_requirement_from_value(
        &mut self,
        _primary: SymbolId,
        environment: EnvironmentId,
        phase: RequirementPhase,
        expression: &'a Value,
        scope: ScopeId,
        callsite: &'a Value,
        _caller_scope: ScopeId,
        value: &RetainedValue,
    ) -> Answer<Rc<RetainedRequirement>> {
        let outcome = if value.failure.is_some() {
            RequirementOutcome::Failure
        } else {
            match &value.value {
                Some(Constant::Boolean(true)) => RequirementOutcome::True,
                Some(Constant::Boolean(false)) => RequirementOutcome::False,
                None => RequirementOutcome::Pending,
                _ => {
                    return self.fail(
                        "E_CONSTANT_OPERAND_TYPE",
                        "constant has wrong result type",
                        expression,
                        scope,
                    );
                }
            }
        };
        let mut failure = value.failure.clone();
        let failure_at_callsite = failure.as_ref().is_some_and(|error| {
            error.cycle_origin.is_none()
                && error.source_node == Some(callsite as *const Value as usize)
        });
        if failure_at_callsite {
            if let Some(error) = &mut failure {
                error.file.clear();
                error.line = 0;
                error.column = 0;
                error.source_node = None;
            }
        }
        // Child operations retain their own pending records. The requirement
        // publishes only its authored obligation, without copying child suffixes.
        let obligations = if outcome == RequirementOutcome::Pending || !value.obligations.is_empty()
        {
            vec![RetainedObligation {
                stage: CandidateState::GuardRejected,
                source: expression as *const Value as usize,
                scope,
                environment,
            }]
        } else {
            Vec::new()
        };
        Ok(Rc::new(RetainedRequirement {
            phase,
            outcome,
            source: Some(expression as *const Value as usize),
            scope,
            environment,
            cause: Some(value.facets[0]),
            failure,
            failure_at_callsite,
            obligations,
        }))
    }

    pub(super) fn retained_candidate_from_value(
        &mut self,
        frame: &CandidateFrame,
        value: &ValueUse,
        source: &'a Value,
        scope: ScopeId,
    ) -> Answer<RetainedStage> {
        let mut failure = value.failure.clone();
        let outcome = if let Some(error) = &failure {
            let rejected = rules::permits_rejection(error.code) && value.dependent[0];
            if rejected {
                failure = None;
            }
            Some(if rejected {
                RetainedOutcome::Rejected
            } else {
                RetainedOutcome::Hard
            })
        } else {
            match &value.value {
                Some(Constant::Boolean(true)) => None,
                Some(Constant::Boolean(false)) => Some(RetainedOutcome::Rejected),
                None => Some(RetainedOutcome::Pending),
                _ => {
                    return self.fail(
                        "E_CONSTANT_OPERAND_TYPE",
                        "constant has wrong result type",
                        source,
                        scope,
                    );
                }
            }
        };
        // Wrapper elision must not move the owning guard's obligation to an
        // operand. Child calls retain their own detailed pending records; this
        // stage records its single authored operation, including a reached open
        // operand later dominated by a known result.
        let obligations =
            if outcome == Some(RetainedOutcome::Pending) || !value.obligations.is_empty() {
                vec![RetainedObligation {
                    stage: CandidateState::GuardRejected,
                    source: source as *const Value as usize,
                    scope,
                    environment: frame.environment,
                }]
            } else {
                Vec::new()
            };
        self.sync_retained_set_metrics();
        Ok(RetainedStage {
            execution_complete: value.execution_complete,
            state: if outcome == Some(RetainedOutcome::Pending) {
                CandidateState::Pending
            } else {
                CandidateState::GuardRejected
            },
            outcome,
            evidence: self.uses.closed(),
            canonical_cause: Some(value.facets[0]),
            failure,
            failure_at_callsite: false,
            contextual_failure: !value.reusable,
            obligations,
        })
    }
}
