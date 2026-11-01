//! Condition outcomes and their causes share the same per-instance proof recipe.
//! Both true and false results substitute the current caller's input-use facets.
use super::guard_projection::{ProjectionCaller, ProjectionSeed};
use super::reference_uses::{UseContext, UseFailure};
use super::resolve::Memo;
use super::uses::EvidenceId;
use super::*;
use crate::declarations::model::ScopeId;
use crate::intern::map;
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub(super) fn condition_proof_use(
        &mut self,
        expression: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        depth: usize,
    ) -> std::result::Result<(Option<bool>, EvidenceId), UseFailure> {
        if !self.registered || !self.guard_projection_environment_eligible(environment, 0) {
            return self.evaluated_condition_use(
                expression,
                scope,
                environment,
                context,
                depth + 1,
            );
        }
        let closed = self.uses.closed();
        let key = (expression as *const Value as usize, scope, environment);
        let (outcome, recipe) = match self.guard_proofs.condition_proofs.get(&key) {
            Some(Memo::Done(result)) => *result,
            Some(Memo::Busy) => {
                return Err(UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new("E_ALIAS_CYCLE", "cyclic condition proof"),
                        at,
                        scope,
                    ),
                    evidence: closed,
                });
            }
            None => {
                // Counted at the uncached evaluation only; cache hits are not
                // transitions (the uncacheable branch above counts through
                // `evaluated_condition_use`).
                self.legacy_route("use-condition-proof", at, scope)
                    .map_err(|diagnostic| UseFailure {
                        diagnostic,
                        evidence: self.uses.closed(),
                    })?;
                self.guard_proofs.condition_proofs.insert(key, Memo::Busy);
                let (boundary, token) = self.substitution.interface();
                let site = self.use_site(at, scope);
                let seed = self.guard_proofs.seeds.len() as u32;
                self.guard_proofs
                    .seeds
                    .push(ProjectionSeed::new(token, site));
                let use_environment = self.guard_projection_environment(environment, None, seed);
                let result = self.evaluated_condition_use(
                    expression,
                    scope,
                    environment,
                    UseContext {
                        token,
                        environment: use_environment,
                    },
                    depth + 1,
                );
                self.substitution.leave(boundary);
                let markers = self.guard_proofs.seeds[seed as usize].markers.clone();
                let result = result.and_then(|(outcome, proof)| {
                    let recipe = self
                        .abstract_guard_proof(proof, &markers, &mut map(), depth + 1)
                        .map_err(|failure| UseFailure {
                            diagnostic: self.diagnostic(failure, at, scope),
                            evidence: closed,
                        })?;
                    Ok((outcome, recipe))
                });
                match result {
                    Ok(result) => {
                        self.guard_proofs
                            .condition_proofs
                            .insert(key, Memo::Done(result));
                        result
                    }
                    Err(error) => {
                        self.guard_proofs.condition_proofs.remove(&key);
                        let recipe = self
                            .abstract_guard_proof(error.evidence, &markers, &mut map(), depth + 1)
                            .map_err(|failure| UseFailure {
                                diagnostic: self.diagnostic(failure, at, scope),
                                evidence: closed,
                            })?;
                        let caller = ProjectionCaller {
                            context,
                            semantic: environment,
                            site,
                        };
                        let evidence = self
                            .instantiate_guard_proof(recipe, caller, &mut map(), depth + 1)
                            .map_err(|failure| UseFailure {
                                diagnostic: self.diagnostic(failure, at, scope),
                                evidence: closed,
                            })?;
                        return Err(UseFailure { evidence, ..error });
                    }
                }
            }
        };
        let site = self.use_site(at, scope);
        let caller = ProjectionCaller {
            context,
            semantic: environment,
            site,
        };
        let proof = self
            .instantiate_guard_proof(recipe, caller, &mut map(), depth + 1)
            .map_err(|failure| UseFailure {
                diagnostic: self.diagnostic(failure, at, scope),
                evidence: closed,
            })?;
        Ok((outcome, proof))
    }
}
