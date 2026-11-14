//! Publish checked contracts from the same session's reusable semantic facts.
use super::*;
use crate::application_report::CheckedFacts;

impl<'a> Builder<'_, 'a> {
    pub(super) fn publication_environment(&mut self, symbol: SymbolId, environment: EnvironmentId) -> EnvironmentId {
        if !self.session.core.symbol(symbol).formals.is_empty()
            && self.session.store.environment_owner(environment) == Some(symbol) {
            environment
        } else {
            self.session.declaration_environment(symbol, environment)
        }
    }

    /// Compile-time name observations can reference a retained constant rather
    /// than an authored declaration. Preserve that source occurrence as a value
    /// declaration; binding/lookup scalar descriptors remain independently interned.
    pub(super) fn checked_constant_reference(
        &mut self,
        term: TermId,
        site: SymbolId,
        syntax: &Value,
        scope: crate::declarations::model::ScopeId,
        owner: usize,
        syntax_index: usize,
    ) -> Result<usize, Error> {
        let term = self.session.store.unalias(term);
        if !matches!(self.session.store.term(term), Term::Constant { .. }) {
            return Err(self.unsupported(
                site,
                "checked constant reference has no actual constant term",
            ));
        }
        let Target::Value(value) = self.publish_term(term, site)? else {
            return Err(self.unsupported(site, "checked constant reference has no published value"));
        };
        let mut occurrence = Vec::new();
        let mut cursor = syntax_index;
        let (identity_owner, root) = loop {
            let Some(identity) = self
                .syntax
                .get(cursor)
                .and_then(|node| node.identity.as_ref())
            else {
                return Err(self.unsupported(
                    site,
                    "checked constant reference has no semantic syntax identity",
                ));
            };
            match identity {
                SyntaxIdentity::Child { parent, ordinal } => {
                    occurrence.push(*ordinal);
                    cursor = *parent;
                    if occurrence.len() > self.syntax.len() {
                        return Err(self.unsupported(
                            site,
                            "checked constant reference has cyclic syntax identity",
                        ));
                    }
                }
                SyntaxIdentity::Body(root_owner) => {
                    break (*root_owner, serde_json::json!(["body"]));
                }
                SyntaxIdentity::Facet {
                    owner,
                    role,
                    ordinal,
                } => {
                    break (*owner, serde_json::json!(["facet", role, ordinal]));
                }
            }
        };
        occurrence.reverse();
        let definition = serde_json::json!([
            "checked_constant_reference",
            root,
            occurrence,
            format!("{:?}", self.values[value])
        ])
        .to_string();
        let mut path = self.nodes[owner].path.clone();
        path.push("<constant>".into());
        let node = self.nodes.len();
        self.nodes.push(Node {
            name: "<constant>".into(),
            kind: Kind::Value,
            path,
            origin: self.checked_syntax_origin(syntax, scope),
            view: View::Constant { value },
            context: Context {
                role: "checked_constant_reference",
                identity_owner: Some(identity_owner),
                definition: Some(definition),
                ..Context::default()
            },
        });
        Ok(node)
    }

    pub(super) fn checked_publication_facts(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
    ) -> Result<Arc<CheckedFacts<'a>>, Error> {
        if let Some(facts) = self.checked_facts.get(&(symbol, environment)) {
            return Ok(facts.clone());
        }
        let checked =
            crate::application_report::check_for_publication(self.session, symbol, environment);
        if !checked.diagnostics.is_empty() {
            return Err(semantic(checked.diagnostics));
        }
        if !checked.dependent_obligations.is_empty() {
            return Err(
                self.unsupported(symbol, "dependent checked declaration cannot be published")
            );
        }
        let checked = Arc::new(checked);
        for &row in checked.query_rows.keys() {
            self.query_row_sources.entry(row).or_insert_with(|| checked.clone());
        }
        self.checked_facts
            .insert((symbol, environment), checked.clone());
        for &key in checked
            .callables
            .keys()
            .chain(checked.types.keys())
            .chain(checked.relations.keys())
            .chain(checked.resources.keys())
            .chain(checked.fields.keys())
            .chain(checked.context_slots.keys())
            .chain(checked.context_aliases.keys())
            .chain(checked.concepts.keys())
            .chain(checked.opaque_types.iter())
            .chain(checked.interface_types.iter())
            .chain(checked.enum_types.iter())
            .chain(checked.primitives.keys())
            .chain(checked.requirements.keys())
        {
            self.checked_facts
                .entry(key)
                .or_insert_with(|| checked.clone());
        }
        Ok(checked)
    }

    pub(super) fn owned_checked_concept(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        let environment = self.publication_environment(symbol, environment);
        if let Some(&node) = self.checked_declarations.get(&(symbol, environment)) {
            return Ok(node);
        }
        if self.session.core.symbol(symbol).kind() != Kind::Concept {
            return Err(
                self.unsupported(symbol, "concept publication requires a concept declaration")
            );
        }
        let node = self.reserve_checked(symbol, environment, owner, "owned_concept");
        let facts = self.checked_publication_facts(symbol, environment)?;
        let fact = facts
            .concepts
            .get(&(symbol, environment))
            .cloned()
            .ok_or_else(|| self.unsupported(symbol, "concept has no checked condition fact"))?;
        let condition =
            self.publish_expression(fact.condition_root, &facts, &mut map(), &mut map(), owner)?;
        let constant_value = fact
            .constant_value
            .map(|term| {
                let Target::Value(index) = self.publish_term(term, symbol)? else {
                    return Err(self.unsupported(symbol, "checked concept value is not a constant"));
                };
                if !matches!(self.values[index], Constant::Boolean(_)) {
                    return Err(self.unsupported(symbol, "checked concept value is not Boolean"));
                }
                Ok(index)
            })
            .transpose()?;
        self.nodes[node].view = View::Concept {
            condition,
            constant_value,
        };
        Ok(node)
    }

    pub(super) fn owned_checked_type(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        let environment = self.publication_environment(symbol, environment);
        if let Some(&node) = self.checked_declarations.get(&(symbol, environment)) {
            return Ok(node);
        }
        if !matches!(
            self.session.core.symbol(symbol).kind(),
            Kind::Type | Kind::Intent | Kind::Primitive | Kind::Enum | Kind::Format | Kind::ValueType
        ) {
            return Err(self.unsupported(
                symbol,
                "checked type publication requires a type, intent, primitive or enum",
            ));
        }
        let node = self.reserve_checked(symbol, environment, owner, "owned_type");
        let facts = self.checked_publication_facts(symbol, environment)?;
        let kind = self.session.core.symbol(symbol).kind();
        if kind == Kind::Primitive {
            let fact = facts
                .primitives
                .get(&(symbol, environment))
                .ok_or_else(|| {
                    self.unsupported(symbol, "primitive has no checked publication fact")
                })?;
            self.nodes[node].view = if let Some(base) = fact.base {
                View::CheckedType {
                    fields: Vec::new(),
                    base_type: self.expression_declaration(base, symbol, environment, owner)?,
                    requires: Vec::new(),
                }
            } else {
                View::Type { fields: Vec::new() }
            };
            return Ok(node);
        }
        if kind == Kind::Enum {
            if !facts.enum_types.contains(&(symbol, environment)) {
                return Err(
                    self.unsupported(symbol, "nominal type has no checked publication fact")
                );
            }
            self.nodes[node].view = View::Type { fields: Vec::new() };
            return Ok(node);
        }
        let fact = facts
            .types
            .get(&(symbol, environment))
            .cloned()
            .ok_or_else(|| self.unsupported(symbol, "type has no checked carrier fact"))?;
        let base_type = self.expression_declaration(fact.carrier, symbol, environment, owner)?;
        let mut requires = Vec::new();
        if let Some(root) = fact.validation_root {
            requires.push(self.publish_expression(root, &facts, &mut map(), &mut map(), owner)?);
        }
        self.nodes[node].view = View::CheckedType {
            fields: Vec::new(),
            base_type,
            requires,
        };
        Ok(node)
    }

    pub(super) fn owned_checked_resource(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        let environment = self.publication_environment(symbol, environment);
        if let Some(&node) = self.checked_declarations.get(&(symbol, environment)) {
            return Ok(node);
        }
        if self.session.core.symbol(symbol).kind() != Kind::Target {
            return Err(self.unsupported(
                symbol,
                "resource publication requires a checked target declaration",
            ));
        }
        let node = self.reserve_checked(symbol, environment, owner, "owned_resource");
        let facts = self.checked_publication_facts(symbol, environment)?;
        let fact = facts
            .resources
            .get(&(symbol, environment))
            .cloned()
            .ok_or_else(|| self.unsupported(symbol, "resource has no checked publication fact"))?;
        let row_type = fact
            .row_type
            .map(|term| self.expression_declaration(term, symbol, environment, owner))
            .transpose()?;
        let scope = self.session.core.symbol(symbol).scope;
        let mut constraints = Vec::with_capacity(fact.constraints.len());
        for (ordinal, syntax) in fact.constraints.iter().enumerate() {
            constraints.push(self.publish_syntax(
                syntax,
                scope,
                SyntaxIdentity::Facet {
                    owner: node,
                    role: "resource_constraint",
                    ordinal,
                },
                &mut map(),
            ));
        }
        let target_name = fact
            .target_name
            .map(|(term, syntax)| {
                let module = self.expression_declaration(term, symbol, environment, owner)?;
                Ok::<_, Error>(super::super::type_views::Attachment {
                    module,
                    owner_path: self.nodes[node].path.clone(),
                    origin: self.checked_syntax_origin(syntax, scope),
                })
            })
            .transpose()?;
        self.nodes[node].view = View::CheckedResource {
            row_type,
            fields: Vec::new(),
            identity_paths: fact.identity_paths,
            constraints,
            target_name,
        };
        self.publish_resource_owned_fields(node, symbol, environment, &fact.own_fields)?;
        for field in fact.selectable_fields {
            self.v2_target(field, symbol, environment)?;
        }
        // Finalization repeats this after all recursive record bodies finish.
        self.refresh_checked_resource(node, true)?;
        Ok(node)
    }

    pub(super) fn finalize_checked_views(&mut self) -> Result<(), Error> {
        for node in 0..self.nodes.len() {
            if matches!(self.nodes[node].view, View::CheckedResource { .. }) {
                self.refresh_checked_resource(node, false)?;
            }
        }
        Ok(())
    }

    fn refresh_checked_resource(
        &mut self,
        node: usize,
        allow_incomplete: bool,
    ) -> Result<(), Error> {
        let View::CheckedResource { row_type, .. } = self.nodes[node].view else {
            return Ok(());
        };
        let fields =
            super::super::type_views::checked_row_fields(&self.nodes, row_type, allow_incomplete)?;
        let View::CheckedResource { fields: target, .. } = &mut self.nodes[node].view else {
            unreachable!();
        };
        *target = fields;
        Ok(())
    }

    fn checked_syntax_origin(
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

    pub(super) fn reserve_checked(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
        role: &'static str,
    ) -> usize {
        let node = self
            .v2_pending_declaration(symbol, environment)
            .unwrap_or_else(|| self.append(symbol, View::Base));
        self.checked_declarations
            .insert((symbol, environment), node);
        self.expression_owners.insert((symbol, environment), node);
        let mut path =
            self.nodes[owner].path[..self.nodes[owner].path.len().saturating_sub(1)].to_vec();
        path.push(self.nodes[node].name.clone());
        self.nodes[node].path = path;
        self.nodes[node].context = Context {
            role,
            identity_owner: Some(owner),
            definition: self.header(symbol),
            ..Context::default()
        };
        node
    }
}
