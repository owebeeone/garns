//! An evaluated primary guard retains the operands causing its false value.
//! Nested support probes need their own inner-token proof and remain separate.
use super::reference_uses::{UseContext, UseFailure, UseSource};
use super::*;
use crate::cst::nodes;
use crate::declarations::model::{Diagnostic, ScopeId, SymbolId};
use garns_syntax::Value;
use garns_values::{Constant, ConstantType, Dependence, ErrorCode, EvalError, Host};

struct EvaluatedCondition<'r, 'a>(UseSource<'r, 'a>);

impl<'a> Host<'a> for EvaluatedCondition<'_, 'a> {
    fn lookup(&mut self, node: &'a Value) -> std::result::Result<Constant, EvalError> {
        self.0.lookup(node)
    }
    fn dependence(&self, node: &'a Value) -> Dependence {
        self.0.dependence(node)
    }
    fn can_defer(&self, dependent: &Dependence) -> bool {
        self.0.can_defer(dependent)
    }
    fn formed_boolean(&mut self, node: &'a Value, operands: &[&'a Value]) {
        self.0.formed_boolean(node, operands);
    }
    fn extension(&mut self, node: &'a Value) -> std::result::Result<Option<Constant>, EvalError> {
        if self.0.session.core.grammar().is(node, "supports_expr") {
            let child = nodes(node).next().expect("validated support condition");
            let (value, evidence) = self
                .0
                .session
                .probe_expression_use(
                    child,
                    self.0.scope,
                    self.0.environment,
                    self.0.context.environment,
                    self.0.depth + 1,
                )
                .map_err(|error| self.0.failed(error.diagnostic, error.evidence, child))?;
            let Some(value) = value else {
                return Err(EvalError::new(
                    ErrorCode::Dependent,
                    "unbound support condition",
                ));
            };
            let term = self
                .0
                .session
                .intern_constant(
                    Constant::Boolean(value),
                    node,
                    self.0.scope,
                    self.0.depth + 1,
                )
                .map_err(|diagnostic| {
                    self.0
                        .failed(diagnostic, self.0.session.uses.closed(), node)
                })?;
            let site = self.0.session.use_site(node, self.0.scope);
            let closed = self.0.session.uses.closed();
            let argument = self.0.session.uses.derived(super::uses::ArgumentUse {
                term,
                site,
                evidence,
                kind_evidence: closed,
                type_evidence: closed,
                validity_evidence: closed,
                member_evidence: closed,
                shape_evidence: closed,
                environment: self.0.session.uses.empty_environment(),
                pack: None,
                family: None,
                target: None,
            });
            return self.0.value_from_use(node, argument).map(Some);
        }
        if !self.0.session.core.grammar().is(node, "evaluate_expr") {
            return Ok(None);
        }
        let child = nodes(node).next().expect("validated evaluated condition");
        let argument = self
            .0
            .session
            .constant_use(
                child,
                self.0.scope,
                self.0.environment,
                self.0.context,
                Some(ConstantType::BOOLEAN),
                self.0.depth + 1,
            )
            .map_err(|error| self.0.failed(error.diagnostic, error.evidence, child))?;
        self.0.value_from_use(node, argument).map(Some)
    }
}

impl<'a> Session<'a> {
    fn is_primary_guard_failure(
        &mut self,
        primary: SymbolId,
        diagnostic: &Diagnostic,
        at: &'a Value,
    ) -> bool {
        if diagnostic.code == "E_TEMPLATE_REQUIREMENT"
            && diagnostic.source_node == Some(at as *const Value as usize)
        {
            return true;
        }
        let Some(source) = diagnostic.source_node else {
            return false;
        };
        if !matches!(
            diagnostic.code,
            "E_NAME"
                | "E_MEMBER"
                | "E_VISIBILITY"
                | "E_ARITY"
                | "E_ARGUMENT_KIND"
                | "E_FAMILY_ARGUMENT_KIND"
                | "E_FAMILY_SIGNATURE"
                | "E_CONSTRAINT"
                | "E_NO_SPECIALIZATION"
                | "E_TEMPLATE_REQUIREMENT"
                | "E_CONSTANT_INVALID_VALUE"
                | "E_CONSTANT_OPERAND_TYPE"
                | "E_CONSTANT_RUNTIME"
                | "E_INDEX_TYPE"
                | "E_INDEX_EMPTY"
                | "E_PACK_INDEX"
                | "E_PACK_LENGTH_MISMATCH"
        ) {
            return false;
        }
        if !self.guard_proofs.guard_sites.contains_key(&primary) {
            let mut sites = crate::intern::map();
            for family in [true, false] {
                if let Ok(Some(expression)) = self.guard_expression(primary, family) {
                    let mut pending = vec![expression];
                    while let Some(node) = pending.pop() {
                        sites.insert(node as *const Value as usize, ());
                        pending.extend(crate::cst::children(node));
                    }
                }
            }
            self.guard_proofs.guard_sites.insert(primary, sites);
        }
        self.guard_proofs.guard_sites[&primary].contains_key(&source)
    }

    pub(super) fn guard_proof_supported(&self, expression: &'a Value) -> bool {
        if self.evaluated_guard_only(expression) {
            return true;
        }
        let mut pending = vec![expression];
        while let Some(node) = pending.pop() {
            let g = self.core.grammar();
            if matches!(g.rule(node), "supports_expr" | "evaluate_expr") {
                continue;
            }
            if g.is(node, "not_expr") {
                if !self.evaluated_guard_only(node) {
                    return false;
                }
                continue;
            }
            if crate::cst::child_tokens(node).any(|token| token.text == "implies") {
                return false;
            }
            pending.extend(nodes(node));
        }
        true
    }
    pub(super) fn evaluated_guard_only(&self, node: &'a Value) -> bool {
        let mut pending = vec![node];
        while let Some(node) = pending.pop() {
            let rule = self.core.grammar().rule(node);
            if rule == "supports_expr" {
                return false;
            }
            if rule == "evaluate_expr" {
                continue;
            }
            pending.extend(nodes(node));
        }
        true
    }

    pub(super) fn evaluated_condition_use(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        depth: usize,
    ) -> std::result::Result<(Option<bool>, super::uses::EvidenceId), UseFailure> {
        let evaluator = self.evaluator.clone();
        let closed = self.uses.closed();
        if let Err(error) = evaluator.validate_condition_modes(node) {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(error.code.diagnostic(), error.message),
                    node,
                    scope,
                ),
                evidence: closed,
            });
        }
        let mut host = EvaluatedCondition(UseSource::new(self, scope, environment, context, depth));
        let (result, counts) =
            evaluator.evaluate_measured(node, &mut host, Some(ConstantType::BOOLEAN));
        let evidence = match &result {
            Err(error) => error
                .proof
                .map(super::uses::EvidenceId::from_proof)
                .unwrap_or_else(|| {
                    if error.dependent.as_ref().is_none_or(Dependence::is_empty) {
                        closed
                    } else {
                        host.0.expression_proof(node).0
                    }
                }),
            Ok(_) => host.0.expression_proof(node).0,
        };
        let failures = std::mem::take(&mut host.0.failures);
        self.store.counters.causal_value_nodes += counts.computations;
        match result {
            Ok(Constant::Boolean(value)) => Ok((Some(value), evidence)),
            Ok(_) => unreachable!("condition expected Boolean"),
            Err(error) if error.code == ErrorCode::Dependent => Ok((None, evidence)),
            Err(error) => {
                let diagnostic = if let Some(cause) = error.cause {
                    failures[cause as usize].clone()
                } else {
                    let mut diagnostic = self.diagnostic(
                        Failure::new(error.code.diagnostic(), error.message),
                        node,
                        scope,
                    );
                    if let Some(origin) = error.origin {
                        diagnostic.line = origin.line;
                        diagnostic.column = origin.column;
                    }
                    diagnostic
                };
                Err(UseFailure {
                    diagnostic,
                    evidence,
                })
            }
        }
    }

    pub(super) fn primary_guard_failure_use(
        &mut self,
        diagnostic: Diagnostic,
        primary: SymbolId,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        depth: usize,
    ) -> UseFailure {
        if self.is_primary_guard_failure(primary, &diagnostic, at)
            && self.can_cache_guard_proof(primary, environment)
        {
            return self.cached_guard_failure_use(
                diagnostic,
                primary,
                environment,
                context,
                at,
                depth + 1,
            );
        }
        self.primary_guard_failure_replay(diagnostic, primary, environment, context, at, depth)
    }

    pub(super) fn primary_guard_failure_replay(
        &mut self,
        diagnostic: Diagnostic,
        primary: SymbolId,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        depth: usize,
    ) -> UseFailure {
        let closed = self.uses.closed();
        let original = UseFailure {
            diagnostic,
            evidence: closed,
        };
        if !self.is_primary_guard_failure(primary, &original.diagnostic, at) {
            return original;
        }
        let view = self.core.symbol(primary);
        let scope: ScopeId = view.members().unwrap_or(view.scope);
        for family in [true, false] {
            let expression = match self.guard_expression(primary, family) {
                Ok(Some(expression)) => expression,
                Ok(None) => continue,
                Err(diagnostic) => {
                    return UseFailure {
                        diagnostic,
                        evidence: closed,
                    };
                }
            };
            if self.guard_proof_supported(expression) {
                let (value, evidence) = match self.evaluated_condition_use(
                    expression,
                    scope,
                    environment,
                    context,
                    depth + 1,
                ) {
                    Ok(result) => result,
                    Err(error) => return error,
                };
                match value {
                    Some(false) => {
                        return UseFailure {
                            evidence,
                            ..original
                        };
                    }
                    Some(true) => {}
                    _ => return original,
                }
            } else {
                // A preceding non-evaluated guard must have succeeded before a
                // later evaluated guard can account for the original failure.
                match self.condition(expression, scope, environment, depth + 1) {
                    Ok(Some(true)) => {}
                    Ok(_) => return original,
                    Err(diagnostic) => {
                        return UseFailure {
                            diagnostic,
                            evidence: closed,
                        };
                    }
                }
            }
        }
        original
    }
}
