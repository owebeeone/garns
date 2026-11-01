//! Declared type bodies are hard boundaries; transparent results retain the
//! target's identity evidence rather than unrelated owner-instance arguments.
use super::reference_uses::{UseContext, UseFailure};
use super::uses::{ArgumentUse, UseId};
use super::*;
use crate::declarations::model::{ScopeId, SymbolId};
use garns_syntax::Value;

impl<'a> Session<'a> {
    pub(super) fn declared_type_use(
        &mut self,
        argument: ArgumentUse,
        symbol: SymbolId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();
        let Term::Declared { transparent, .. } = *self.store.term(argument.term) else {
            return Ok(self.uses.derived(argument));
        };
        let Some((_, environment)) =
            self.application_context(argument.term, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?
        else {
            return Ok(self.uses.derived(argument));
        };
        self.declared_type_target_use(
            argument,
            symbol,
            environment,
            context,
            transparent,
            at,
            scope,
            depth + 1,
        )
    }

    pub(super) fn declared_type_target_use(
        &mut self,
        argument: ArgumentUse,
        symbol: SymbolId,
        environment: EnvironmentId,
        context: UseContext,
        transparent: bool,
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
        let (rhs, local) =
            self.alias_target(symbol, at, scope)
                .map_err(|diagnostic| UseFailure {
                    diagnostic,
                    evidence: closed,
                })?;
        let boundary = self.substitution.body();
        let result = self.reference_use(rhs, local, environment, context, depth + 1);
        self.substitution.leave(boundary);
        let target = result.map_err(|error| UseFailure {
            evidence: closed,
            ..error
        })?;
        let target_link = self.uses.link(target);
        let target = self.uses.get(target);
        let member_evidence = self
            .uses
            .join(argument.member_evidence, target.member_evidence);
        let evidence = if transparent {
            self.uses.join(argument.member_evidence, target.evidence)
        } else {
            argument.evidence
        };
        Ok(self.uses.derived(ArgumentUse {
            evidence,
            member_evidence,
            type_evidence: argument.kind_evidence,
            validity_evidence: argument.kind_evidence,
            environment: if transparent {
                target.environment
            } else {
                argument.environment
            },
            target: Some(target_link),
            ..argument
        }))
    }
}
