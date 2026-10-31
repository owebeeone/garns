//! Family-formal defaults complete before the supplied family's own defaults.
//! Both passes consume the same formed scalar and captured use inputs.
use super::expansion_uses::ExpansionUse;
use super::reference_uses::{UseContext, UseFailure};
use super::uses::{ArgumentUse, UseId, UsePackId};
use super::*;
use crate::declarations::model::ScopeId;
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub(super) fn family_view_source_use(
        &mut self,
        receiver: ArgumentUse,
        arguments: &[&'a Value],
        caller: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let Term::FamilyView {
            family,
            formal,
            signature,
            environment: contract,
        } = *self.store.term(self.store.unalias(receiver.term))
        else {
            unreachable!()
        };
        let contract_context = UseContext {
            environment: receiver.environment,
            ..context
        };
        let (completed, _, arguments) = self.bind_source_use(
            signature,
            arguments,
            caller,
            contract,
            context,
            contract_context,
            at,
            scope,
            depth + 1,
        )?;
        let supplied = self
            .use_binding(receiver.environment, formal)
            .map(|argument| self.uses.get(argument))
            .unwrap_or(ArgumentUse {
                term: family,
                ..receiver
            });
        let actuals = self.flatten_completed_uses(signature, &completed, arguments, at, scope)?;
        let result =
            self.apply_formed_family_use(supplied, actuals, context, at, scope, depth + 1)?;
        let term = self.uses.get(result).term;
        self.check_family_result(formal, contract, &completed, term, at, scope, depth + 1)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: self.uses.closed(),
            })?;
        Ok(result)
    }

    fn flatten_completed_uses(
        &mut self,
        signature: SignatureId,
        completed: &Binding,
        arguments: UsePackId,
        at: &'a Value,
        scope: ScopeId,
    ) -> std::result::Result<ExpansionUse, UseFailure> {
        let closed = self.uses.closed();
        let Binding::Bound {
            arguments: terms, ..
        } = *completed
        else {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "pending family completion needs symbolic use packs",
                    ),
                    at,
                    scope,
                ),
                evidence: closed,
            });
        };
        let signature = self.store.signature_of(signature).clone();
        if signature.formals.len() == 1 && signature.formals[0].slot == Slot::Pack {
            let argument = self.use_element(arguments, 0).unwrap();
            let argument = self.uses.get(argument);
            let Term::Pack(terms) = *self.store.term(argument.term) else {
                unreachable!()
            };
            return Ok(ExpansionUse {
                terms,
                uses: argument.pack.expect("completed captured uses"),
                shape: argument.shape_evidence,
            });
        }
        let mut flat_terms = Vec::new();
        let mut flat_uses = Vec::new();
        let mut shape = closed;
        for (index, formal) in signature.formals.iter().enumerate() {
            let argument = self.use_element(arguments, index).unwrap();
            let value = self.uses.get(argument);
            if formal.slot == Slot::Pack {
                let Term::Pack(pack) = *self.store.term(value.term) else {
                    unreachable!()
                };
                let uses = value.pack.expect("completed captured uses");
                flat_terms.extend(self.store.elements(pack));
                for index in 0..self.uses.len(uses) {
                    flat_uses.push(self.use_element(uses, index).unwrap());
                }
                shape = self.uses.join(shape, value.shape_evidence);
            } else {
                flat_terms.push(self.store.element(terms, index).unwrap());
                flat_uses.push(argument);
            }
        }
        Ok(ExpansionUse {
            terms: self.store.pack(flat_terms),
            uses: self.uses.pack(flat_uses),
            shape,
        })
    }

    fn apply_formed_family_use(
        &mut self,
        receiver: ArgumentUse,
        actuals: ExpansionUse,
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
        let family = self.store.unalias(receiver.term);
        let outer_context = UseContext {
            environment: receiver.environment,
            ..context
        };
        if let Term::FamilyView {
            family,
            formal,
            signature,
            environment: contract,
        } = *self.store.term(family)
        {
            let (completed, _, arguments) = self.bind_formed_source_use(
                signature,
                actuals,
                contract,
                outer_context,
                at,
                scope,
                depth + 1,
            )?;
            let supplied = self
                .use_binding(receiver.environment, formal)
                .map(|argument| self.uses.get(argument))
                .unwrap_or(ArgumentUse {
                    term: family,
                    ..receiver
                });
            let actuals =
                self.flatten_completed_uses(signature, &completed, arguments, at, scope)?;
            let result =
                self.apply_formed_family_use(supplied, actuals, context, at, scope, depth + 1)?;
            self.check_family_result(
                formal,
                contract,
                &completed,
                self.uses.get(result).term,
                at,
                scope,
                depth + 1,
            )
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: closed,
            })?;
            return Ok(result);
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
                        "E_FAMILY_ARGUMENT_KIND",
                        "family formal is not bound to an unapplied family",
                    ),
                    at,
                    scope,
                ),
                evidence: receiver.kind_evidence,
            });
        };
        let (binding, bound, arguments) = self.bind_formed_source_use(
            signature,
            actuals,
            outer,
            outer_context,
            at,
            scope,
            depth + 1,
        )?;
        self.complete_application_use(
            receiver,
            family,
            symbol,
            outer,
            binding,
            bound,
            arguments,
            at,
            scope,
            depth + 1,
        )
    }
}
