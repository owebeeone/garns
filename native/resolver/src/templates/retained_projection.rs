//! Project completed scalar selection records into one caller's use context.
//! No default, admission, replay or guard is evaluated on this path.
use super::capture_uses::SelectionOutcome;
use super::guard_projection::ProjectionCaller;
use super::guard_proofs::RecipeId;
use super::reference_uses::{UseContext, UseFailure};
use super::retained_selection::SelectionFailureCause;
use super::uses::{ArgumentUse, EvidenceId};
use super::*;
use crate::declarations::model::{Entity, ScopeId, SymbolId};
use crate::intern::map;
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub(super) fn retained_application_failure_use(
        &mut self,
        family: TermId,
        primary: SymbolId,
        arguments: PackId,
        environment: EnvironmentId,
        context: UseContext,
        diagnostic: crate::declarations::model::Diagnostic,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Option<UseFailure> {
        let category = super::resolve::category(self.core.symbol(primary).kind())?;
        let term = self.store.intern(Term::Application {
            family,
            arguments,
            category,
        });
        let recipe = self.retained_failure_recipe(term)?;
        let closed = self.uses.closed();
        let site = self.use_site(at, scope);
        let caller = ProjectionCaller {
            context,
            semantic: environment,
            site,
        };
        let mut memo = map();
        self.store.counters.selection_projections += 1;
        let evidence = match self.instantiate_guard_proof(recipe, caller, &mut memo, depth + 1) {
            Ok(proof) => proof,
            Err(failure) => {
                return Some(UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence: closed,
                });
            }
        };
        Some(UseFailure {
            diagnostic,
            evidence,
        })
    }

    /// Failure witnesses are properties of the completed semantic application.
    /// Join their shared recipes once; only projection depends on the caller.
    pub(super) fn retained_failure_recipe(&mut self, term: TermId) -> Option<RecipeId> {
        let completed = self.retained_selections.get(&term)?.clone();
        if let Some(&recipe) = self.retained_failure_proofs.get(&term) {
            return Some(recipe);
        }
        let mut recipe = self.guard_proofs.closed_recipe();
        // The producer records which operation failed. A true family entry never
        // becomes a witness for a later independent local/candidate failure.
        match completed.failure_cause {
            SelectionFailureCause::Closed => {}
            SelectionFailureCause::EntryRequirement => {
                self.store.counters.retained_failure_recipe_visits += 1;
                if let Some(cause) = completed.entry.cause {
                    recipe = cause;
                }
            }
            SelectionFailureCause::PrimaryRequirement => {
                self.store.counters.retained_failure_recipe_visits += 1;
                if let Some(cause) = completed.fallback.cause {
                    recipe = cause;
                }
            }
            SelectionFailureCause::Candidate(symbol) => {
                for candidate in &completed.candidates {
                    self.store.counters.retained_failure_recipe_visits += 1;
                    if candidate.candidate == symbol {
                        recipe = candidate.cause;
                        break;
                    }
                }
            }
            SelectionFailureCause::Exhaustion | SelectionFailureCause::ExhaustionPlusPrimary => {
                for candidate in &completed.candidates {
                    self.store.counters.retained_failure_recipe_visits += 1;
                    recipe = self.guard_proofs.join(recipe, candidate.cause);
                }
                if completed.failure_cause == SelectionFailureCause::ExhaustionPlusPrimary {
                    self.store.counters.retained_failure_recipe_visits += 1;
                    if let Some(cause) = completed.fallback.cause {
                        recipe = self.guard_proofs.join(recipe, cause);
                    }
                }
            }
        }
        self.retained_failure_proofs.insert(term, recipe);
        self.sync_retained_set_metrics();
        Some(recipe)
    }

    pub(super) fn retained_selection_pending(&self, term: TermId) -> bool {
        self.retained_selection_reusable(term)
            && self
                .selection_decisions
                .get(&term)
                .is_some_and(|record| matches!(record.outcome, SelectionOutcome::Pending))
    }

    pub(super) fn retained_context_use(
        &mut self,
        term: TermId,
        selected: SymbolId,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<(UseContext, EvidenceId), UseFailure> {
        let completed = self.retained_selections[&term].clone();
        let choice = self.selection_decisions[&term].clone();
        let site = self.use_site(at, scope);
        let caller = ProjectionCaller {
            context,
            semantic: environment,
            site,
        };
        let closed = self.uses.closed();
        let mut memo = map();
        let mut evidence = closed;
        let mut bindings = Vec::new();
        for (candidate, record) in completed.candidates.iter().zip(&choice.candidates) {
            if !record.needed_for_choice {
                continue;
            }
            self.store.counters.selection_projections += 1;
            let proof = self
                .instantiate_guard_proof(candidate.cause, caller, &mut memo, depth + 1)
                .map_err(|failure| UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence: closed,
                })?;
            evidence = self.uses.join(evidence, proof);
            if candidate.candidate != selected {
                continue;
            }
            for &(symbol, path) in &candidate.matching.captures {
                self.store.counters.selection_projections += 1;
                let argument = self
                    .guard_projected_input(path, caller, depth + 1)
                    .map_err(|failure| UseFailure {
                        diagnostic: self.diagnostic(failure, at, scope),
                        evidence: closed,
                    })?;
                bindings.push((symbol, argument));
            }
            for default in &candidate.defaults {
                let mut facets = [closed; 6];
                for (facet, recipe) in facets.iter_mut().zip(default.facets) {
                    self.store.counters.selection_projections += 1;
                    *facet = self
                        .instantiate_guard_proof(recipe, caller, &mut memo, depth + 1)
                        .map_err(|failure| UseFailure {
                            diagnostic: self.diagnostic(failure, at, scope),
                            evidence: closed,
                        })?;
                }
                let Entity::Formal(formal) = &self.core.symbol(default.symbol).entity else {
                    unreachable!()
                };
                let source = formal
                    .default
                    .expect("retained default has its declaration");
                let site = self.use_site(source, formal.constraint_scope);
                let argument = self.uses.derived(ArgumentUse {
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
        }
        let environment = self.uses.extend_environment(context.environment, bindings);
        Ok((
            UseContext {
                environment,
                ..context
            },
            evidence,
        ))
    }
}
