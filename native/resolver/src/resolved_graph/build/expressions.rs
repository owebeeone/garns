//! Publication consumes the checked fact arena from the same semantic session.
use super::*;
use crate::application_report::{CheckedFacts, ExpressionFact, ExpressionViewRole};

pub(crate) fn callable_kind(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Predicate
            | Kind::Policy
            | Kind::Query
            | Kind::Question
            | Kind::Derived
            | Kind::Function
            | Kind::Host
            | Kind::Method
            | Kind::Operation
            | Kind::DerivedOperation
            | Kind::BuiltinFunction
    )
}
impl<'a> Builder<'_, 'a> {
    pub(super) fn owned_callable(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        let environment = self.publication_environment(symbol, environment);
        if let Some(&node) = self.callables.get(&(symbol, environment)) {
            return Ok(node);
        }
        let node = self.append(
            symbol,
            View::Callable {
                parameters: Vec::new(),
                body: None,
                implementation_kind: "garns",
            },
        );
        self.callables.insert((symbol, environment), node);
        self.expression_owners.insert((symbol, environment), node);
        self.nodes[node].path = self.nodes[owner].path[..self.nodes[owner].path.len() - 1]
            .iter()
            .cloned()
            .chain(std::iter::once(self.nodes[node].name.clone()))
            .collect();
        self.nodes[node].context = Context {
            role: "owned_callable",
            identity_owner: Some(owner),
            definition: self.header(symbol),
            ..Context::default()
        };
        let facts = self.checked_publication_facts(symbol, environment)?;
        if let Some(&signature) = facts.context_slots.get(&(symbol, environment)) {
            if self.session.core.symbol(symbol).kind() != Kind::Host {
                return Err(self.unsupported(symbol, "context slot is not an authored host"));
            }
            // Retain the actual checked signature declaration without inventing
            // a callable result contract for a required context receiver.
            self.expression_declaration(signature, symbol, environment, owner)?;
            self.nodes[node].view = View::Callable {
                parameters: Vec::new(),
                body: None,
                implementation_kind: "external",
            };
            return Ok(node);
        }
        let fact = facts
            .callables
            .get(&(symbol, environment))
            .ok_or_else(|| self.unsupported(symbol, "callable has no checked publication facts"))?
            .clone();
        let mut locals = map();
        let mut parameters = Vec::new();
        for parameter in &fact.parameters {
            let declared_type =
                self.expression_declaration(parameter.declared_type, symbol, environment, owner)?;
            let index = self.nodes.len();
            let mut path = self.nodes[node].path.clone();
            path.push(parameter.name.clone());
            self.nodes.push(Node {
                name: parameter.name.clone(),
                kind: Kind::Local,
                path,
                origin: self
                    .syntax_origin(parameter.syntax, self.session.core.symbol(symbol).scope),
                view: View::Field { declared_type },
                context: Context {
                    role: "runtime_parameter",
                    identity_owner: Some(node),
                    ..Context::default()
                },
            });
            locals.insert(
                (
                    parameter.syntax as *const Value as usize,
                    parameter.name.clone(),
                ),
                index,
            );
            parameters.push(index);
        }
        
            for (parameter, &node) in fact.parameters.iter().zip(&parameters) {
                if let Some(root) = parameter.default_root {
                    let expression = self.publish_expression_facet(
                        root,
                        &facts,
                        &mut locals,
                        &mut map(),
                        owner,
                        SyntaxIdentity::Facet {
                            owner: node,
                            role: "default",
                            ordinal: 0,
                        },
                    )?;
                    self.field_expressions
                        .entry(node)
                        .or_default()
                        .defaults
                        .push(expression);
                }
            }
        
        let mut published = map();
        let body = fact
            .body_root
            .map(|root| self.publish_expression(root, &facts, &mut locals, &mut published, owner))
            .transpose()?;
        let kind = self.session.core.symbol(symbol).kind();
        let implementation_kind = if kind == Kind::BuiltinFunction {
            "builtin"
        } else if matches!(kind, Kind::Host | Kind::Method | Kind::Function) {
            "external"
        } else {
            "garns"
        };
        self.nodes[node].view = View::Callable {
            parameters,
            body,
            implementation_kind,
        };
        Ok(node)
    }
    pub(super) fn expression_declaration(
        &mut self,
        term: TermId,
        site: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        let _ = owner;
        self.v2_target(term, site, environment)
    }
    pub(super) fn publish_expression(
        &mut self,
        id: usize,
        facts: &CheckedFacts<'a>,
        locals: &mut Map<(usize, String), usize>,
        published: &mut Map<usize, usize>,
        owner: usize,
    ) -> Result<usize, Error> {
        self.publish_expression_identity(id, facts, locals, published, owner, None)
    }
    pub(super) fn publish_expression_facet(
        &mut self,
        id: usize,
        facts: &CheckedFacts<'a>,
        locals: &mut Map<(usize, String), usize>,
        published: &mut Map<usize, usize>,
        owner: usize,
        identity: SyntaxIdentity,
    ) -> Result<usize, Error> {
        self.publish_expression_identity(id, facts, locals, published, owner, Some(identity))
    }
    fn publish_expression_identity(
        &mut self,
        id: usize,
        facts: &CheckedFacts<'a>,
        locals: &mut Map<(usize, String), usize>,
        published: &mut Map<usize, usize>,
        owner: usize,
        identity: Option<SyntaxIdentity>,
    ) -> Result<usize, Error> {
        let root = &facts.expressions[id];
        let annotations: Map<usize, &ExpressionFact<'a>> = facts
            .expressions
            .iter()
            .filter(|fact| fact.owner == root.owner && fact.environment == root.environment)
            .map(|fact| (fact.syntax as *const Value as usize, fact))
            .collect();
        let syntax_owner = *self
            .expression_owners
            .get(&(root.owner, root.environment))
            .ok_or_else(|| {
                self.unsupported(root.owner, "expression body has no published owner")
            })?;
        let mut syntax_nodes = map();
        self.publish_syntax(
            root.syntax,
            root.scope,
            identity.unwrap_or(SyntaxIdentity::Body(syntax_owner)),
            &mut syntax_nodes,
        );
        self.publish_expression_syntax(
            root.syntax,
            root,
            &annotations,
            &syntax_nodes,
            locals,
            published,
            owner,
        )
    }
    fn publish_expression_syntax(
        &mut self,
        at: &'a Value,
        root: &ExpressionFact<'a>,
        annotations: &Map<usize, &ExpressionFact<'a>>,
        syntax_nodes: &Map<usize, usize>,
        locals: &mut Map<(usize, String), usize>,
        published: &mut Map<usize, usize>,
        owner: usize,
    ) -> Result<usize, Error> {
        let key = at as *const Value as usize;
        if let Some(&index) = published.get(&key) {
            return Ok(index);
        }
        let fact = annotations.get(&key).copied();
        let syntax = syntax_nodes[&key];
        let result_type = fact
            .and_then(|fact| fact.result_type.map(|ty| (fact, ty)))
            .map(|(fact, ty)| self.expression_declaration(ty, fact.owner, fact.environment, owner))
            .transpose()?;
        let index = self.expressions.len();
        published.insert(key, index);
        self.expressions.push(ExpressionNode {
            identity_owner: self
                .expression_owners
                .get(&(root.owner, root.environment))
                .copied(),
            syntax,
            result_type,
            children: Vec::new(),
            details: ExpressionDetails::Structural,
        });
        let children = nodes(at)
            .map(|child| {
                self.publish_expression_syntax(
                    child,
                    root,
                    annotations,
                    syntax_nodes,
                    locals,
                    published,
                    owner,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let kind = self.session.core.grammar().rule(at);
        let mut details = if let Some(fact) = fact {
            if kind == "validation_input" {
                let owner = *self
                    .expression_owners
                    .get(&(fact.owner, fact.environment))
                    .ok_or_else(|| {
                        self.unsupported(fact.owner, "validation input has no checked owner")
                    })?;
                ExpressionDetails::ValidationInput(owner)
            } else if fact.view_role == ExpressionViewRole::Structural
                && (fact.reference.is_some() || fact.local.is_some())
                && !matches!(kind, "number" | "null" | "string" | "true" | "false")
            {
                ExpressionDetails::Structural
            } else if let Some(local) = fact.local {
                let name = crate::cst::first_text(fact.syntax)
                    .ok_or_else(|| {
                        self.unsupported(fact.owner, "runtime local occurrence has no name")
                    })?
                    .to_owned();
                let key = (local as *const Value as usize, name.clone());
                let declaration = if let Some(&declaration) = locals.get(&key) {
                    declaration
                } else {
                    let ty = fact.result_type.ok_or_else(|| {
                        self.unsupported(fact.owner, "runtime local has no checked type")
                    })?;
                    let declared_type =
                        self.expression_declaration(ty, fact.owner, fact.environment, owner)?;
                    let local_owner = *self
                        .expression_owners
                        .get(&(fact.owner, fact.environment))
                        .ok_or_else(|| {
                            self.unsupported(fact.owner, "runtime local has no callable owner")
                        })?;
                    let binder = *syntax_nodes
                        .get(&(local as *const Value as usize))
                        .ok_or_else(|| {
                            self.unsupported(
                                fact.owner,
                                "runtime local binder is outside its checked body",
                            )
                        })?;
                    let mut occurrence = Vec::new();
                    let mut syntax_index = binder;
                    while let Some(SyntaxIdentity::Child { parent, ordinal }) =
                        &self.syntax[syntax_index].identity
                    {
                        occurrence.push(*ordinal);
                        syntax_index = *parent;
                    }
                    occurrence.reverse();
                    let root_identity = match &self.syntax[syntax_index].identity {
                        Some(SyntaxIdentity::Facet {
                            owner,
                            role,
                            ordinal,
                        }) => serde_json::json!([role, ordinal, self.nodes[*owner].name]),
                        _ => serde_json::json!(["body"]),
                    };
                    let declaration = self.nodes.len();
                    let mut path = self.nodes[local_owner].path.clone();
                    path.push(name.clone());
                    self.nodes.push(Node {
                        name: name.clone(),
                        kind: Kind::Local,
                        path,
                        origin: self.syntax_origin(local, fact.scope),
                        view: View::Field { declared_type },
                        context: Context {
                            role: "runtime_local",
                            identity_owner: Some(local_owner),
                            definition: Some(
                                serde_json::json!(["local", root_identity, occurrence, name])
                                    .to_string(),
                            ),
                            ..Context::default()
                        },
                    });
                    locals.insert(key, declaration);
                    declaration
                };
                ExpressionDetails::Name(declaration)
            } else if let Some(reference) = fact
                .reference
                .filter(|_| !matches!(kind, "number" | "null" | "string" | "true" | "false"))
            {
                let declaration = if fact.view_role == ExpressionViewRole::Name
                    && matches!(
                        self.session
                            .store
                            .term(self.session.store.unalias(reference)),
                        Term::Constant { .. }
                    ) {
                    let reference_owner = *self
                        .expression_owners
                        .get(&(fact.owner, fact.environment))
                        .ok_or_else(|| {
                            self.unsupported(fact.owner, "constant reference has no checked owner")
                        })?;
                    self.checked_constant_reference(
                        reference,
                        fact.owner,
                        fact.syntax,
                        fact.scope,
                        reference_owner,
                        syntax,
                    )?
                } else {
                    self.expression_declaration(reference, fact.owner, fact.environment, owner)?
                };
                if fact.view_role == ExpressionViewRole::Call {
                    let call = if kind == "postfix_part" {
                        at
                    } else {
                        nodes(at)
                            .filter(|part| {
                                self.session.core.grammar().is(part, "postfix_part")
                                    && crate::cst::has_token(part, "(")
                            })
                            .last()
                            .ok_or_else(|| {
                                self.unsupported(
                                    fact.owner,
                                    "checked call has no authored call suffix",
                                )
                            })?
                    };
                    let argument_nodes = nodes(call).collect::<Vec<_>>();
                    let call_children = if std::ptr::eq(call, at) {
                        children.clone()
                    } else {
                        let call_expression = published[&(call as *const Value as usize)];
                        self.expressions[call_expression].children.clone()
                    };
                    let arguments = argument_nodes
                        .into_iter()
                        .zip(call_children)
                        .map(|(syntax, argument)| {
                            let label = self
                                .session
                                .core
                                .grammar()
                                .first(syntax, "name")
                                .and_then(crate::cst::first_text)
                                .map(str::to_owned);
                            let value = self.expressions[argument]
                                .children
                                .last()
                                .copied()
                                .unwrap_or(argument);
                            (label, value)
                        })
                        .collect();
                    ExpressionDetails::Call {
                        callee: declaration,
                        arguments,
                    }
                } else {
                    ExpressionDetails::Name(declaration)
                }
            } else if matches!(kind, "number" | "null" | "string" | "true" | "false") {
                self.literal_details(at, kind, fact.owner)?
            } else {
                ExpressionDetails::Structural
            }
        } else {
            ExpressionDetails::Structural
        };
        // A terminal authored call belongs to the whole path. Its raw suffix
        // remains a structural child, so visitors dispatch the call only once.
        if fact.is_none()
            && matches!(kind, "path" | "postfix")
            && matches!(details, ExpressionDetails::Structural)
        {
            if let Some(&last) = children.last() {
                if matches!(
                    self.expressions[last].details,
                    ExpressionDetails::Call { .. }
                ) {
                    details = std::mem::replace(
                        &mut self.expressions[last].details,
                        ExpressionDetails::Structural,
                    );
                }
            }
        }
        if matches!(kind, "number" | "null" | "string" | "true" | "false")
            && matches!(details, ExpressionDetails::Structural)
        {
            // Literal payload is lexical evidence even when short-circuiting
            // omitted a runtime type observation for this source occurrence.
            details = self.literal_details(at, kind, root.owner)?;
        }
        self.expressions[index].children = children;
        self.expressions[index].details = details;
        Ok(index)
    }
    fn literal_details(&mut self, at: &Value, kind: &str, owner: SymbolId) -> Result<ExpressionDetails, Error> {
        let spelling = crate::cst::first_text(at).ok_or_else(|| self.unsupported(owner, "literal lacks its source token"))?;
        if matches!(kind, "number" | "null") {
            let literal = if kind == "null" {
                RuntimeLiteral::Null
            } else {
                RuntimeLiteral::parse_number(spelling).map_err(|message| self.unsupported(owner, &message))?
            };
            let index = if let Some(&index) = self.runtime_literal_ids.get(&literal) {
                index
            } else {
                let index = self.runtime_literals.len();
                self.runtime_literals.push(literal.clone());
                self.runtime_literal_ids.insert(literal, index);
                index
            };
            return Ok(ExpressionDetails::RuntimeLiteral(index));
        }
        let constant = match kind {
            "true" => Constant::Boolean(true),
            "false" => Constant::Boolean(false),
            "string" => {
                let text: String = serde_json::from_str(spelling).map_err(|error| self.unsupported(owner, &error.to_string()))?;
                Constant::text(&text).map_err(|error| self.unsupported(owner, &error.to_string()))?
            }
            _ => return Err(self.unsupported(owner, "unsupported literal payload")),
        };
        let index = if let Some(&index) = self.value_ids.get(&constant) {
            index
        } else {
            let index = self.values.len();
            self.values.push(constant.clone());
            self.value_ids.insert(constant, index);
            index
        };
        Ok(ExpressionDetails::Literal(index))
    }
    pub(super) fn syntax_origin(
        &self,
        syntax: &Value,
        scope: crate::declarations::model::ScopeId,
    ) -> Option<Origin> {
        let span = match syntax {
            Value::Tree(tree) => tree.span?,
            Value::Token(token) => token.span,
        };
        Some(Origin {
            file: self.session.core.scope_file(scope).to_owned(),
            line: span.start.line,
            column: span.start.column,
            end_line: Some(span.end.line),
            end_column: Some(span.end.column),
        })
    }
    pub(super) fn publish_syntax(
        &mut self,
        syntax: &Value,
        scope: crate::declarations::model::ScopeId,
        identity: SyntaxIdentity,
        published: &mut Map<usize, usize>,
    ) -> usize {
        // One arena entry per occurrence. Parent identities precede their
        // children, so compact parent/ordinal keys need no copied CST paths.
        let index = self.syntax.len();
        self.syntax.push(SyntaxNode {
            identity: Some(identity),
            kind: self.session.core.grammar().rule(syntax).to_owned(),
            text: match syntax {
                Value::Token(token) => Some(token.text.clone()),
                _ => None,
            },
            children: Vec::new(),
            origin: self.syntax_origin(syntax, scope),
        });
        published.insert(syntax as *const Value as usize, index);
        let children = children(syntax)
            .iter()
            .enumerate()
            .map(|(ordinal, child)| {
                self.publish_syntax(
                    child,
                    scope,
                    SyntaxIdentity::Child {
                        parent: index,
                        ordinal,
                    },
                    published,
                )
            })
            .collect();
        self.syntax[index].children = children;
        index
    }
}
