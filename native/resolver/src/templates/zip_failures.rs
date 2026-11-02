//! Zip contradictions retain every participant. Runtime causes and canonical
//! recipes are distinct; forwarding adds a shared projection, not a fact copy.
use super::guard_projection::ProjectionCaller;
use super::guard_proofs::RecipeId;
use super::reference_uses::{FailureCause, UseFailure};
use super::uses::{EvidenceId, Token};
use super::*;
use crate::intern::{Map, map};
use std::rc::Rc;

mod required;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct ZipUseId(usize);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct ZipRecipeId(usize);

#[derive(Clone)]
enum ZipUse {
    Facts(Rc<[(usize, EvidenceId)]>),
    Required(Rc<[UseFailure; 2]>),
    Projected {
        recipe: ZipRecipeId,
        caller: ProjectionCaller,
    },
}
#[derive(Clone)]
enum ZipRecipe {
    Facts(Rc<[(usize, RecipeId)]>),
    Required(Rc<[CheckRecipe; 2]>),
    Rebased {
        source: ZipRecipeId,
        caller: ProjectionCaller,
        seed: u32,
    },
}
#[derive(Clone)]
struct CheckRecipe {
    diagnostic: crate::declarations::model::Diagnostic,
    cause: CheckCause,
}
#[derive(Clone, Copy)]
enum CheckCause {
    Ordinary(RecipeId),
    Zip(ZipRecipeId),
}

#[derive(Default)]
pub(super) struct ZipFailures {
    uses: Vec<ZipUse>,
    recipes: Vec<ZipRecipe>,
    facts: Map<(ZipUseId, usize), (usize, EvidenceId)>,
    proofs: Map<(ZipRecipeId, usize), (usize, RecipeId)>,
    lengths: Vec<usize>,
    recipe_lengths: Vec<usize>,
    required_uses: Map<ZipUseId, Option<Rc<[UseFailure; 2]>>>,
    required_recipes: Map<ZipRecipeId, Option<Rc<[CheckRecipe; 2]>>>,
}

impl Session<'_> {
    pub(super) fn zip_failure(&mut self, facts: Vec<(usize, EvidenceId)>) -> FailureCause {
        self.uses.evidence_steps += facts.len() as u64 + 1;
        let id = ZipUseId(self.zip_failures.uses.len());
        self.zip_failures.lengths.push(facts.len());
        self.zip_failures.uses.push(ZipUse::Facts(facts.into()));
        FailureCause::Zip(id)
    }

    pub(super) fn abstract_zip_failure(
        &mut self,
        source: ZipUseId,
        seed: u32,
    ) -> Result<ZipRecipeId> {
        self.abstract_zip_failure_at(source, seed, 0)
    }

    fn abstract_zip_failure_at(
        &mut self,
        source: ZipUseId,
        seed: u32,
        depth: usize,
    ) -> Result<ZipRecipeId> {
        self.store.frame(depth)?;
        let length = self.zip_failures.lengths[source.0];
        self.uses.evidence_steps += 1;
        let node = match self.zip_failures.uses[source.0].clone() {
            ZipUse::Facts(facts) => {
                let markers = std::mem::take(&mut self.guard_proofs.seeds[seed as usize].markers);
                let mut memo = map();
                let mut recipes = Vec::with_capacity(facts.len());
                let result = (|| {
                    for &(length, evidence) in facts.iter() {
                        self.uses.evidence_steps += 1;
                        let recipe = self.abstract_guard_proof(evidence, &markers, &mut memo, 0)?;
                        recipes.push((length, recipe));
                    }
                    Ok(())
                })();
                self.guard_proofs.seeds[seed as usize].markers = markers;
                result?;
                ZipRecipe::Facts(recipes.into())
            }
            ZipUse::Required(checks) => ZipRecipe::Required(Rc::new([
                self.abstract_check(&checks[0], seed, depth + 1)?,
                self.abstract_check(&checks[1], seed, depth + 1)?,
            ])),
            ZipUse::Projected { recipe, caller } => ZipRecipe::Rebased {
                source: recipe,
                caller,
                seed,
            },
        };
        let id = ZipRecipeId(self.zip_failures.recipes.len());
        self.zip_failures.recipes.push(node);
        self.zip_failures.recipe_lengths.push(length);
        Ok(id)
    }

    pub(super) fn project_zip_failure(
        &mut self,
        recipe: ZipRecipeId,
        caller: ProjectionCaller,
    ) -> FailureCause {
        let id = ZipUseId(self.zip_failures.uses.len());
        self.uses.evidence_steps += 1;
        self.zip_failures
            .lengths
            .push(self.zip_failures.recipe_lengths[recipe.0]);
        self.zip_failures
            .uses
            .push(ZipUse::Projected { recipe, caller });
        FailureCause::Zip(id)
    }

    fn zip_recipe_fact(
        &mut self,
        id: ZipRecipeId,
        index: usize,
        depth: usize,
    ) -> Result<(usize, RecipeId)> {
        self.store.frame(depth)?;
        self.uses.evidence_steps += 1;
        if let Some(&fact) = self.zip_failures.proofs.get(&(id, index)) {
            return Ok(fact);
        }
        let node = self.zip_failures.recipes[id.0].clone();
        match node {
            ZipRecipe::Facts(facts) => Ok(facts[index]),
            ZipRecipe::Required(_) => Err(Failure::new(
                "E_INTERNAL",
                "mandatory checks are not one zip's facts",
            )),
            ZipRecipe::Rebased {
                source,
                caller,
                seed,
            } => {
                let (length, inner) = self.zip_recipe_fact(source, index, depth + 1)?;
                let evidence =
                    self.instantiate_guard_proof(inner, caller, &mut map(), depth + 1)?;
                let markers = std::mem::take(&mut self.guard_proofs.seeds[seed as usize].markers);
                let result = self.abstract_guard_proof(evidence, &markers, &mut map(), depth + 1);
                self.guard_proofs.seeds[seed as usize].markers = markers;
                let recipe = result?;
                self.zip_failures
                    .proofs
                    .insert((id, index), (length, recipe));
                Ok((length, recipe))
            }
        }
    }

    fn zip_fact(
        &mut self,
        id: ZipUseId,
        index: usize,
        depth: usize,
    ) -> Result<(usize, EvidenceId)> {
        self.store.frame(depth)?;
        self.uses.evidence_steps += 1;
        if let Some(&fact) = self.zip_failures.facts.get(&(id, index)) {
            return Ok(fact);
        }
        match self.zip_failures.uses[id.0].clone() {
            ZipUse::Facts(facts) => Ok(facts[index]),
            ZipUse::Required(_) => Err(Failure::new(
                "E_INTERNAL",
                "mandatory checks are not one zip's facts",
            )),
            ZipUse::Projected { recipe, caller } => {
                let (length, proof) = self.zip_recipe_fact(recipe, index, depth + 1)?;
                let evidence =
                    self.instantiate_guard_proof(proof, caller, &mut map(), depth + 1)?;
                self.zip_failures
                    .facts
                    .insert((id, index), (length, evidence));
                Ok((length, evidence))
            }
        }
    }

    /// An owning caller can reject only if the fixed participants agree. Keep
    /// all eligible shape evidence for the existing rejection certificate.
    pub(super) fn failure_evidence(
        &mut self,
        cause: FailureCause,
        token: Token,
    ) -> Result<EvidenceId> {
        self.failure_evidence_at(cause, token, 0)
    }

    fn failure_evidence_at(
        &mut self,
        cause: FailureCause,
        token: Token,
        depth: usize,
    ) -> Result<EvidenceId> {
        match cause {
            FailureCause::Ordinary(evidence) => Ok(evidence),
            FailureCause::Zip(id) => {
                self.store.frame(depth)?;
                self.uses.evidence_steps += 1;
                if let Some(checks) = self.required_use_checks(id, depth + 1)? {
                    let mut evidence = self.uses.closed();
                    for check in checks.iter() {
                        if !rules::permits_rejection(check.diagnostic.code) {
                            return Ok(self.uses.closed());
                        }
                        let proof = self.failure_evidence_at(check.cause, token, depth + 1)?;
                        if !self.uses.contains(proof, token, &mut self.store)? {
                            return Ok(self.uses.closed());
                        }
                        evidence = self.uses.join(evidence, proof);
                    }
                    return Ok(evidence);
                }
                let basis = self
                    .guard_proofs
                    .context_seeds
                    .get(&token)
                    .map(|&seed| self.guard_proofs.seeds[seed as usize].token)
                    .unwrap_or(token);
                let mut fixed = None;
                let mut eligible = self.uses.closed();
                for index in 0..self.zip_failures.lengths[id.0] {
                    let (length, proof) = self.zip_fact(id, index, 0)?;
                    if self.uses.contains(proof, basis, &mut self.store)? {
                        eligible = self.uses.join(eligible, proof);
                    } else if let Some(prior) = fixed {
                        if prior != length {
                            return Ok(self.uses.closed());
                        }
                    } else {
                        fixed = Some(length);
                    }
                }
                if eligible != self.uses.closed() && basis != token {
                    let permission = self.uses.token(token);
                    eligible = self.uses.join(eligible, permission);
                }
                Ok(eligible)
            }
        }
    }

    pub(super) fn failure_can_reject_current(
        &mut self,
        code: &'static str,
        cause: FailureCause,
    ) -> Result<bool> {
        let Some(token) = self.substitution.current() else {
            return Ok(false);
        };
        self.failure_can_reject(code, cause, token)
    }

    pub(super) fn failure_can_reject(
        &mut self,
        code: &'static str,
        cause: FailureCause,
        token: Token,
    ) -> Result<bool> {
        if !rules::permits_rejection(code) {
            return Ok(false);
        }
        let evidence = self.failure_evidence(cause, token)?;
        self.uses.contains(evidence, token, &mut self.store)
    }
}

#[cfg(test)]
mod tests {
    include!("zip_failures/tests.rs");
}
