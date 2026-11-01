//! Causal arguments use the ordinary source binder and application constructor.
//! Their bindings are a separate persistent environment of use IDs.
use super::reference_uses::{UseContext, UseFailure};
use super::uses::{ArgumentUse, UseId};
use super::*;
use crate::declarations::kinds::Kind;
use crate::declarations::model::ScopeId;
use crate::declarations::references::spine;
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub(super) fn form_actual_use(
        &mut self,
        node: &'a Value,
        slot: Option<&Slot>,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        if self.source_active {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_SCHEDULER_UNSUPPORTED",
                        "causal argument dependency is not migrated",
                    ),
                    node,
                    scope,
                ),
                evidence: self.uses.closed(),
            });
        }
        self.legacy_route("use-argument", node, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: self.uses.closed(),
            })?;
        let closed = self.uses.closed();
        let expected = match slot {
            Some(Slot::Fixed {
                domain,
                constraint: Some(ty),
                ..
            }) if *domain == Domain::only(Category::Value) => self.constant_type(*ty),
            _ => None,
        };
        let reference = spine(self.core.grammar(), node).map_err(|error| UseFailure {
            diagnostic: self.diagnostic(Failure::new("E_INTERNAL", error.message), error.at, scope),
            evidence: closed,
        })?;
        let mut argument = if reference
            .as_ref()
            .is_some_and(|view| view.name.is_some() || !view.steps.is_empty())
        {
            self.reference_use(node, scope, environment, context, depth + 1)?
        } else {
            self.constant_use(node, scope, environment, context, expected, depth + 1)?
        };
        let value = self.uses.get(argument);
        let term = self.store.unalias(value.term);
        let source = argument;
        argument = self.uses.derived(ArgumentUse { term, ..value });
        // Only the term is unaliased; every projection step unaliases its parent
        // term, so this copy projects exactly as its source does.
        self.uses.record_base(argument, source);
        if matches!(
            self.store.term(term),
            Term::Pack(_) | Term::DependentPack(_)
        ) {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new("E_PACK_UNEXPANDED", "a pack name must be expanded"),
                    node,
                    scope,
                ),
                evidence: closed,
            });
        }
        if matches!(slot, Some(Slot::Fixed { domain, .. }) if domain.accepts(Category::Module))
            && let Term::Family { signature, .. } = self.store.term(term)
            && self
                .store
                .signature_of(*signature)
                .formals
                .iter()
                .all(|formal| {
                    matches!(
                        formal.slot,
                        Slot::Pack
                            | Slot::Fixed {
                                default: Some(_),
                                ..
                            }
                    )
                })
        {
            argument =
                self.bracket_use(argument, &[], environment, context, node, scope, depth + 1)?;
        }
        Ok(argument)
    }

    pub(super) fn bracket_use(
        &mut self,
        receiver: UseId,
        arguments: &[&'a Value],
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();
        self.budget(depth, at, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: closed,
            })?;
        let receiver = self.uses.get(receiver);
        let mut family = self.store.unalias(receiver.term);
        if let Term::PackBuiltin(builtin) = *self.store.term(family) {
            return self.pack_builtin_use(
                builtin,
                arguments,
                environment,
                context,
                at,
                scope,
                depth + 1,
            );
        }
        if matches!(self.store.term(family), Term::FamilyView { .. }) {
            return self.family_view_source_use(
                receiver,
                arguments,
                environment,
                context,
                at,
                scope,
                depth + 1,
            );
        }
        if matches!(
            self.store.term(family),
            Term::Constant { .. } | Term::PendingValue { .. } | Term::PendingIndex { .. }
        ) || matches!(self.store.term(family), Term::Variable { domain, .. } if *domain == Domain::only(Category::Value))
        {
            return self.index_use(
                receiver,
                arguments,
                environment,
                context,
                at,
                scope,
                depth + 1,
            );
        }
        if let Term::Nominal { symbol, category } = *self.store.term(family)
            && category != Category::Value
            && category != Category::Component
        {
            let signature = self
                .signature_for(symbol, environment, at, scope, depth + 1)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?;
            family = self.store.intern(Term::Family {
                symbol,
                environment,
                signature,
            });
        } else if let Term::Bound {
            symbol,
            environment: outer,
            category,
        } = *self.store.term(family)
            && category != Category::Value
            && category != Category::Component
        {
            let signature = self
                .signature_for(symbol, outer, at, scope, depth + 1)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?;
            family = self.store.intern(Term::Family {
                symbol,
                environment: outer,
                signature,
            });
        }
        let Term::Family {
            symbol,
            environment: outer,
            signature,
        } = *self.store.term(family)
        else {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "application requires a supported formed family",
                    ),
                    at,
                    scope,
                ),
                evidence: closed,
            });
        };
        let outer_context = UseContext {
            environment: receiver.environment,
            ..context
        };
        let (binding, bound_context, supplied) = self.bind_source_use(
            signature,
            arguments,
            environment,
            outer,
            context,
            outer_context,
            at,
            scope,
            depth,
        )?;
        self.complete_application_use(
            receiver,
            family,
            symbol,
            outer,
            binding,
            bound_context,
            supplied,
            at,
            scope,
            depth,
        )
    }

    pub(super) fn complete_application_use(
        &mut self,
        receiver: ArgumentUse,
        family: TermId,
        symbol: crate::declarations::model::SymbolId,
        outer: EnvironmentId,
        binding: Binding,
        bound_context: UseContext,
        supplied: super::uses::UsePackId,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        if self.source_active {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_SCHEDULER_UNSUPPORTED",
                        "causal application completion is not migrated",
                    ),
                    at,
                    scope,
                ),
                evidence: self.uses.closed(),
            });
        }
        self.legacy_route("use-application", at, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: self.uses.closed(),
            })?;
        let closed = self.uses.closed();
        let Binding::Bound {
            arguments,
            environment: local,
        } = binding
        else {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "pending causal applications need captured argument uses",
                    ),
                    at,
                    scope,
                ),
                evidence: closed,
            });
        };
        // An input closed in every facet carries no token that a selection could borrow.
        let closed_in_every_facet = |argument: &ArgumentUse| {
            rules::ALL_FACETS
                .iter()
                .all(|facet| facet.project(argument) == closed)
        };
        let mut evidence = receiver.evidence;
        let mut closed_inputs = closed_in_every_facet(&receiver);
        for index in 0..self.uses.len(supplied) {
            let argument = self.use_element(supplied, index).unwrap();
            let argument = self.uses.get(argument);
            evidence = self.uses.join(evidence, argument.evidence);
            closed_inputs = closed_inputs && closed_in_every_facet(&argument);
        }
        let (term, selected, bound) = self
            .instantiate_application(family, symbol, outer, arguments, local, at, scope)
            .map_err(|diagnostic| {
                let bound = self.store.owned_environment(
                    outer,
                    symbol,
                    self.store.bindings(local).to_vec(),
                );
                if let Some(failure) = self.retained_application_failure_use(
                    family,
                    symbol,
                    arguments,
                    bound,
                    bound_context,
                    diagnostic.clone(),
                    at,
                    scope,
                    depth + 1,
                ) {
                    return failure;
                }
                self.primary_guard_failure_use(
                    diagnostic,
                    symbol,
                    bound,
                    bound_context,
                    at,
                    depth + 1,
                )
            })?;
        let site = self.use_site(at, scope);
        if matches!(self.store.term(term), Term::PendingApplication { .. }) {
            return Ok(self.uses.derived(ArgumentUse {
                term,
                site,
                evidence,
                kind_evidence: receiver.kind_evidence,
                type_evidence: receiver.type_evidence,
                validity_evidence: evidence,
                member_evidence: evidence,
                shape_evidence: evidence,
                environment: bound_context.environment,
                pack: None,
                family: None,
                target: None,
            }));
        }
        // Project the authoritative selection record for both primary fallback and
        // specialization success. No candidate is matched again to explain the choice.
        // The closed-input shortcut remains valid: no facet can carry a caller token.
        let candidates = self
            .registries
            .get(&symbol)
            .map_or(0, |registry| registry.candidates().len());
        let recipe = selected != symbol || candidates == 1 || (candidates > 1 && !closed_inputs);
        let (bound_context, member_evidence) = if recipe {
            let (context, selection) = self.selected_context_use(
                term,
                symbol,
                selected,
                bound,
                bound_context,
                at,
                scope,
                depth + 1,
            )?;
            (context, self.uses.join(receiver.member_evidence, selection))
        } else {
            (bound_context, receiver.member_evidence)
        };
        let constructor = self.uses.derived(receiver);
        let constructor = self.uses.link(constructor);
        match self.core.symbol(symbol).kind() {
            Kind::NameAlias => {
                let result =
                    self.alias_use(selected, bound, bound_context, at, scope, depth + 1)?;
                let result = self.uses.decorate_argument(result, member_evidence);
                let result = self.uses.get(result);
                // A transparent alias's result depends on the operands it uses;
                // unused arguments cannot cause an otherwise closed failure.
                Ok(self.uses.derived(ArgumentUse { site, ..result }))
            }
            Kind::Type | Kind::Concept => {
                // A reached definition's ordinary body is a hard-error boundary.
                let boundary = self.substitution.body();
                let result = if self.core.symbol(symbol).kind() == Kind::Type {
                    self.alias(selected, bound, at, scope, depth + 1)
                        .map(|target| self.declared_type(term, target, selected))
                } else {
                    self.concept_value(selected, bound, Some(term), at, scope, depth + 1)
                };
                self.substitution.leave(boundary);
                let term = result.map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?;
                let argument = ArgumentUse {
                    term,
                    site,
                    evidence,
                    kind_evidence: receiver.kind_evidence,
                    type_evidence: receiver.kind_evidence,
                    validity_evidence: evidence,
                    member_evidence,
                    shape_evidence: evidence,
                    environment: bound_context.environment,
                    pack: None,
                    family: Some(constructor),
                    target: None,
                };
                if let Term::Declared { transparent, .. } = *self.store.term(term) {
                    self.declared_type_target_use(
                        argument,
                        selected,
                        bound,
                        bound_context,
                        transparent,
                        at,
                        scope,
                        depth + 1,
                    )
                } else {
                    Ok(self.uses.derived(argument))
                }
            }
            _ => Ok(self.uses.derived(ArgumentUse {
                term,
                site,
                evidence,
                kind_evidence: receiver.kind_evidence,
                type_evidence: receiver.kind_evidence,
                validity_evidence: evidence,
                member_evidence,
                shape_evidence: evidence,
                environment: bound_context.environment,
                pack: None,
                family: Some(constructor),
                target: None,
            })),
        }
    }
}
