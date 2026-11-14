//! Portable expression trees over checked operand, binding and receiver observations.
use super::*;
use crate::cst::{child_tokens, first_text, has_token};
use crate::declarations::references::spine;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn portable_expression(&mut self, root: usize) -> Option<Json> {
        self.portable_expression_inner(root, true, &mut HashSet::new())
    }

    fn portable_expression_inner(
        &mut self,
        index: usize,
        with_span: bool,
        active: &mut HashSet<usize>,
    ) -> Option<Json> {
        let Some(fact) = self.runtime_facts.get(index).cloned() else {
            self.diagnostics.record(error(
                "E_INTERNAL",
                "checked expression root is missing",
                "<native report>",
            ));
            return None;
        };
        if !active.insert(index) {
            self.resource_error(
                fact.owner,
                fact.syntax,
                "E_INTERNAL",
                "checked expression graph is cyclic",
            );
            return None;
        }
        let result = self.portable_expression_node(index, &fact, with_span, active);
        active.remove(&index);
        result
    }

    fn portable_expression_node(
        &mut self,
        index: usize,
        fact: &super::super::expressions::ExpressionFact<'a>,
        with_span: bool,
        active: &mut HashSet<usize>,
    ) -> Option<Json> {
        let g = self.session.core.grammar();
        let kind = g.rule(fact.syntax);
        let logical = kind == "boolean_sequence"
            && nodes(fact.syntax).any(|node| g.rule(node) == "boolean_operator");
        if matches!(
            kind,
            "boolean_sequence" | "argument" | "grouped" | "ordered_expr" | "filtered_expr"
        ) && !logical
            && fact.children.len() == 1
        {
            return self.portable_expression_inner(fact.children[0], with_span, active);
        }
        let ty = self
            .collection_result_types
            .get(&index)
            .copied()
            .or(fact.result_type)
            .or(fact.reference);
        let Some(mut ty) = ty else {
            self.resource_error(
                fact.owner,
                fact.syntax,
                "E_COLLECTION_EXPRESSION",
                "portable collection expression requires a checked value or namespace reference",
            );
            return None;
        };
        // Legacy collection trees annotate the selected variant occurrence;
        // ordinary runtime facts retain the Enum data type used by graph views.
        if let Some(reference) = fact.reference {
            if self.context(reference).is_some_and(|(symbol, _)| {
                self.session.core.symbol(symbol).kind() == Kind::EnumVariant
            }) {
                ty = reference;
            }
        }
        let value_type = self.describe(ty);
        let mut tree = if matches!(kind, "number" | "string" | "true" | "false" | "null") {
            let text = first_text(fact.syntax).unwrap_or_default();
            let value = match kind {
                "true" => json!(true),
                "false" => json!(false),
                "null" => Json::Null,
                "string" => match serde_json::from_str::<Json>(text) {
                    Ok(value) => value,
                    Err(_) => {
                        self.resource_error(
                            fact.owner,
                            fact.syntax,
                            "E_COLLECTION_EXPRESSION",
                            "string literal has no admitted portable JSON encoding",
                        );
                        return None;
                    }
                },
                _ => {
                    if text.contains(['.', 'e', 'E']) {
                        self.resource_error(
                            fact.owner,
                            fact.syntax,
                            "E_COLLECTION_EXPRESSION",
                            "noninteger numeric literals are not lowered",
                        );
                        return None;
                    }
                    match text.parse::<serde_json::Number>() {
                        Ok(value) => Json::Number(value),
                        Err(_) => {
                            self.resource_error(
                                fact.owner,
                                fact.syntax,
                                "E_COLLECTION_EXPRESSION",
                                "integer literal has no exact portable JSON encoding",
                            );
                            return None;
                        }
                    }
                }
            };
            json!({"kind":"literal","value":value,"value_type":value_type})
        } else if kind == "postfix_part" && has_token(fact.syntax, "(") {
            let Some(callee_root) = fact.children.first().copied() else {
                self.resource_error(
                    fact.owner,
                    fact.syntax,
                    "E_INTERNAL",
                    "checked call has no callee",
                );
                return None;
            };
            let callee_fact = self.runtime_facts[callee_root].clone();
            let Some(callee) = fact.reference.or(callee_fact.reference) else {
                self.resource_error(
                    fact.owner,
                    fact.syntax,
                    "E_INTERNAL",
                    "checked call has no selected callee",
                );
                return None;
            };
            let callee = self.report_selected(callee, fact.role_owner.or(callee_fact.role_owner));
            let mut arguments = Vec::new();
            for argument in fact.children.iter().skip(1) {
                arguments.push(self.portable_expression_inner(*argument, true, active)?);
            }
            json!({"kind":"call","callee":callee,"arguments":arguments,"value_type":value_type})
        } else if kind == "postfix_part" && has_token(fact.syntax, ".") {
            let Some(receiver) = fact.children.first().copied() else {
                self.resource_error(
                    fact.owner,
                    fact.syntax,
                    "E_INTERNAL",
                    "checked member has no receiver",
                );
                return None;
            };
            let Some(member) = fact.reference else {
                self.resource_error(
                    fact.owner,
                    fact.syntax,
                    "E_INTERNAL",
                    "checked member has no selected declaration",
                );
                return None;
            };
            let role = fact.role_owner;
            let member = self.report_selected(member, role);
            let receiver = self.portable_expression_inner(receiver, false, active)?;
            json!({"kind":"member","receiver":receiver,"member":member,"value_type":value_type})
        } else if spine(g, fact.syntax).ok().flatten().is_some() {
            if let Some(child) = fact.children.last() {
                let mut child = self.portable_expression_inner(*child, false, active)?;
                child["value_type"] = value_type;
                child
            } else {
                let view = spine(g, fact.syntax).ok().flatten()?;
                if !view.steps.is_empty() {
                    self.resource_error(
                        fact.owner,
                        fact.syntax,
                        "E_COLLECTION_EXPRESSION",
                        "portable reference steps require checked receiver observations",
                    );
                    return None;
                }
                let name = if kind == "validation_input" {
                    "$"
                } else {
                    view.name
                        .or_else(|| first_text(fact.syntax))
                        .unwrap_or("<local>")
                };
                let field = fact
                    .reference
                    .and_then(|reference| {
                        self.context(reference)
                            .map(|(symbol, _)| (reference, self.session.core.symbol(symbol).kind()))
                    })
                    .filter(|(_, kind)| *kind == Kind::Field);
                if let Some((reference, _)) = field {
                    let role = fact.role_owner;
                    json!({"kind":"reference","symbol":self.report_selected(reference,role),"value_type":value_type})
                } else if fact.local.is_some() {
                    let symbol = self.report_local(fact, name);
                    let mut tree =
                        json!({"kind":"variable","symbol":symbol,"value_type":value_type});
                    if let Some(binding) = fact.reference {
                        tree["binding"] = self.describe(binding);
                    }
                    tree
                } else if let Some(reference) = fact.reference {
                    json!({"kind":"reference","symbol":self.report_selected(reference,fact.role_owner),"value_type":value_type})
                } else {
                    self.resource_error(
                        fact.owner,
                        fact.syntax,
                        "E_INTERNAL",
                        "checked name lacks a local or selected reference",
                    );
                    return None;
                }
            }
        } else if kind == "validation_input" {
            let symbol = self.report_local(fact, "$");
            json!({"kind":"variable","symbol":symbol,"value_type":value_type})
        } else if matches!(
            kind,
            "comparison"
                | "not_expr"
                | "boolean_sequence"
                | "condition_block"
                | "authority_section"
                | "conditional"
                | "list_literal"
                | "set_literal"
        ) {
            let mut operands = Vec::new();
            for operand in &fact.children {
                operands.push(self.portable_expression_inner(*operand, true, active)?);
            }
            let operators = if logical {
                nodes(fact.syntax)
                    .filter(|node| g.rule(node) == "boolean_operator")
                    .filter_map(first_text)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            } else {
                child_tokens(fact.syntax)
                    .map(|token| token.text.clone())
                    .collect()
            };
            json!({"kind":kind,"operators":operators,"operands":operands,"value_type":value_type})
        } else {
            self.resource_error(
                fact.owner,
                fact.syntax,
                "E_COLLECTION_EXPRESSION",
                &format!("portable collection expression is not implemented for {kind}"),
            );
            return None;
        };
        if with_span {
            tree["span"] = expression_span(fact.syntax);
        }
        Some(tree)
    }

    fn report_local(
        &mut self,
        fact: &super::super::expressions::ExpressionFact<'a>,
        name: &str,
    ) -> Json {
        let syntax = fact.local.unwrap_or(fact.syntax);
        let key = LocalKey {
            owner: fact.owner,
            environment: fact.environment,
            syntax: syntax as *const Value as usize,
            name: name.to_owned(),
        };
        if let Some(id) = self.report_locals.get(&key) {
            if let Some(reference) = self.references.get(id) {
                return reference.clone();
            }
        }
        let id = format!("native-local-reference-{}", self.references.len());
        let file = self.session.core.scope_file(fact.scope).to_owned();
        let (line, column) = position(syntax);
        let mut bindings = serde_json::Map::new();
        for (formal, term) in self.report_bindings(fact.environment) {
            let note = self.session.core.note(formal);
            let key = format!(
                "{}:{}:{}:{}",
                note.file, note.line, note.column, note.declaration
            );
            bindings.insert(key, self.describe(term)["reference_id"].clone());
        }
        let instance = self
            .session
            .store
            .environment_instance(fact.environment)
            .map(|instance| vec![format!("{instance:?}")])
            .unwrap_or_default();
        let reference = json!({"reference_id":id,"declaration":format!("{file}:{line}:{column}:{name}"),"name":name,"kind":"local","instance":instance,"arguments":[],"bindings":bindings,"surface":null,"role_owner":null,"provenance":[]});
        self.report_locals.insert(key, id.clone());
        self.references.insert(id, reference.clone());
        reference
    }

    pub(super) fn report_selected(&mut self, term: TermId, _role_owner: Option<TermId>) -> Json {
        // Contextual identity belongs to the checked native term, never to an
        // owner inferred from a receiver's display kind or caller context.
        self.describe(term)
    }
}

fn expression_span(at: &Value) -> Json {
    let span = match at {
        Value::Tree(node) => node.span.or(node.container),
        Value::Token(token) => Some(token.span),
    };
    span.map(|span|json!({"line":span.start.line,"column":span.start.column,"end_line":span.end.line,"end_column":span.end.column})).unwrap_or_else(||json!({}))
}
