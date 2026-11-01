//! Causal constant formation for transparent aliases. Arithmetic remains in values;
//! this host records which resolved operands actually participated in a failure.
use super::reference_uses::{UseContext, UseFailure, UseSource};
use super::uses::{EvidenceId, UseId};
use super::*;
use crate::cst::nodes;
use crate::declarations::model::ScopeId;
use crate::declarations::references::spine;
use garns_syntax::Value;
use garns_values::{Constant, Dependence, ErrorCode, EvalError, Host};

impl<'a> Host<'a> for UseSource<'_, 'a> {
    fn formed_boolean(&mut self, node: &'a Value, operands: &[&'a Value]) {
        let mut dependent = Dependence::new();
        for operand in operands {
            dependent.extend(&self.dependence(operand));
        }
        let mut proof = self.session.uses.closed();
        for operand in operands {
            let operand = self.expression_proof(operand).0;
            proof = self.session.uses.join(proof, operand);
        }
        self.lookup_proof
            .insert(node as *const Value as usize, proof);
        self.lookup_evidence
            .insert(node as *const Value as usize, dependent);
    }
    fn extension(&mut self, node: &'a Value) -> std::result::Result<Option<Constant>, EvalError> {
        if spine(self.session.core.grammar(), node)
            .ok()
            .flatten()
            .is_some_and(|view| view.name.is_none() && !view.steps.is_empty())
        {
            return self.lookup(node).map(Some);
        }
        Ok(None)
    }
    fn lookup(&mut self, node: &'a Value) -> std::result::Result<Constant, EvalError> {
        let key = node as *const Value as usize;
        let argument = match self.session.reference_use(
            node,
            self.scope,
            self.environment,
            self.context,
            self.depth + 1,
        ) {
            Ok(argument) => argument,
            Err(error) => {
                let error = self.failed(error.diagnostic, error.evidence, node);
                self.lookup_failures.insert(key, error.clone());
                self.lookup_proof.insert(
                    key,
                    error
                        .proof
                        .map(EvidenceId::from_proof)
                        .unwrap_or(self.session.uses.closed()),
                );
                self.lookup_evidence
                    .insert(key, error.dependent.clone().unwrap_or_default());
                return Err(error);
            }
        };
        self.value_from_use(node, argument)
    }

    fn dependence(&self, node: &'a Value) -> Dependence {
        self.expression_evidence(node).0
    }
    fn can_defer(&self, evidence: &Dependence) -> bool {
        evidence.contains(self.token.index())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::Core;
    use garns_syntax::Parser;

    #[test]
    fn value_and_failure_proofs_preserve_both_contexts_without_tainting_fixed_types() {
        crate::stack::run(8192, || {
            let parser = Parser::embedded().unwrap();
            let (root, _) = parser.parse("module Known {public alias enabled = (1)} module Outer[module M] {public alias Computed = M.enabled + 1; public alias Compared = M.enabled == 1; public alias Missing = M.Missing + 1; public alias Invalid = M.Missing + true}").unwrap_or_else(|_| panic!("invalid synthetic proof program"));
            let documents = vec![("/p/proof.garns".to_owned(), root)];
            let mut core = Core::new(&parser, &documents).unwrap();
            core.link_all();
            assert!(core.diagnostics().is_empty());
            let file = core.file_scopes().next().unwrap().1;
            let owner = core.lookup("Outer", file).unwrap();
            let scope = core.symbol(owner).members().unwrap();
            let formal = core.symbol(owner).formals[0];
            let known = core.lookup("Known", file).unwrap();
            let at = core.symbol(owner).origin.node().unwrap();
            let mut session = Session::new(core, 4096).unwrap();
            let empty = session.store.empty_environment();
            let term = session.symbol_term(known, empty, at, scope, 0).unwrap();
            let environment = session.store.owned_environment(empty, owner, vec![(formal, term)]);
            let (outer, outer_token) = session.substitution.interface();
            let (inner, token) = session.substitution.interface();
            let outer_evidence = session.uses.token(outer_token);
            let inner_evidence = session.uses.token(token);
            let evidence = session.uses.join(outer_evidence, inner_evidence);
            let site = session.use_site(at, scope);
            let argument = session.uses.argument(term, site, evidence);
            let use_environment = session.uses.extend_environment(session.uses.empty_environment(), vec![(formal, argument)]);
            let context = UseContext { token, environment: use_environment };
            for name in ["Computed", "Compared", "Missing", "Invalid"] {
                let symbol = session.core.lookup(name, scope).unwrap();
                let (rhs, local) = session.alias_target(symbol, at, scope).unwrap();
                let result = session.constant_use(rhs, local, environment, context, None, 0);
                let proof = match result {
                    Ok(argument) => {
                        let argument = session.uses.get(argument);
                        if name == "Compared" {
                            assert_eq!(argument.type_evidence, session.uses.closed());
                            assert!(session.uses.contains(argument.validity_evidence, outer_token, &mut session.store).unwrap());
                        }
                        argument.evidence
                    }
                    Err(error) => {
                        assert_eq!(error.diagnostic.code, if name == "Invalid" { "E_CONSTANT_OPERAND_TYPE" } else { "E_MEMBER" });
                        error.evidence
                    }
                };
                for tested in [outer_token, token] {
                    assert_eq!(session.uses.contains(proof, tested, &mut session.store).unwrap(), name != "Invalid", "{name}");
                }
            }
            session.substitution.leave(inner);
            session.substitution.leave(outer);
        }).unwrap();
    }
}

impl<'a> UseSource<'_, 'a> {
    pub(super) fn expression_proof(&mut self, node: &'a Value) -> (EvidenceId, bool) {
        let key = node as *const Value as usize;
        if let Some(&proof) = self
            .lookup_proof
            .get(&key)
            .or_else(|| self.proof_cache.get(&key))
        {
            return (proof, true);
        }
        let g = self.session.core.grammar();
        if matches!(
            g.rule(node),
            "identifier" | "path" | "postfix" | "callable_path"
        ) && spine(g, node)
            .ok()
            .flatten()
            .is_some_and(|view| view.name.is_some())
        {
            return (self.session.uses.closed(), false);
        }
        let mut proof = self.session.uses.closed();
        let mut complete = true;
        for child in nodes(node) {
            let (child, formed) = self.expression_proof(child);
            proof = self.session.uses.join(proof, child);
            complete &= formed;
        }
        if complete {
            self.proof_cache.insert(key, proof);
        }
        (proof, complete)
    }

    pub(super) fn value_from_use(
        &mut self,
        node: &'a Value,
        argument: UseId,
    ) -> std::result::Result<Constant, EvalError> {
        let key = node as *const Value as usize;
        self.lookup_uses.insert(key, argument);
        let argument = self.session.uses.get(argument);
        self.lookup_proof.insert(key, argument.evidence);
        let dependent = self.proof_dependence(argument.evidence, node)?;
        self.lookup_evidence.insert(key, dependent.clone());
        if let Some(value) = self.session.constant_value(argument.term) {
            return Ok(value.clone());
        }
        let code = if self.session.store.contains_dependent(argument.term) {
            ErrorCode::Dependent
        } else {
            ErrorCode::Runtime
        };
        let proof = if code == ErrorCode::Runtime {
            argument.kind_evidence
        } else {
            argument.evidence
        };
        let dependent = self.proof_dependence(proof, node)?;
        self.lookup_evidence.insert(key, dependent.clone());
        self.lookup_proof.insert(key, proof);
        Err(EvalError::new(
            code,
            if code == ErrorCode::Dependent {
                "unbound constant parameter"
            } else {
                "argument is not a compile-time value"
            },
        )
        .with_dependent(dependent))
        .map_err(|error| error.with_proof(Some(proof.proof())))
    }

    fn formed_value_use(
        &mut self,
        node: &'a Value,
        value: &Constant,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.session.uses.closed();
        self.session
            .budget(depth, node, self.scope)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: closed,
            })?;
        let key = node as *const Value as usize;
        let site = self.session.use_site(node, self.scope);
        if let Some(&argument) = self.lookup_uses.get(&key) {
            let argument = self.session.uses.get(argument);
            return Ok(self
                .session
                .uses
                .derived(uses::ArgumentUse { site, ..argument }));
        }
        let g = self.session.core.grammar();
        if matches!(
            g.rule(node),
            "argument"
                | "boolean_sequence"
                | "argument_boolean"
                | "grouped"
                | "type_ref"
                | "type_expr"
                | "argument_type_expr"
        ) {
            let mut children = nodes(node);
            if let (Some(child), None) = (children.next(), children.next()) {
                let argument = self.formed_value_use(child, value, depth + 1)?;
                let argument = self.session.uses.get(argument);
                return Ok(self
                    .session
                    .uses
                    .derived(uses::ArgumentUse { site, ..argument }));
            }
        }
        let evidence = self.expression_proof(node).0;
        let type_evidence = self
            .descriptions
            .get(&key)
            .and_then(|description| description.type_proof)
            .map(EvidenceId::from_proof)
            .unwrap_or(closed);
        let validity_evidence = self
            .descriptions
            .get(&key)
            .and_then(|description| description.validity_proof)
            .map(EvidenceId::from_proof)
            .unwrap_or(closed);
        let term = self
            .session
            .intern_constant(value.clone(), node, self.scope, depth + 1)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                evidence: closed,
            })?;
        let mut pack = None;
        let mut shape_evidence = evidence;
        if let Constant::List(list) = value
            && g.is(node, "list_literal")
        {
            let mut children = Vec::with_capacity(list.items().len());
            for (child, value) in nodes(node).zip(list.items()) {
                children.push(self.formed_value_use(child, value, depth + 1)?);
            }
            pack = Some(self.session.uses.pack(children));
            shape_evidence = closed;
        }
        Ok(self.session.uses.derived(uses::ArgumentUse {
            term,
            site,
            evidence,
            type_evidence,
            validity_evidence,
            member_evidence: type_evidence,
            kind_evidence: closed,
            shape_evidence,
            pack,
            family: None,
            target: None,
            environment: self.session.uses.empty_environment(),
        }))
    }

    fn expression_evidence(&self, node: &'a Value) -> (Dependence, bool) {
        let key = node as *const Value as usize;
        if let Some(evidence) = self.lookup_evidence.get(&key) {
            return (evidence.clone(), true);
        }
        if let Some(evidence) = self.dependence_cache.borrow().get(&key) {
            return (evidence.clone(), true);
        }
        let g = self.session.core.grammar();
        if matches!(
            g.rule(node),
            "identifier" | "path" | "postfix" | "callable_path"
        ) && spine(g, node)
            .ok()
            .flatten()
            .is_some_and(|view| view.name.is_some())
        {
            // A short-circuited or not-yet-visited reference supplies no evidence.
            // Do not cache that absence: validation can visit this subtree later.
            return (Dependence::new(), false);
        }
        let mut evidence = Dependence::new();
        let mut complete = true;
        for child in nodes(node) {
            let (child_evidence, child_complete) = self.expression_evidence(child);
            evidence.extend(&child_evidence);
            complete &= child_complete;
        }
        if complete {
            self.dependence_cache
                .borrow_mut()
                .insert(key, evidence.clone());
        }
        (evidence, complete)
    }
}

impl<'a> Session<'a> {
    pub(super) fn constant_use(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        expected: Option<garns_values::ConstantType>,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        let closed = self.uses.closed();
        let token = context.token;
        let evaluator = self.evaluator.clone();
        let validity = self.validity.clone();
        let mut host = UseSource::new(self, scope, environment, context, depth);
        let (mut result, counts) = evaluator.evaluate_measured(node, &mut host, expected);
        let mut validity_nodes = 0;
        let mut type_proof = None;
        if result.is_ok()
            || result.as_ref().err().is_some_and(|error| {
                error.code == ErrorCode::Dependent
                    || (error.code != ErrorCode::Unsupported
                        && error
                            .dependent
                            .as_ref()
                            .is_some_and(|evidence| evidence.contains(token.index())))
            })
        {
            let (checked, count) = validity.probe_measured(node, &mut host);
            validity_nodes = count;
            if let Ok(description) = &checked {
                type_proof = description.type_proof;
            }
            if let Err(error) = checked {
                if error.code == ErrorCode::Unsupported
                    || (error.code != ErrorCode::Dependent
                        && error.dependent.as_ref().is_none_or(Dependence::is_empty))
                {
                    result = Err(error);
                } else if let Err(original) = &mut result
                    && original.cause.is_none()
                    && original.code == error.code
                {
                    original.proof = error.proof;
                }
            }
        }
        let proof = match &result {
            Err(error) => error.proof.map(EvidenceId::from_proof).unwrap_or_else(|| {
                if error.dependent.as_ref().is_none_or(Dependence::is_empty) {
                    closed
                } else {
                    host.expression_proof(node).0
                }
            }),
            Ok(_) => host.expression_proof(node).0,
        };
        let formed = result
            .as_ref()
            .ok()
            .map(|value| host.formed_value_use(node, value, depth + 1));
        let failures = std::mem::take(&mut host.failures);
        self.store.counters.causal_value_nodes += counts.computations;
        self.store.counters.validity_nodes += validity_nodes;
        if let Some(formed) = formed {
            return formed;
        }
        let evidence = proof;
        let type_evidence = type_proof.map(EvidenceId::from_proof).unwrap_or(evidence);
        let term = match result {
            Ok(_) => unreachable!("formed value use returned above"),
            Err(error) if error.code == ErrorCode::Dependent => {
                self.defer_constant(node, scope, environment)
            }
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
                return Err(UseFailure {
                    diagnostic,
                    evidence,
                });
            }
        };
        let site = self.use_site(node, scope);
        let argument = self.uses.argument(term, site, evidence);
        let argument = self.uses.get(argument);
        Ok(self.uses.derived(uses::ArgumentUse {
            type_evidence,
            ..argument
        }))
    }
}
