//! Constant indexing consumes formed operands through the shared index policy.
//! Range failure uses length evidence, never unrelated element payloads.
use super::reference_uses::{UseContext, UseFailure};
use super::rules::IndexOperand;
use super::uses::{ArgumentUse, UseId};
use super::*;
use crate::declarations::model::ScopeId;
use garns_syntax::Value;
use garns_values::Constant;

impl<'a> Session<'a> {
    pub(super) fn index_use(
        &mut self,
        receiver: ArgumentUse,
        arguments: &[&'a Value],
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();
        let invalid = if arguments
            .iter()
            .any(|node| self.core.grammar().is(node, "pack_expansion"))
        {
            Some(Failure::new(
                "E_PACK_EXPANSION_CONTEXT",
                "pack expansion requires a template receiver",
            ))
        } else if arguments.is_empty() {
            Some(Failure::new("E_INDEX_EMPTY", "indexing requires an index"))
        } else if arguments.len() != 1 {
            Some(Failure::new(
                "E_ARITY",
                "indexing expects exactly one index",
            ))
        } else {
            None
        };
        if let Some(failure) = invalid {
            return Err(UseFailure {
                diagnostic: self.diagnostic(failure, at, scope),
                evidence: closed,
            });
        }
        let index = match self.form_actual_use(
            arguments[0],
            None,
            scope,
            environment,
            context,
            depth + 1,
        ) {
            Ok(index) => index,
            Err(error) => {
                let failure = Failure::new(error.diagnostic.code, error.diagnostic.message.clone());
                let soft = self
                    .substitution
                    .can_reject(&failure, error.evidence, &mut self.uses, &mut self.store)
                    .map_err(|failure| UseFailure {
                        diagnostic: self.diagnostic(failure, arguments[0], scope),
                        evidence: closed,
                    })?;
                if soft {
                    if self.literal_list(arguments[0]).is_some() {
                        return Err(UseFailure {
                            diagnostic: self.diagnostic(
                                Failure::new("E_INDEX_TYPE", "index must be an Integer"),
                                arguments[0],
                                scope,
                            ),
                            evidence: closed,
                        });
                    }
                    if self
                        .constant_value(receiver.term)
                        .is_some_and(|value| !matches!(value, Constant::List(_)))
                    {
                        let error = UseFailure {
                            diagnostic: self.diagnostic(
                                Failure::new("E_CONSTANT_OPERAND_TYPE", "indexing requires a list"),
                                at,
                                scope,
                            ),
                            evidence: receiver.type_evidence,
                        };
                        let failure =
                            Failure::new(error.diagnostic.code, error.diagnostic.message.clone());
                        let soft = self
                            .substitution
                            .can_reject(&failure, error.evidence, &mut self.uses, &mut self.store)
                            .map_err(|failure| UseFailure {
                                diagnostic: self.diagnostic(failure, at, scope),
                                evidence: closed,
                            })?;
                        if !soft {
                            return Err(error);
                        }
                    }
                }
                return Err(error);
            }
        };
        self.index_formed_use(receiver, index, arguments[0], at, scope, depth)
    }
    /// Shared bounded policy over operands completed by the caller.
    pub(super) fn index_formed_use(
        &mut self,
        receiver: ArgumentUse,
        index: UseId,
        index_at: &'a Value,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();
        let index = self.uses.get(index);
        let selected = self.constant_index_terms(receiver.term, index.term, index_at, at, scope, depth + 1)
            .map_err(|diagnostic| {
                let negative = || self.constant_value(index.term).is_some_and(|value| matches!(value, Constant::Integer(value) if value < &Default::default()));
                let mut evidence = closed;
                for &(operand, facet) in rules::index_failure_facets(diagnostic.code, negative) {
                    let argument = match operand {
                        IndexOperand::Receiver => &receiver,
                        IndexOperand::Index => &index,
                    };
                    evidence = self.uses.join(evidence, facet.project(argument));
                }
                UseFailure { diagnostic, evidence }
            })?;
        if let Some(Constant::Integer(value)) = self.constant_value(index.term)
            && let Ok(position) = usize::try_from(value)
            && matches!(self.constant_value(receiver.term), Some(Constant::List(_)))
        {
            self.guard_proofs
                .element_terms
                .insert((self.store.unalias(receiver.term), position), selected);
        }
        let selection = self.uses.join(receiver.shape_evidence, index.evidence);
        let child = receiver
            .pack
            .and_then(|pack| {
                let Constant::Integer(value) = self.constant_value(index.term)? else {
                    return None;
                };
                self.use_element(pack, usize::try_from(value).ok()?)
            })
            .map(|argument| self.uses.get(argument));
        let site = self.use_site(at, scope);
        let validity_evidence = self
            .uses
            .join(receiver.validity_evidence, index.validity_evidence);
        let validity_evidence = self.uses.join(validity_evidence, receiver.type_evidence);
        let validity_evidence = self.uses.join(validity_evidence, index.type_evidence);
        let validity_evidence = self.uses.join(validity_evidence, selection);
        if let Some(child) = child {
            let evidence = self.uses.join(child.evidence, selection);
            let shape_evidence = self.uses.join(child.shape_evidence, selection);
            Ok(self.uses.derived(ArgumentUse {
                term: selected,
                site,
                evidence,
                shape_evidence,
                type_evidence: receiver.type_evidence,
                validity_evidence,
                member_evidence: receiver.type_evidence,
                kind_evidence: closed,
                ..child
            }))
        } else {
            let evidence = self.uses.join(receiver.evidence, index.evidence);
            Ok(self.uses.derived(ArgumentUse {
                term: selected,
                site,
                evidence,
                shape_evidence: evidence,
                type_evidence: receiver.type_evidence,
                validity_evidence,
                member_evidence: receiver.type_evidence,
                kind_evidence: closed,
                environment: receiver.environment,
                pack: None,
                family: None,
                target: None,
            }))
        }
    }
}
