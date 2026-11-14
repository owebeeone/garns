//! Typed collection call contracts inspect the shared checked callee and operands.
use super::*;
use crate::cst::has_token;

impl<'r, 's, 'a> RuntimeChecker<'r, 's, 'a> {
    pub(super) fn collection_call(&mut self, index: usize) {
        let fact = self.state.runtime_facts[index].clone();
        let g = self.state.session.core.grammar();
        if g.rule(fact.syntax) != "postfix_part" || !has_token(fact.syntax, "(") {
            return;
        }
        let Some(callee) = fact
            .children
            .first()
            .map(|child| self.state.runtime_facts[*child].clone())
        else {
            return;
        };
        let Some(reference) = callee.reference else {
            self.fail(
                fact.syntax,
                "E_COLLECTION_CALL",
                "collection call requires a retained callee",
            );
            return;
        };
        let Some((symbol, env)) = self.state.context(reference) else {
            self.fail(
                fact.syntax,
                "E_COLLECTION_CALL",
                "collection callee has no declaration",
            );
            return;
        };
        let view = self.state.session.core.symbol(symbol);
        let kind = view.kind();
        let name = view.name.clone();
        let origin = view.origin.node();
        let mut args = Vec::new();
        for index in fact.children.iter().skip(1) {
            let mut arg = self.state.runtime_facts[*index].clone();
            arg.result_type = self.collection_effective_type(*index);
            args.push(arg);
        }
        if nodes(fact.syntax)
            .any(|argument| g.rule(argument) == "argument" && has_token(argument, "="))
        {
            self.fail(
                fact.syntax,
                "E_COLLECTION_CALL",
                "collection helper calls require positional arguments",
            );
        }
        if kind == Kind::BuiltinFunction {
            let arity = match name.as_str() {
                "present" | "absent" | "length" | "trim" => Some(1),
                "matches" => Some(2),
                _ => None,
            };
            if arity != Some(args.len()) {
                self.fail(
                    fact.syntax,
                    "E_COLLECTION_CALL",
                    "builtin has no admitted pure contract or wrong arity",
                );
                return;
            }
            for arg in args {
                let Some(ty) = arg.result_type else {
                    self.fail(
                        arg.syntax,
                        "E_COLLECTION_CALL",
                        "builtin argument requires a value type",
                    );
                    continue;
                };
                let carrier = self.state.resource_shape_type(ty, self.environment);
                let carrier = self
                    .state
                    .context(carrier)
                    .map(|(symbol, _)| self.state.session.core.symbol(symbol).name.clone());
                let allowed = match name.as_str() {
                    "trim" | "matches" => carrier.as_deref() == Some("Text"),
                    "length" => carrier.as_deref().is_some_and(|name| {
                        matches!(name, "Text" | "Bytes" | "list" | "set" | "object")
                    }),
                    _ => true,
                };
                if !allowed {
                    self.fail(
                        arg.syntax,
                        "E_COLLECTION_CALL",
                        "builtin argument has an incompatible type",
                    );
                }
            }
            return;
        }
        let pure_host = kind == Kind::Host
            && origin.is_some_and(|node| {
                descendant_tokens(node)
                    .take(2)
                    .map(|t| t.text.as_str())
                    .collect::<Vec<_>>()
                    == vec!["requires", "pure"]
            });
        if !matches!(
            kind,
            Kind::Predicate | Kind::Policy | Kind::Function | Kind::Derived
        ) && !pure_host
        {
            self.fail(
                fact.syntax,
                "E_COLLECTION_CALL",
                "view calls require a read-only helper or pure port",
            );
            return;
        }
        let environment = if env == self.state.session.store.empty_environment() {
            self.state
                .session
                .declaration_environment(symbol, self.environment)
        } else {
            env
        };
        let Some(signature) = self
            .state
            .callable_facts
            .get(&(symbol, environment))
            .cloned()
        else {
            self.fail(
                fact.syntax,
                "E_COLLECTION_CALL",
                "collection callee signature is not retained",
            );
            return;
        };
        if args.len() != signature.parameters.len() {
            self.fail(
                fact.syntax,
                "E_COLLECTION_CALL",
                "collection calls require exact positional arity",
            );
            return;
        }
        for (arg, parameter) in args.into_iter().zip(signature.parameters) {
            if !arg.result_type.is_some_and(|actual| {
                self.state.collection_assignable(
                    actual,
                    parameter.declared_type,
                    arg.syntax,
                    self.environment,
                )
            }) {
                self.fail(
                    arg.syntax,
                    "E_COLLECTION_TYPE",
                    "collection call argument has an incompatible type",
                );
            }
        }
    }
}
