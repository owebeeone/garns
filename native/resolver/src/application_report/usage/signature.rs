//! Signature metadata is resolved from declaration syntax in its actual native
//! environment, rather than inferred from completion/event deduplication.
use super::*;
use crate::cst::{first_text, nodes};

impl State<'_, '_> {
    pub(super) fn usage_label(&mut self, term: TermId) -> String {
        enum Piece {
            Term(TermId),
            Text(String),
        }
        let mut pieces = vec![Piece::Term(term)];
        let mut label = String::new();
        while let Some(piece) = pieces.pop() {
            match piece {
                Piece::Text(text) => label.push_str(&text),
                Piece::Term(term) => {
                    let term = self.session.store.unalias(term);
                    if let Term::Application {
                        family, arguments, ..
                    } = *self.session.store.term(term)
                    {
                        let arguments = self.session.store.elements(arguments).collect::<Vec<_>>();
                        pieces.push(Piece::Text(">".into()));
                        for (index, argument) in arguments.into_iter().enumerate().rev() {
                            pieces.push(Piece::Term(argument));
                            if index != 0 {
                                pieces.push(Piece::Text(", ".into()));
                            }
                        }
                        pieces.push(Piece::Text("<".into()));
                        pieces.push(Piece::Term(family));
                    } else if let Some((symbol, environment)) = self.usage_context(term) {
                        let view = self.session.core.symbol(symbol);
                        label.push_str(&view.name);
                        let arguments = view
                            .formals
                            .iter()
                            .filter_map(|formal| self.session.store.binding(environment, *formal))
                            .collect::<Vec<_>>();
                        if !arguments.is_empty() {
                            pieces.push(Piece::Text(">".into()));
                            for (index, argument) in arguments.into_iter().enumerate().rev() {
                                pieces.push(Piece::Term(argument));
                                if index != 0 {
                                    pieces.push(Piece::Text(", ".into()));
                                }
                            }
                            pieces.push(Piece::Text("<".into()));
                        }
                    } else {
                        label.push_str("<native type>");
                    }
                }
            }
        }
        label
    }

    pub(super) fn usage_signature_in(
        &mut self,
        term: TermId,
        environment: Option<EnvironmentId>,
    ) -> Option<Json> {
        let (symbol, selected_environment) = self.usage_context(term)?;
        let environment = environment.unwrap_or(selected_environment);
        let view = self.session.core.symbol(symbol);
        if !matches!(
            view.kind(),
            Kind::Function
                | Kind::Host
                | Kind::Method
                | Kind::Task
                | Kind::Predicate
                | Kind::Policy
                | Kind::Derived
                | Kind::Operation
                | Kind::Query
                | Kind::Question
                | Kind::Recipe
                | Kind::Workflow
        ) {
            return None;
        }
        let node = view.origin.node()?;
        let name = view.name.clone();
        let scope = view.members().unwrap_or(view.scope);
        let declared = view
            .declaration()
            .and_then(|declaration| declaration.declared_type);
        let grammar = self.session.core.grammar();
        let mut parameters = Vec::new();
        if let Some(params) = grammar.first(node, "parameters") {
            for parameter in
                nodes(params).filter(|parameter| grammar.rule(parameter) == "parameter")
            {
                let mut parts = nodes(parameter);
                let name = first_text(parts.next()?)?.to_owned();
                let typed = parts.next()?;
                let actual = match self.session.resolve_scheduled(typed, scope, environment) {
                    Ok(actual) => actual,
                    Err(diagnostic) => {
                        self.diagnostics.record(diagnostic);
                        return None;
                    }
                };
                parameters.push(json!({"name":name,"label":self.usage_label(actual),"selection":self.describe(actual)}));
            }
        }
        let result = if let Some(typed) = declared {
            match self.session.resolve_scheduled(typed, scope, environment) {
                Ok(actual) => Some(
                    json!({"label":self.usage_label(actual),"selection":self.describe(actual)}),
                ),
                Err(diagnostic) => {
                    self.diagnostics.record(diagnostic);
                    return None;
                }
            }
        } else {
            None
        };
        let mut label = format!(
            "{name}({})",
            parameters
                .iter()
                .map(|parameter| format!(
                    "{}: {}",
                    parameter["name"].as_str().unwrap_or(""),
                    parameter["label"].as_str().unwrap_or("")
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if let Some(result) = &result {
            label.push_str(": ");
            label.push_str(result["label"].as_str().unwrap_or(""));
        }
        Some(json!({"label":label,"parameters":parameters,"result":result}))
    }
}
