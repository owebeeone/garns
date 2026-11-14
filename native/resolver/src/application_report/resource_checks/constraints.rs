//! Refinement bodies type-check over a bound validation input, never execute it.
use super::*;
use crate::cst::{after_token, has_token};

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_data_type(&mut self, symbol: SymbolId, env: EnvironmentId) -> bool {
        let view = self.session.core.symbol(symbol);
        let kind = view.kind();
        if !matches!(kind, Kind::Type | Kind::Intent | Kind::ValueType)
            || kind == Kind::ValueType
                && view
                    .declaration()
                    .is_none_or(|declaration| declaration.declared_type.is_none())
        {
            return false;
        }
        let Some(at) = view.origin.node() else {
            return false;
        };
        let scope = view.scope;
        let local_scope = view.members().unwrap_or(scope);
        let declared = view.declaration().and_then(|d| d.declared_type);
        if self.type_facts.contains_key(&(symbol, env)) {
            return true;
        }
        if !self.type_active.insert((symbol, env)) {
            self.resource_error(
                symbol,
                at,
                "E_ALIAS_CYCLE",
                "cyclic type carrier declaration",
            );
            return true;
        }
        let before = self.diagnostics.attempted_epoch();
        let pending = self.defer_epoch;
        let carrier = declared.and_then(|typed| self.resolve_type(typed, local_scope, env));
        if let Some(carrier) = carrier {
            self.usage_type(symbol, env, carrier);
            if self.session.store.contains_dependent(carrier) {
                if !self.abstract_schema_type(carrier) {
                    self.defer_reference(
                        symbol,
                        carrier,
                        declared.unwrap_or(at),
                        "<refinement carrier>",
                    );
                }
            } else if !self.supported_resource_type_in(carrier, env) {
                let invalid = self.context(carrier).is_some_and(|(selected, _)| {
                    matches!(
                        self.session.core.symbol(selected).kind(),
                        Kind::Module
                            | Kind::World
                            | Kind::Build
                            | Kind::Deployment
                            | Kind::Recipe
                            | Kind::Profile
                            | Kind::Predicate
                            | Kind::Function
                            | Kind::Operation
                            | Kind::Query
                            | Kind::Question
                    )
                });
                if invalid {
                    self.resource_error(
                        symbol,
                        at,
                        "E_SCHEMA_TYPE",
                        "schema type declaration requires a type carrier",
                    );
                } else {
                    self.unsupported(
                        symbol,
                        "native checking for this schema type carrier is not implemented",
                    );
                }
            }
        } else if declared.is_none() {
            self.resource_error(
                symbol,
                at,
                "E_SCHEMA_TYPE",
                "type declaration requires an underlying carrier",
            );
        }
        let mut validation_root = None;
        let mut validator = None;
        if let (Some(carrier), Some(constraint)) = (carrier, after_token(at, "requires")) {
            let start = self.runtime_facts.len();
            let mut checker = RuntimeChecker::new(self, symbol, local_scope, env);
            checker.locals.insert(
                "$".into(),
                LocalSlot {
                    syntax: at,
                    ty: carrier,
                },
            );
            validation_root = checker.expression(constraint).map(|(_, root)| root);
            if let Ok(Some(spine)) = crate::declarations::references::spine(
                checker.state.session.core.grammar(),
                constraint,
            ) {
                if !spine.steps.iter().any(|step| {
                    matches!(step, crate::declarations::references::Step::Runtime { .. })
                }) {
                    validator = checker.state.runtime_facts[start..]
                        .iter()
                        .filter(|fact| fact.owner == symbol && fact.environment == env)
                        .filter_map(|fact| fact.reference)
                        .next();
                }
            }
        }
        if has_token(at, "subset") {
            self.unsupported(
                symbol,
                "native subset membership refinements are not yet checked",
            );
        }
        let existence = self
            .session
            .core
            .grammar()
            .first(at, "existence_block")
            .and_then(|block| {
                descendant_tokens(block)
                    .find(|token| matches!(token.text.as_str(), "governed" | "external"))
            })
            .map(|token| token.text.clone());
        if self.diagnostics.attempted_epoch() == before && self.defer_epoch == pending {
            if let Some(carrier) = carrier {
                self.type_facts.insert(
                    (symbol, env),
                    TypeFact {
                        carrier,
                        validation_root,
                        validator,
                        existence,
                    },
                );
            }
        }
        self.type_active.remove(&(symbol, env));
        true
    }
    pub(super) fn collection_validator(
        &mut self,
        owner: SymbolId,
        symbol: SymbolId,
        env: EnvironmentId,
        carrier: TermId,
        at: &'a Value,
    ) -> Option<Json> {
        let fact = self.type_facts.get(&(symbol, env))?.clone();
        let Some(validator) = fact.validator else {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_CONSTRAINT",
                "nominal data constraints need a unary predicate",
            );
            return None;
        };
        let (selected, selected_env) = self.context(validator)?;
        if !matches!(
            self.session.core.symbol(selected).kind(),
            Kind::Predicate | Kind::Policy | Kind::Function | Kind::Host
        ) {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_CONSTRAINT",
                "nominal data constraints need a unary predicate",
            );
            return None;
        }
        let before = self.diagnostics.attempted_epoch();
        let pending = self.defer_epoch;
        self.check(selected, selected_env);
        if self.diagnostics.attempted_epoch() != before || self.defer_epoch != pending {
            return None;
        }
        self.callable_result(selected, selected_env, at)?;
        let callable = self.callable_facts.get(&(selected, selected_env))?.clone();
        if callable.parameters.len() != 1 {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_CONSTRAINT",
                "nominal data constraints need a unary predicate",
            );
            return None;
        }
        let Some(result) = callable.result_type else {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_TYPE",
                "nominal validators require a Boolean result",
            );
            return None;
        };
        let boolean = RuntimeChecker::new(self, owner, self.session.core.symbol(owner).scope, env)
            .builtin("Boolean");
        if !self.collection_assignable(result, boolean, at, env) {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_TYPE",
                "nominal validators require a Boolean result",
            );
            return None;
        }
        let input = self.resource_shape_type(callable.parameters[0].declared_type, selected_env);
        let carrier = self.resource_shape_type(carrier, env);
        if !self.session.store.equivalent(input, carrier) {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_CONSTRAINT",
                "nominal validator input differs from its carrier",
            );
            return None;
        }
        let helpers = self.collection_helpers(validator, at, &mut HashSet::new());
        Some(json!({"callee":self.describe(validator),"applies_to":"value","helpers":helpers}))
    }

    pub(super) fn collection_helpers(
        &mut self,
        term: TermId,
        at: &'a Value,
        seen: &mut HashSet<TermId>,
    ) -> Vec<Json> {
        if !seen.insert(term) {
            return Vec::new();
        }
        let Some((symbol, env)) = self.context(term) else {
            return Vec::new();
        };
        let kind = self.session.core.symbol(symbol).kind();
        if !matches!(
            kind,
            Kind::Predicate | Kind::Policy | Kind::Function | Kind::Derived | Kind::Host
        ) {
            return Vec::new();
        }
        let before = self.diagnostics.attempted_epoch();
        let pending = self.defer_epoch;
        self.check(symbol, env);
        if self.diagnostics.attempted_epoch() != before || self.defer_epoch != pending {
            return Vec::new();
        }
        self.callable_result(symbol, env, at);
        let Some(fact) = self.callable_facts.get(&(symbol, env)).cloned() else {
            return Vec::new();
        };
        let Some(result_type) = fact.result_type else {
            self.resource_error(
                symbol,
                at,
                "E_COLLECTION_HELPER",
                "scalar collection helpers require a value result",
            );
            return Vec::new();
        };
        let parameters = fact
            .parameters
            .iter()
            .map(|p| json!({"name":p.name,"value_type":self.describe_authored_type(p.declared_type)}))
            .collect::<Vec<_>>();
        let mut helper = json!({"symbol":self.describe(term),"parameters":parameters,"result_type":self.describe(result_type)});
        if kind == Kind::Host {
            helper["host_port"] = json!({"binding_required":true,"pure":true,"implementation_revision_required":true});
        } else if let Some(root) = fact.body_root {
            let scope = self
                .session
                .core
                .symbol(symbol)
                .members()
                .unwrap_or(self.session.core.symbol(symbol).scope);
            let body = self.runtime_facts[root].clone();
            let body_type = {
                let mut checker = RuntimeChecker::new(self, symbol, scope, env);
                checker.collection_expression(root);
                checker.collection_effective_type(root)
            };
            let Some(body_type) = body_type else {
                self.resource_error(
                    symbol,
                    body.syntax,
                    "E_COLLECTION_HELPER",
                    "scalar helper body requires a value result",
                );
                return Vec::new();
            };
            if matches!(kind, Kind::Predicate | Kind::Policy) {
                let boolean = RuntimeChecker::new(self, symbol, scope, env).builtin("Boolean");
                if !self.collection_assignable(body_type, boolean, body.syntax, env) {
                    self.resource_error(
                        symbol,
                        body.syntax,
                        "E_COLLECTION_TYPE",
                        "collection predicate body requires Boolean type",
                    );
                    return Vec::new();
                }
            }
            helper["result_type"] = self.describe(body_type);
            let Some(body) = self.portable_expression(root) else {
                return Vec::new();
            };
            helper["body"] = body;
        }
        let references = self
            .runtime_facts
            .iter()
            .filter(|fact| fact.owner == symbol && fact.environment == env)
            .filter_map(|fact| fact.reference)
            .collect::<Vec<_>>();
        let mut result = vec![helper];
        for nested in references {
            result.extend(self.collection_helpers(nested, at, seen));
        }
        result
    }
}
