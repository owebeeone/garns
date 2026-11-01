//! Explicit-mode conditions use the values evaluator for all Boolean and value
//! operations. This adapter supplies semantic lookup and concept expansion.
use super::constants::ConstantHost;
use super::resolve::{Answer, Memo};
use super::*;
use crate::cst::nodes;
use crate::declarations::model::{ScopeId, SymbolId};
use garns_syntax::Value;
use garns_values::{Constant, ConstantType, ErrorCode, EvalError, Host};

struct ConditionHost<'r, 'a>(ConstantHost<'r, 'a>);

impl<'a> Host<'a> for ConditionHost<'_, 'a> {
    fn lookup(&mut self, node: &'a Value) -> std::result::Result<Constant, EvalError> {
        self.0.lookup(node)
    }

    fn extension(&mut self, node: &'a Value) -> std::result::Result<Option<Constant>, EvalError> {
        match self.0.session.core.grammar().rule(node) {
            "evaluate_expr" => {
                let child = nodes(node).next().ok_or_else(|| {
                    EvalError::new(ErrorCode::InvalidValue, "missing evaluated condition")
                })?;
                let term = self
                    .0
                    .session
                    .constant(
                        child,
                        self.0.scope,
                        self.0.environment,
                        Some(ConstantType::BOOLEAN),
                        self.0.depth + 1,
                    )
                    .map_err(|diagnostic| {
                        self.0.failure = Some(diagnostic);
                        EvalError::new(ErrorCode::Runtime, "condition evaluation failed")
                    })?;
                self.0
                    .session
                    .constant_value(term)
                    .cloned()
                    .map(Some)
                    .ok_or_else(|| {
                        EvalError::new(ErrorCode::Dependent, "unbound condition argument")
                    })
            }
            "supports_expr" => {
                let child = nodes(node).next().ok_or_else(|| {
                    EvalError::new(ErrorCode::InvalidValue, "missing support operand")
                })?;
                let result = self
                    .0
                    .session
                    .probe_expression(child, self.0.scope, self.0.environment, self.0.depth + 1)
                    .map_err(|diagnostic| {
                        self.0.failure = Some(diagnostic);
                        EvalError::new(ErrorCode::Runtime, "support probe failed")
                    })?;
                result
                    .map(|value| Some(Constant::Boolean(value)))
                    .ok_or_else(|| {
                        EvalError::new(ErrorCode::Dependent, "unbound support requirement")
                    })
            }
            _ => Ok(None),
        }
    }
}

impl<'a> Session<'a> {
    pub(super) fn condition(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<Option<bool>> {
        if self.source_active {
            return self.fail(
                "E_SCHEDULER_UNSUPPORTED",
                "recursive condition is not migrated",
                node,
                scope,
            );
        }
        self.budget(depth, node, scope)?;
        if !self.registered {
            return self.condition_uncached(node, scope, environment, depth);
        }
        let key = (node as *const Value as usize, scope, environment);
        match self.condition_results.get(&key) {
            Some(Memo::Done(value)) => return Ok(*value),
            Some(Memo::Busy) => {
                return self.fail("E_ALIAS_CYCLE", "cyclic condition evaluation", node, scope);
            }
            None => {}
        }
        self.condition_results.insert(key, Memo::Busy);
        let result = self.condition_uncached(node, scope, environment, depth);
        if let Ok(value) = &result {
            self.condition_results.insert(key, Memo::Done(*value));
        } else {
            self.condition_results.remove(&key);
        }
        result
    }

    fn condition_uncached(
        &mut self,
        node: &'a Value,
        scope: ScopeId,
        environment: EnvironmentId,
        depth: usize,
    ) -> Answer<Option<bool>> {
        self.legacy_route("condition", node, scope)?;
        let evaluator = self.evaluator.clone();
        let result = match evaluator.validate_condition_modes(node) {
            Err(error) => Err(error),
            Ok(()) => {
                let mut host = ConditionHost(ConstantHost {
                    session: self,
                    scope,
                    environment,
                    depth,
                    failure: None,
                });
                let result = evaluator.evaluate(node, &mut host, Some(ConstantType::BOOLEAN));
                if let Some(error) = host.0.failure {
                    return Err(error);
                }
                result
            }
        };
        match result {
            Ok(Constant::Boolean(value)) => Ok(Some(value)),
            Ok(_) => unreachable!(),
            Err(error) if error.code == ErrorCode::Dependent => Ok(None),
            Err(error) => {
                let mut diagnostic = self.diagnostic(
                    Failure::new(error.code.diagnostic(), error.message),
                    node,
                    scope,
                );
                if let Some(origin) = error.origin {
                    diagnostic.line = origin.line;
                    diagnostic.column = origin.column;
                }
                Err(diagnostic)
            }
        }
    }

    pub(super) fn guard_expression(
        &mut self,
        symbol: SymbolId,
        family: bool,
    ) -> Answer<Option<&'a Value>> {
        if let Some(&expression) = self.guard_syntax.get(&(symbol, family)) {
            return Ok(expression);
        }
        let view = self.core.symbol(symbol);
        let Some(syntax) = view.origin.node() else {
            return Ok(None);
        };
        let g = self.core.grammar();
        let role = if family {
            "template_requires_all_clause"
        } else {
            "template_requires_clause"
        };
        let mut guards = nodes(syntax).filter(|node| g.is(node, role));
        let first = guards.next();
        if let Some(extra) = guards.next() {
            return self.fail(
                "E_TEMPLATE_REQUIREMENT",
                "duplicate template requirement clause",
                extra,
                view.scope,
            );
        }
        let expression = first.and_then(|guard| nodes(guard).next());
        self.guard_syntax.insert((symbol, family), expression);
        Ok(expression)
    }

    pub(super) fn clauses(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        family: bool,
    ) -> Answer<Option<bool>> {
        let Some(expression) = self.guard_expression(symbol, family)? else {
            return Ok(Some(true));
        };
        let view = self.core.symbol(symbol);
        let scope = view.members().unwrap_or(view.scope);
        self.condition(expression, scope, environment, 0)
    }

    pub(super) fn require_clause(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        family: bool,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<()> {
        if self.clauses(symbol, environment, family)? == Some(false) {
            return self.fail(
                "E_TEMPLATE_REQUIREMENT",
                format!(
                    "{}requirement is false for {}",
                    if family { "family " } else { "template " },
                    self.core.symbol(symbol).name
                ),
                at,
                scope,
            );
        }
        Ok(())
    }

    pub(super) fn concept_value(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        completed_application: Option<TermId>,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<TermId> {
        if self.source_active {
            return self.fail(
                "E_SCHEDULER_UNSUPPORTED",
                "recursive concept_value is not migrated",
                at,
                scope,
            );
        }
        let key = (symbol, environment);
        // The retained driver already evaluated the selected definition. Consume
        // its canonical value; never re-enter clauses/body to explain or read it.
        let mut retained = self
            .retained_concept_inputs
            .get(&key)
            .and_then(|application| self.retained_concepts.get(application))
            .cloned();
        if let Some(record) = &retained {
            if !record.value.reusable && completed_application != Some(record.application) {
                // A bare read may see an audit left by a different root. Only
                // the immediately completed application can consume that result;
                // a new entry obtains its own contextual cycle/resource outcome.
                let input = self.application_environments[&record.application];
                retained = Some(self.ensure_retained_concept(
                    record.application,
                    record.primary,
                    input,
                    at,
                    scope,
                )?);
            }
        }
        if retained.is_none() && self.registered && self.core.symbol(symbol).formals.is_empty() {
            // A bare zero-formal concept has no bracket dispatch to start its
            // producer. Form the same empty interface without resolving its body.
            let outer = self.declaration_environment(symbol, environment);
            let signature = self.signature_for(symbol, outer, at, scope, depth)?;
            let family = self.store.intern(Term::Family {
                symbol,
                environment: outer,
                signature,
            });
            let arguments = self.store.pack(Vec::new());
            let input = self.store.owned_environment(outer, symbol, Vec::new());
            let application = self.store.intern(Term::Application {
                family,
                arguments,
                category: Category::Concept,
            });
            self.application_environments.insert(application, input);
            if self.retained_selection_eligible(symbol, application, input)? {
                retained =
                    Some(self.ensure_retained_concept(application, symbol, input, at, scope)?);
            }
        }
        if let Some(record) = retained {
            if let Some(error) = &record.value.failure {
                return Err(if record.failure_at_callsite {
                    self.diagnostic(Failure::new(error.code, error.message.clone()), at, scope)
                } else {
                    error.clone()
                });
            }
            return match &record.value.value {
                Some(value) => self.intern_constant(value.clone(), at, scope, depth),
                None => Ok(self.defer_constant(at, scope, environment)),
            };
        }
        match self.concepts.get(&key) {
            Some(Memo::Done(value)) => {
                return Ok(*value);
            }
            Some(Memo::Busy) => {
                return self.fail(
                    "E_CONCEPT_CYCLE",
                    format!("cyclic concept {}", self.core.symbol(symbol).name),
                    at,
                    scope,
                );
            }
            None => {}
        }
        let view = self.core.symbol(symbol);
        let Some(syntax) = view.origin.node() else {
            return self.fail("E_INTERNAL", "concept has no syntax", at, scope);
        };
        let g = self.core.grammar();
        let body = nodes(syntax)
            .filter(|node| {
                !matches!(
                    g.rule(node),
                    "name"
                        | "template_parameters"
                        | "template_requires_clause"
                        | "template_requires_all_clause"
                        | "type_ref"
                )
            })
            .last()
            .ok_or_else(|| {
                self.diagnostic(
                    Failure::new("E_CONSTANT_INVALID_VALUE", "missing concept condition"),
                    syntax,
                    scope,
                )
            })?;
        let local = view.members().unwrap_or(view.scope);
        self.enter(at, scope).map_err(|mut error| {
            error.code = "E_CONCEPT_LIMIT";
            error
        })?;
        self.concepts.insert(key, Memo::Busy);
        self.legacy_route("concept", at, scope)?;
        let result = self
            .require_clause(symbol, environment, true, at, scope)
            .and_then(|()| self.require_clause(symbol, environment, false, at, scope))
            .and_then(|()| self.condition(body, local, environment, depth + 1))
            .and_then(|value| match value {
                Some(value) => self.intern_constant(Constant::Boolean(value), at, scope, depth + 1),
                None => Ok(self.defer_constant(body, local, environment)),
            });
        self.leave();
        match &result {
            Ok(value) => {
                self.concepts.insert(key, Memo::Done(*value));
            }
            Err(_) => {
                self.concepts.remove(&key);
            }
        }
        result
    }
}
