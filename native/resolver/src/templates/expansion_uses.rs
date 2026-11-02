//! Expansion decorates the shared lexical pack planner and element driver.
use super::reference_uses::{UseContext, UseFailure};
use super::uses::{EvidenceId, UsePackId};
use super::*;
use crate::declarations::model::{ScopeId, SymbolId};
use garns_syntax::Value;

#[derive(Clone, Copy)]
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
    /// Probe decoration belongs to successful supplied inputs. It must not
    /// turn an already contradictory pair of lexical lengths into a rejection.
    /// Keep markers and other tokens; remove only this nested probe's extra
    /// token, restoring it when the witness depends on the candidate's inputs.
    pub(super) fn expansion_failure_shape(
        &mut self,
        shape: EvidenceId,
        context: UseContext,
    ) -> Result<EvidenceId> {
        let Some(&seed) = self.guard_proofs.context_seeds.get(&context.token) else {
            return Ok(shape);
        };
        let source = &self.guard_proofs.seeds[seed as usize];
        let candidate = source.token;
        if source.permission_owner.is_none() || candidate == context.token {
            return Ok(shape);
        }
        let mut memo = crate::intern::map();
        let mut pending = vec![(shape, false, 0)];
        while let Some((proof, ready, depth)) = pending.pop() {
            if memo.contains_key(&proof) {
                continue;
            }
            // Leave shared subgraphs intact when this probe did not decorate
            // them; membership already memoizes negative and positive answers.
            if !ready && !self.uses.contains(proof, context.token, &mut self.store)? {
                memo.insert(proof, proof);
                continue;
            }
            self.store.frame(depth)?;
            self.uses.evidence_steps += 1;
            let value = match self.uses.proof_node(proof) {
                super::uses::Evidence::Closed => self.uses.closed(),
                super::uses::Evidence::Token(token) if token == context.token => self.uses.closed(),
                super::uses::Evidence::Token(_) => proof,
                super::uses::Evidence::Join(left, right) => {
                    if !ready {
                        pending.push((proof, true, depth));
                        pending.push((right, false, depth + 1));
                        pending.push((left, false, depth + 1));
                        continue;
                    }
                    self.uses.join(memo[&left], memo[&right])
                }
            };
            memo.insert(proof, value);
        }
        let evidence = memo[&shape];
        if self.uses.contains(evidence, candidate, &mut self.store)? {
            let permission = self.uses.token(context.token);
            Ok(self.uses.join(evidence, permission))
        } else {
            Ok(evidence)
        }
    }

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
            let failure_evidence = self
                .expansion_failure_shape(length_evidence, context)
                .map_err(|error| UseFailure {
                    diagnostic: self.diagnostic(error, at, scope),
                    evidence: closed,
                })?;
            let dependent = self
                .uses
                .contains(failure_evidence, context.token, &mut self.store)
                .map_err(|error| UseFailure {
                    diagnostic: self.diagnostic(error, at, scope),
                    evidence: closed,
                })?;
            if let Some((prior_length, evidence)) = first {
                if prior_length != length && mismatch.is_none() {
                    mismatch = Some(self.uses.join(evidence, failure_evidence));
                }
            } else {
                first = Some((length, failure_evidence));
            }
            // A contradiction among fixed packs cannot borrow permission
            // from a third pack owned by the current candidate. Keep the
            // successful expansion's aggregate shape separate from this
            // decisive failure witness. The scan remains linear in packs.
            if !dependent {
                if let Some((prior_length, evidence)) = independent {
                    if prior_length != length && independent_mismatch.is_none() {
                        independent_mismatch = Some(self.uses.join(evidence, failure_evidence));
                    }
                } else {
                    independent = Some((length, failure_evidence));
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
