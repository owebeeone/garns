//! Field contracts use scheduled schema references and the shared runtime checker.
use super::expressions::RuntimeChecker;
use super::*;
use crate::cst::{after_token, first_text, nodes, position};
use crate::templates::Category;

#[derive(Clone)]
pub(crate) struct FieldFact {
    pub declared_type: TermId,
    pub default_roots: Vec<usize>,
    pub policy_roots: Vec<usize>,
}

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_field(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        let view = self.session.core.symbol(symbol);
        let Some(at) = view.origin.node() else {
            return;
        };
        let scope = view.scope;
        let typed = view
            .declaration()
            .and_then(|declaration| declaration.declared_type);
        let declared_type = typed.and_then(|typed| {
            let term = self.resolve_type(typed, scope, environment)?;
            self.usage_type(symbol, environment, term);
            if self.session.store.contains_dependent(term) {
                if !self.abstract_schema_type(term) {
                    self.defer_reference(symbol, term, typed, "<field type>");
                }
            } else if !matches!(
                self.session.store.category(term),
                Some(Category::Type | Category::Record | Category::Intent)
            ) && !self
                .context(self.canonical_type(term))
                .is_some_and(|(symbol, _)| {
                    self.session.core.symbol(symbol).kind()
                        == crate::declarations::kinds::Kind::Null
                })
            {
                let mut diagnostic = error(
                    "E_SCHEMA_TYPE",
                    "schema field declaration requires a type",
                    self.session.core.scope_file(scope),
                );
                (diagnostic.line, diagnostic.column) = position(typed);
                self.diagnostics.record(diagnostic);
            } else if !self.supported_resource_type_in(term, environment) {
                self.unsupported(
                    symbol,
                    "native report does not yet check this field type contract",
                );
            }
            Some(term)
        });
        if typed.is_none() {
            self.unsupported(symbol, "field has no collected type syntax");
        }
        let mut runtime = RuntimeChecker::new(self, symbol, scope, environment);
        let mut defaults = Vec::new();
        let mut policies = Vec::new();
        for clause in nodes(at) {
            if Some(clause as *const Value) == typed.map(|node| node as *const Value) {
                continue;
            }
            let rule = runtime.state.session.core.grammar().rule(clause);
            if rule == "name" {
                continue;
            }
            check_policy(
                &mut runtime,
                clause,
                &mut defaults,
                &mut policies,
                declared_type,
                0,
            );
        }
        if let Some(declared_type) = declared_type {
            runtime.state.field_facts.insert(
                (symbol, environment),
                FieldFact {
                    declared_type,
                    default_roots: defaults,
                    policy_roots: policies,
                },
            );
        }
    }
}

fn field_expression<'s, 'a>(
    runtime: &mut RuntimeChecker<'_, 's, 'a>,
    at: &'a Value,
    expected: Option<TermId>,
) -> Option<(TermId, usize)> {
    if let Some(expected) = expected {
        runtime.expression_expected(at, expected)
    } else {
        runtime.expression(at)
    }
}

fn check_policy<'s, 'a>(
    runtime: &mut RuntimeChecker<'_, 's, 'a>,
    at: &'a Value,
    defaults: &mut Vec<usize>,
    policies: &mut Vec<usize>,
    expected: Option<TermId>,
    depth: usize,
) {
    if depth >= runtime.state.session.store.max_depth {
        runtime.fail(at, "E_DEPTH", "field policy depth exceeded");
        return;
    }
    let rule = runtime.state.session.core.grammar().rule(at);
    match rule {
        "field_block" => {
            for child in nodes(at) {
                check_policy(runtime, child, defaults, policies, expected, depth + 1);
            }
        }
        "assignment_policy" => {
            if let Some(expression) = after_token(at, "assigned") {
                if let Some((_, root)) = field_expression(runtime, expression, expected) {
                    policies.push(root);
                }
            }
        }
        "field_modifier" => match first_text(at).unwrap_or_default() {
            "default" => {
                if let Some(expression) = after_token(at, "default") {
                    if let Some((_, root)) = field_expression(runtime, expression, expected) {
                        defaults.push(root);
                    }
                }
            }
            "inverse" => {}
            "deletion" => {
                if let Some(policy) = after_token(at, "deletion") {
                    let name = first_text(policy).unwrap_or_default();
                    if !matches!(name, "cascade" | "restrict" | "detach") {
                        runtime.fail(
                            at,
                            "E_DELETE_POLICY",
                            &format!("unregistered deletion policy {name}"),
                        );
                    }
                }
            }
            "link" => {
                for child in nodes(at).collect::<Vec<_>>() {
                    if runtime.state.session.core.grammar().rule(child) == "field_block" {
                        check_policy(runtime, child, defaults, policies, expected, depth + 1);
                    } else if let Some((_, root)) = runtime.expression(child) {
                        policies.push(root);
                    }
                }
            }
            "repair" => {
                if let Some(object) = after_token(at, "repair") {
                    for binding in nodes(object) {
                        if runtime.state.session.core.grammar().rule(binding) != "binding" {
                            continue;
                        }
                        let parts: Vec<_> = nodes(binding).collect();
                        if let Some(head) = parts.first() {
                            if let Some(path) = nodes(head).next() {
                                check_repair_label(runtime, path);
                            }
                        }
                        if let Some(rhs) = parts.get(1) {
                            if let Some((_, root)) = runtime.expression(rhs) {
                                policies.push(root);
                            }
                        }
                    }
                }
            }
            _ => runtime.fail(
                at,
                "E_NATIVE_REPORT_UNSUPPORTED",
                "native field modifier is not checked",
            ),
        },
        _ => {
            if let Some((_, root)) = runtime.expression(at) {
                policies.push(root);
            }
        }
    }
}

fn check_repair_label<'s, 'a>(runtime: &mut RuntimeChecker<'_, 's, 'a>, path: &'a Value) {
    use crate::declarations::model::ScopeRole;
    use crate::declarations::references::{Step, spine};
    let ScopeRole::Owned(owner) = runtime.state.session.core.scope(runtime.scope).role else {
        runtime.fail(
            path,
            "E_NATIVE_REPORT_UNSUPPORTED",
            "repair requires an owning record",
        );
        return;
    };
    let view = runtime.state.session.core.symbol(owner);
    let Some(owner_node) = view.origin.node() else {
        return;
    };
    let owner_scope = view.scope;
    let Some(owner_name) = runtime
        .state
        .session
        .core
        .grammar()
        .first(owner_node, "name")
    else {
        return;
    };
    let Some(mut target) = runtime
        .state
        .resolve(owner_name, owner_scope, runtime.environment)
    else {
        return;
    };
    let Ok(Some(view)) = spine(runtime.state.session.core.grammar(), path) else {
        runtime.fail(
            path,
            "E_STATIC_PATH",
            "repair label requires a static field path",
        );
        return;
    };
    let Some(name) = view.name else {
        return;
    };
    let mut segments = vec![(view.root, name)];
    for step in view.steps {
        match step {
            Step::Member { at, name } => segments.push((at, name)),
            _ => {
                runtime.fail(
                    path,
                    "E_STATIC_PATH",
                    "repair label requires a static field path",
                );
                return;
            }
        }
    }
    for (at, name) in segments {
        // Member lookup is requested on the actual owning record/field type,
        // retaining both its captured environment and member diagnostics.
        if let Some((symbol, selected_env)) = runtime.state.context(target) {
            let symbol = runtime.state.session.core.symbol(symbol);
            if symbol.kind() == crate::declarations::kinds::Kind::Field {
                if let Some(typed) = symbol.declaration().and_then(|d| d.declared_type) {
                    let scope = symbol.scope;
                    let env = if selected_env == runtime.state.session.store.empty_environment() {
                        runtime.environment
                    } else {
                        selected_env
                    };
                    let Some(ty) = runtime.state.resolve_type(typed, scope, env) else {
                        return;
                    };
                    target = ty;
                }
            }
        }
        let result = runtime.state.session.resolve_member_scheduled(
            target,
            name,
            at,
            runtime.scope,
            runtime.environment,
        );
        let Some(member) = runtime.state.observe_resolution(at, runtime.scope, result) else {
            return;
        };
        runtime
            .state
            .usage_edge(runtime.owner, runtime.environment, member, at);
        if runtime.state.session.store.contains_dependent(member) {
            runtime
                .state
                .defer_reference(runtime.owner, member, path, name);
        }
        target = member;
    }
}
