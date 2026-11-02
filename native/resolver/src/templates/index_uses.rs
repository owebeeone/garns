//! Constant indexing consumes formed operands through the shared index policy.
//! Range failure uses length evidence, never unrelated element payloads.
use super::reference_uses::UseFailure;
use super::rules::IndexOperand;
use super::uses::{ArgumentUse, UseId};
use super::*;
use crate::declarations::model::ScopeId;
use crate::templates::reference_uses::FailureCause;
use garns_syntax::Value;
use garns_values::Constant;

impl<'a> Session<'a> {
    /// Failure precedence over formed operands; does not resolve any syntax.
    pub(super) fn index_failed_use(
        &mut self,
        receiver: ArgumentUse,
        mut error: UseFailure,
        index_at: &'a Value,
        at: &'a Value,
        scope: ScopeId,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();

        let failure = Failure::new(error.diagnostic.code, error.diagnostic.message.clone());
        let soft = self
            .failure_can_reject_current(failure.code, error.cause)
            .map_err(|failure| UseFailure {
                diagnostic: self.diagnostic(failure, index_at, scope),
                cause: FailureCause::Ordinary(closed),
            })?;
        if soft {
            if self.literal_list(index_at).is_some() {
                return Err(UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new("E_INDEX_TYPE", "index must be an Integer"),
                        index_at,
                        scope,
                    ),
                    cause: FailureCause::Ordinary(closed),
                });
            }
            if self
                .constant_value(receiver.term)
                .is_some_and(|value| !matches!(value, Constant::List(_)))
            {
                let receiver_error = UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new("E_CONSTANT_OPERAND_TYPE", "indexing requires a list"),
                        at,
                        scope,
                    ),
                    cause: FailureCause::Ordinary(receiver.type_evidence),
                };
                let failure = Failure::new(
                    receiver_error.diagnostic.code,
                    receiver_error.diagnostic.message.clone(),
                );
                let soft = self
                    .failure_can_reject_current(failure.code, receiver_error.cause)
                    .map_err(|failure| UseFailure {
                        diagnostic: self.diagnostic(failure, at, scope),
                        cause: FailureCause::Ordinary(closed),
                    })?;
                if !soft {
                    return Err(receiver_error);
                }
                self.retain_required_failure(&mut error, &receiver_error);
            }
        }
        return Err(error);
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
                UseFailure { diagnostic, cause: FailureCause::Ordinary(evidence) }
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
