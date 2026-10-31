//! Selected patterns project original uses, including shared pack tails.
//! Semantic deduction remains the authority; these recipes record its causes.
use super::capture_patterns::CapturePatternState;
use super::guard_projection::{InputPath, ProjectionCaller};
use super::guard_proofs::Facet;
use super::reference_uses::{UseContext, UseFailure};
use super::uses::EvidenceId;
use super::*;
use crate::declarations::model::{Entity, Id, ScopeId, SymbolId};
use crate::intern::map;
use garns_syntax::Value;

#[derive(Clone)]
pub(super) struct CaptureRecipe {
    captures: Vec<(SymbolId, u32)>,
    causes: Vec<(u32, Facet)>,
    candidate: SymbolId,
    matched: bool,
}

impl<'a> Session<'a> {
    fn capture_recipe(
        &mut self,
        term: TermId,
        primary: SymbolId,
        selected: SymbolId,
        depth: usize,
    ) -> Result<CaptureRecipe> {
        self.store.frame(depth)?;
        let registry = self
            .registries
            .get(&primary)
            .ok_or_else(|| Failure::new("E_INTERNAL", "selected body lost its registry"))?;
        if registry.candidates().len() != 1 {
            return Err(Failure::new(
                "E_CONSTANT_UNSUPPORTED",
                "multiple selected candidates need selection-use recipes",
            ));
        }
        let candidate = registry.candidates()[0];
        let candidate_symbol = SymbolId::from_index(candidate.id as usize);
        let Term::Application {
            family, arguments, ..
        } = *self.store.term(term)
        else {
            return Err(Failure::new(
                "E_INTERNAL",
                "selected body lost its application",
            ));
        };
        let Term::Family { signature, .. } = *self.store.term(family) else {
            return Err(Failure::new(
                "E_INTERNAL",
                "selected body lost its signature",
            ));
        };
        let Term::Pack(patterns) = *self.store.term(candidate.pattern) else {
            return Err(Failure::new(
                "E_INTERNAL",
                "selected body lost its argument pattern",
            ));
        };
        let formals = self.store.signature_of(signature).formals.clone();
        let mut state = CapturePatternState::default();
        let mut matched = true;
        for (index, formal) in formals.iter().enumerate() {
            let path = self
                .guard_proofs
                .paths
                .intern(InputPath::Root(formal.symbol))
                .0;
            matched = self.capture_pattern_use(
                self.store.element(patterns, index).unwrap(),
                self.store.element(arguments, index).unwrap(),
                path,
                &mut state,
                depth + 1,
            )?;
            if !matched {
                break;
            }
        }
        let mut captures = state.captures;
        let causes = state.causes;
        if !matched && selected != primary {
            return Err(Failure::new(
                "E_CONSTANT_UNSUPPORTED",
                "selected admission decisions need complete use recipes",
            ));
        }
        if !matched {
            captures.clear();
        }
        let mut captures = captures.into_iter().collect::<Vec<_>>();
        captures.sort_unstable_by_key(|&(symbol, _)| symbol);
        Ok(CaptureRecipe {
            captures,
            causes,
            candidate: candidate_symbol,
            matched,
        })
    }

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
        let closed = self.uses.closed();
        let recipe = if let Some(recipe) = self.capture_recipes.get(&term) {
            recipe.clone()
        } else {
            let recipe = self
                .capture_recipe(term, primary, selected, depth + 1)
                .map_err(|failure| UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence: closed,
                })?;
            self.capture_recipes.insert(term, recipe.clone());
            recipe
        };
        let site = self.use_site(at, scope);
        let caller = ProjectionCaller {
            context,
            semantic: environment,
            site,
        };
        let mut bindings = map();
        for (symbol, path) in recipe.captures {
            let argument = self
                .guard_projected_input(path, caller, depth + 1)
                .map_err(|failure| UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence: closed,
                })?;
            bindings.insert(symbol, argument);
        }
        let mut evidence = closed;
        for (path, facet) in recipe.causes {
            let argument = self
                .guard_projected_input(path, caller, depth + 1)
                .map_err(|failure| UseFailure {
                    diagnostic: self.diagnostic(failure, at, scope),
                    evidence: closed,
                })?;
            let argument = self.uses.get(argument);
            let cause = match facet {
                Facet::Kind => argument.kind_evidence,
                Facet::Shape => argument.shape_evidence,
                _ => argument.evidence,
            };
            evidence = self.uses.join(evidence, cause);
        }
        if !recipe.matched {
            return Ok((context, evidence));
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
                || (selected != primary && !self.evaluated_guard_only(expression))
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
            if outcome == Some(false) && selected == primary {
                return Ok((caller.context, proof));
            }
            if outcome != Some(true) || selected == primary {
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
        } else if selected == primary {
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
