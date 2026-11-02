//! Expansion decorates the shared lexical pack planner and element driver.
use super::reference_uses::{UseContext, UseFailure};
use super::uses::{EvidenceId, UsePackId};
use super::*;
use crate::declarations::model::{ScopeId, SymbolId};
use garns_syntax::Value;

pub(super) struct ExpansionUse {
    pub terms: PackId,
    pub uses: UsePackId,
    pub shape: EvidenceId,
}

pub(super) struct ExpansionBindingsUse {
    pub terms: Vec<(SymbolId, PackId)>,
    pub uses: Vec<(SymbolId, UsePackId)>,
    pub shape: EvidenceId,
}

impl<'a> Session<'a> {
    pub(super) fn expansion_bindings_use(
        &mut self,
        roots: Vec<&'a Value>,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
        _depth: usize,
    ) -> std::result::Result<ExpansionBindingsUse, UseFailure> {
        let (plan, pending) =
            self.expansion_bindings_partial_use(roots, environment, context, at, scope)?;
        if pending {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "pending causal expansions need symbolic use packs",
                    ),
                    at,
                    scope,
                ),
                evidence: plan.shape,
            });
        }
        Ok(plan)
    }

    pub(super) fn expansion_bindings_partial_use(
        &mut self,
        roots: Vec<&'a Value>,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        scope: ScopeId,
    ) -> std::result::Result<(ExpansionBindingsUse, bool), UseFailure> {
        let closed = self.uses.closed();
        let (concrete, pending) = self
            .expansion_sources_partial(roots, environment, at, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: closed,
            })?;
        let mut captured = Vec::with_capacity(concrete.len());
        let mut shape = closed;
        let mut first = None;
        let mut independent = None;
        let mut mismatch = None;
        let mut independent_mismatch = None;
        for &(symbol, terms) in &concrete {
            let prior = self
                .use_binding(context.environment, symbol)
                .map_err(|error| UseFailure {
                    diagnostic: self.diagnostic(error, at, scope),
                    evidence: self.uses.closed(),
                })?
                .map(|argument| self.uses.get(argument));
            let (pack, length_evidence) = if let Some(prior) = prior
                && let Some(pack) = prior.pack
            {
                (pack, prior.shape_evidence)
            } else {
                let token = self.uses.token(context.token);
                let evidence = self
                    .uses
                    .join(token, self.uses.environment_evidence(context.environment));
                let site = self.use_site(at, scope);
                let term = self.store.intern(Term::Pack(terms));
                let evidence = prior.map_or(evidence, |argument| argument.evidence);
                let argument = self.fallback_argument(term, site, evidence);
                let pack = self
                    .uses
                    .get(argument)
                    .pack
                    .expect("concrete pack metadata");
                (
                    pack,
                    prior.map_or(evidence, |argument| argument.shape_evidence),
                )
            };
            shape = self.uses.join(shape, length_evidence);
            let length = self.store.len(terms);
            let dependent = self
                .uses
                .contains(length_evidence, context.token, &mut self.store)
                .map_err(|error| UseFailure {
                    diagnostic: self.diagnostic(error, at, scope),
                    evidence: closed,
                })?;
            if let Some((prior_length, evidence)) = first {
                if prior_length != length && mismatch.is_none() {
                    mismatch = Some(self.uses.join(evidence, length_evidence));
                }
            } else {
                first = Some((length, length_evidence));
            }
            // A contradiction among fixed packs cannot borrow permission
            // from a third pack owned by the current candidate. Keep the
            // successful expansion's aggregate shape separate from this
            // decisive failure witness. The scan remains linear in packs.
            if !dependent {
                if let Some((prior_length, evidence)) = independent {
                    if prior_length != length && independent_mismatch.is_none() {
                        independent_mismatch = Some(self.uses.join(evidence, length_evidence));
                    }
                } else {
                    independent = Some((length, length_evidence));
                }
            }
            captured.push((symbol, pack));
        }
        self.check_expansion_lengths(&concrete, at, scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: independent_mismatch.or(mismatch).unwrap_or(shape),
            })?;
        Ok((
            ExpansionBindingsUse {
                terms: concrete,
                uses: captured,
                shape,
            },
            pending,
        ))
    }
}
