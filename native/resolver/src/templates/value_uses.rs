//! Source literals use the shared values policy without any resolver callback.
//! Root test/service callers enter the same causal scheduler as production.
use super::reference_uses::{UseContext, UseFailure};
use super::uses::UseId;
use super::*;
use crate::declarations::model::ScopeId;
use crate::templates::reference_uses::FailureCause;
use garns_syntax::Value;
use garns_values::validity::{Description, ValidityHost};
use garns_values::{Constant, ConstantType, ErrorCode, EvalError, Host};

struct LiteralHost;
impl<'a> Host<'a> for LiteralHost {
    fn lookup(&mut self, _: &'a Value) -> std::result::Result<Constant, EvalError> {
        Err(EvalError::new(
            ErrorCode::Unsupported,
            "a literal cannot request semantic lookup",
        ))
    }
}
impl<'a> ValidityHost<'a> for LiteralHost {
    fn describe(&mut self, _: &'a Value) -> std::result::Result<Description, EvalError> {
        Err(EvalError::new(
            ErrorCode::Unsupported,
            "a literal cannot request a semantic type",
        ))
    }
}
impl<'a> Session<'a> {
    pub(super) fn constant_use(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        context: UseContext,
        expected: Option<ConstantType>,
        depth: usize,
    ) -> std::result::Result<UseId, UseFailure> {
        if !self.source_active {
            let site = self.source_site(node, scope);
            return self.run_use(
                super::retained_selection::source_uses::UseOp::Form(site, expected),
                environment,
                context,
            );
        }
        let closed = self.uses.closed();
        if !matches!(
            self.core.grammar().rule(node),
            "number" | "string" | "true" | "false"
        ) {
            return Err(UseFailure {
                diagnostic: self.diagnostic(
                    Failure::new(
                        "E_INTERNAL",
                        "nonliteral operands must be scheduler dependencies",
                    ),
                    node,
                    scope,
                ),
                cause: FailureCause::Ordinary(closed),
            });
        }
        let (result, counts) = self
            .evaluator
            .evaluate_measured(node, &mut LiteralHost, expected);
        self.store.counters.causal_value_nodes += counts.computations;
        let value = result.map_err(|error| {
            let mut diagnostic = self.diagnostic(
                Failure::new(error.code.diagnostic(), error.message),
                node,
                scope,
            );
            if let Some(origin) = error.origin {
                diagnostic.line = origin.line;
                diagnostic.column = origin.column;
            }
            UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(closed),
            }
        })?;
        let (checked, count) = self.validity.probe_measured(node, &mut LiteralHost);
        self.store.counters.validity_nodes += count;
        checked.map_err(|error| UseFailure {
            diagnostic: self.diagnostic(
                Failure::new(error.code.diagnostic(), error.message),
                node,
                scope,
            ),
            cause: FailureCause::Ordinary(closed),
        })?;
        let term = self
            .intern_constant(value, node, scope, depth)
            .map_err(|diagnostic| UseFailure {
                diagnostic,
                cause: FailureCause::Ordinary(closed),
            })?;
        let site = self.use_site(node, scope);
        Ok(self.uses.argument(term, site, closed))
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
            let term = session.store.intern(Term::Nominal { symbol: known, category: Category::Module });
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
                        session.failure_evidence(error.cause, token).unwrap()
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
