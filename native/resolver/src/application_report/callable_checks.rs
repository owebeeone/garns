//! Callable signatures and inferred return contracts share one checker cache.
use super::expressions::RuntimeChecker;
use super::*;
use crate::cst::{nodes, position};
use crate::declarations::kinds::Kind;

#[derive(Clone)]
pub(crate) struct ParameterFact<'a> {
    pub syntax: &'a Value,
    pub name: String,
    pub declared_type: TermId,
    pub default_root: Option<usize>,
}
#[derive(Clone)]
pub(crate) struct CallableFact<'a> {
    pub result_type: Option<TermId>,
    pub body_root: Option<usize>,
    pub parameters: Vec<ParameterFact<'a>>,
}

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_required_value(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        let view = self.session.core.symbol(symbol);
        let Some(at) = view.origin.node() else {
            return;
        };
        let scope = view.scope;
        if self.session.core.grammar().rule(at) != "host_requirement"
            || !crate::cst::descendant_tokens(at)
                .take(2)
                .map(|token| token.text.as_str())
                .eq(["requires", "value"])
        {
            self.unsupported(
                symbol,
                "value declaration is not a supported required runtime value",
            );
            return;
        }
        let Some(typed) = view
            .declaration()
            .and_then(|declaration| declaration.declared_type)
        else {
            self.unsupported(symbol, "required runtime value has no declared type");
            return;
        };
        RuntimeChecker::new(self, symbol, scope, environment).typed(typed);
    }
    pub(super) fn is_required_context(&self, symbol: SymbolId) -> bool {
        let view = self.session.core.symbol(symbol);
        view.kind() == Kind::Host
            && view.origin.node().is_some_and(|node| {
                crate::cst::descendant_tokens(node)
                    .take(2)
                    .map(|token| token.text.as_str())
                    .eq(["requires", "context"])
            })
    }
    pub(super) fn check_callable(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        let Some(at) = self.session.core.symbol(symbol).origin.node() else {
            return;
        };
        if self.is_required_context(symbol) {
            let view = self.session.core.symbol(symbol);
            let scope = view.scope;
            let Some(typed) = view.declaration().and_then(|d| d.declared_type) else {
                self.unsupported(symbol, "required context has no declared signature");
                return;
            };
            let Some(term) = self.resolve_type(typed, scope, environment) else {
                return;
            };
            if self.session.store.contains_dependent(term) {
                self.defer_reference(symbol, term, typed, "<required context signature>");
                return;
            }
            let canonical = self.canonical_type(term);
            if let Some((signature, selected_env)) = self.context(canonical) {
                if self.session.core.symbol(signature).kind() == Kind::Signature {
                    let selected_env = if selected_env == self.session.store.empty_environment() {
                        self.session.declaration_environment(signature, environment)
                    } else {
                        selected_env
                    };
                    self.usage_type(symbol, environment, term);
                    self.check(signature, selected_env);
                    if !self.check_failures.contains(&(signature, selected_env))
                        && !self.check_deferred.contains(&(signature, selected_env))
                    {
                        self.context_slots.insert((symbol, environment), term);
                    }
                    return;
                }
            }
            self.unsupported(
                symbol,
                "required context needs an authored signature contract",
            );
            return;
        }
        self.callable_result(symbol, environment, at);
    }
    pub(super) fn callable_result(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
    ) -> Option<TermId> {
        if self.session.core.symbol(symbol).kind() == Kind::BuiltinFunction {
            let name = self.session.core.symbol(symbol).name.as_str();
            let result = match name {
                "present" | "absent" | "matches" => "Boolean",
                "trim" => "Text",
                "length" | "revision" | "transaction_time" => "Integer",
                _ => {
                    self.unsupported(symbol, "builtin runtime result contract is not supported");
                    return None;
                }
            };
            let symbol = self
                .session
                .core
                .intrinsic(result)
                .expect("registered builtin result");
            return Some(self.session.store.intern(crate::templates::Term::Nominal {
                symbol,
                category: crate::templates::Category::Type,
            }));
        }
        let key = (symbol, environment);
        if self.callable_failures.contains_key(&key) || self.check_failures.contains(&key) {
            self.diagnostics.note_cached_failure();
            return None;
        }
        if self.callable_deferred.contains(&key) {
            self.defer_epoch += 1;
            return self.callable_returns.get(&key).copied();
        }
        if self.callable_void.contains(&key) {
            return None;
        }
        if let Some(ty) = self.callable_returns.get(&key) {
            return Some(*ty);
        }
        if self.callable_active.len() >= self.session.store.max_depth {
            let mut diagnostic = error(
                "E_DEPTH",
                "runtime callable dependency depth exceeded",
                self.session
                    .core
                    .scope_file(self.session.core.symbol(symbol).scope),
            );
            (diagnostic.line, diagnostic.column) = position(at);
            self.callable_failures
                .entry(key)
                .or_insert_with(|| std::rc::Rc::new(diagnostic.clone()));
            self.check_failures.insert(key);
            self.diagnostics.record(diagnostic);
            return None;
        }
        if !self.callable_active.insert(key) {
            let mut diagnostic = error(
                "E_RECURSIVE_INFERENCE",
                "recursive inferred return contract",
                self.session
                    .core
                    .scope_file(self.session.core.symbol(symbol).scope),
            );
            (diagnostic.line, diagnostic.column) = position(at);
            self.callable_failures
                .entry(key)
                .or_insert_with(|| std::rc::Rc::new(diagnostic.clone()));
            self.check_failures.insert(key);
            self.diagnostics.record(diagnostic);
            return None;
        }
        let before_errors = self.diagnostics.attempted_epoch();
        let before_deferred = self.defer_epoch;
        let mut result = self.callable_body(symbol, environment, at);
        let failed = self.callable_failures.contains_key(&key)
            || self.check_failures.contains(&key)
            || self.diagnostics.attempted_epoch() != before_errors;
        let deferred = self.callable_deferred.contains(&key) || self.defer_epoch != before_deferred;
        if failed {
            self.check_failures.insert(key);
            self.callable_void.remove(&key);
            self.callable_facts.remove(&key);
            result = None;
        } else if deferred {
            self.callable_deferred.insert(key);
        } else if result.is_none() && !self.callable_void.contains(&key) {
            let mut diagnostic = error(
                "E_RETURN_CONTRACT",
                "callable checking did not produce a resolved return contract",
                self.session
                    .core
                    .scope_file(self.session.core.symbol(symbol).scope),
            );
            (diagnostic.line, diagnostic.column) = position(at);
            self.callable_failures
                .insert(key, std::rc::Rc::new(diagnostic.clone()));
            self.check_failures.insert(key);
            self.diagnostics.record(diagnostic);
        }
        self.callable_active.remove(&key);
        if let Some(ty) = result {
            self.callable_returns.insert(key, ty);
        } else {
            self.callable_returns.remove(&key);
        }
        result
    }
    fn callable_body(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
    ) -> Option<TermId> {
        let view = self.session.core.symbol(symbol);
        let kind = view.kind();
        let scope = view.members().unwrap_or(view.scope);
        let Some(node) = view.origin.node() else {
            return None;
        };
        let declared = view.declaration().and_then(|d| d.declared_type);
        let g = self.session.core.grammar();
        let mut checker = RuntimeChecker::new(self, symbol, scope, environment);
        if !matches!(
            kind,
            Kind::Predicate
                | Kind::Policy
                | Kind::Function
                | Kind::Method
                | Kind::Host
                | Kind::Derived
                | Kind::Operation
                | Kind::Query
                | Kind::Question
        ) {
            checker.fail(at, "E_CALL_KIND", "declaration is not callable");
            return None;
        }
        if let Some(params) = g.first(node, "parameters") {
            if !checker.parameters(params) {
                return None;
            }
        }
        if let Some(thrown) = crate::cst::after_token(node, "throws") {
            checker.typed(thrown)?;
        }
        let declared_result = if let Some(typed) = declared {
            let result = checker.typed(typed)?;
            // Declared signatures break return-inference cycles before checking bodies.
            checker
                .state
                .callable_returns
                .insert((symbol, environment), result);
            if matches!(kind, Kind::Host | Kind::Method | Kind::Function) {
                return Some(checker.finish(result));
            }
            Some(result)
        } else {
            None
        };
        if matches!(kind, Kind::Predicate | Kind::Policy) {
            let boolean = checker.builtin("Boolean");
            checker
                .state
                .callable_returns
                .insert((symbol, environment), boolean);
        }
        let inferred = if matches!(kind, Kind::Predicate | Kind::Policy | Kind::Derived) {
            let body = nodes(node)
                .filter(|n| {
                    !matches!(g.rule(n), "name" | "parameters")
                        && Some(*n as *const Value) != declared.map(|n| n as *const Value)
                })
                .last();
            let Some(body) = body else {
                checker.fail(
                    node,
                    "E_RETURN_CONTRACT",
                    "callable has no return expression",
                );
                return None;
            };
            if matches!(kind, Kind::Predicate | Kind::Policy) {
                checker.expression(body)?;
                checker.builtin("Boolean")
            } else {
                checker.expression(body)?.0
            }
        } else if kind == Kind::Operation {
            let body = g.first(node, "operation_body")?;
            let mut result = None;
            let mut result_role = super::expressions::ExpressionResultRole::DataType;
            let mut valid = true;
            let mut body_children = Vec::new();
            for section in nodes(body) {
                match g.rule(section) {
                    "input_section" => {
                        valid &= checker.parameters(section);
                    }
                    "authority_section" | "require_section" => {
                        for expression in nodes(section) {
                            if let Some((_, root)) = checker.boolean(expression) {
                                body_children.push(root);
                            } else {
                                valid = false;
                            }
                        }
                    }
                    "operation_section" => {
                        if let Some(block) = g.first(section, "result_block") {
                            if let Some((ty, root)) = operation_result(&mut checker, block) {
                                result = Some(ty);
                                result_role = checker.state.runtime_facts[root].result_role;
                                body_children.push(root);
                            } else {
                                valid = false;
                            }
                        } else {
                            checker.fail(section,"E_NATIVE_REPORT_UNSUPPORTED","operation effects/timing/query are not supported by runtime checking");
                            valid = false;
                        }
                    }
                    "result_block" => {
                        if let Some((ty, root)) = operation_result(&mut checker, section) {
                            result = Some(ty);
                            result_role = checker.state.runtime_facts[root].result_role;
                            body_children.push(root);
                        } else {
                            valid = false;
                        }
                    }
                    _ => {
                        checker.fail(
                            section,
                            "E_NATIVE_REPORT_UNSUPPORTED",
                            "operation section is not supported by runtime checking",
                        );
                        valid = false;
                    }
                }
            }
            if !valid {
                return None;
            }
            if let Some(result) = result {
                let (_, root) = checker.fact(body, result, body_children, None, None);
                checker.state.runtime_facts[root].result_role = result_role;
                result
            } else {
                let root = checker.structural_fact(body, body_children);
                checker.finish_void(root);
                return None;
            }
        } else if matches!(kind, Kind::Query | Kind::Question) {
            let body = g.first(node, "read_body")?;
            let mut row = None;
            for section in nodes(body) {
                match g.rule(section) {
                    "authority_section" | "filter_section" => {
                        for condition in nodes(section) {
                            checker.collection_boolean(condition)?;
                        }
                    }
                    "query_block" | "query_selection" | "query_clauses" => {
                        row = Some(checker.relation_query(section, None, &[])?.0);
                    }
                    "depends_clause" => {}
                    _ if crate::cst::has_token(body, "show") => {
                        row = Some(checker.expression(section)?.0);
                    }
                    _ => {
                        checker.fail(
                            section,
                            "E_NATIVE_REPORT_UNSUPPORTED",
                            "unsupported read section",
                        );
                        return None;
                    }
                }
            }
            let Some(row) = row else {
                checker.fail(
                    body,
                    "E_RETURN_CONTRACT",
                    "read body requires a resolved row contract",
                );
                return None;
            };
            checker.finish_read(body);
            checker.list_type(row)
        } else {
            checker.fail(
                node,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "callable body has no supported native return contract",
            );
            return None;
        };
        Some(checker.finish(declared_result.unwrap_or(inferred)))
    }
}
fn operation_result<'a>(
    checker: &mut RuntimeChecker<'_, '_, 'a>,
    block: &'a Value,
) -> Option<(TermId, usize)> {
    let children: Vec<_> = nodes(block).collect();
    if children.len() != 1 {
        checker.fail(
            block,
            "E_NATIVE_REPORT_UNSUPPORTED",
            "result projection/by clauses are not supported",
        );
        return None;
    }
    checker.expression(children[0])
}
