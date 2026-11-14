//! Selected-world publication uses the already resolved application plan/session.
//! Selected owned records, resources and checked callables retain component
//! ownership and bindings. Unsupported forms fail without fabricated output.
use super::*;

impl Builder<'_, '_> {
    pub(super) fn owned_record(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        self.owned_record_at(symbol, environment, owner, 0)
    }

    fn owned_record_at(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
        depth: usize,
    ) -> Result<usize, Error> {
        let environment = self.session.declaration_environment(symbol, environment);
        if let Some(&node) = self.owned_records.get(&(symbol, environment)) {
            return Ok(node);
        }
        if depth >= self.session.store.max_depth {
            return Err(error(
                "E_GRAPH_LIMIT",
                "record type publication exceeds the configured depth",
                origin(&self.session.core, symbol),
            ));
        }
        let view = self.session.core.symbol(symbol);
        if view.kind() != Kind::Record
            || !view.formals.is_empty()
            || view
                .declaration()
                .is_none_or(|d| d.modifiers.iter().next().is_some())
        {
            return Err(self.unsupported(symbol, "selected record header is not yet published"));
        }
        let at = view.origin.node().unwrap();
        let grammar = self.session.core.grammar();
        let extent = grammar.first(at, "record_extent");
        let body = extent
            .and_then(|extent| grammar.first(extent, "record_body"))
            .or_else(|| grammar.first(at, "record_body"));
        if nodes(at)
            .any(|part| !matches!(grammar.rule(part), "name" | "record_extent" | "record_body"))
            || extent
                .is_some_and(|extent| nodes(extent).any(|part| !grammar.is(part, "record_body")))
            || body.is_none_or(|body| nodes(body).any(|part| !grammar.is(part, "field_decl")))
        {
            return Err(
                self.unsupported(symbol, "selected record requires unsupported publication")
            );
        }
        let members = view.members().unwrap();
        let fields = self
            .session
            .core
            .names(members)
            .iter()
            .map(|(_, symbol)| symbol)
            .collect::<Vec<_>>();
        let record = self.append(symbol, View::Type { fields: Vec::new() });
        self.owned_records.insert((symbol, environment), record);
        self.work.record_visits += 1;
        let mut path = self.nodes[owner].path[..self.nodes[owner].path.len() - 1].to_vec();
        path.push(self.nodes[record].name.clone());
        self.nodes[record].path = path;
        self.nodes[record].context = Context {
            role: "owned_record",
            identity_owner: Some(owner),
            definition: self.header(symbol),
            ..Context::default()
        };
        let local = self
            .session
            .store
            .owned_environment(environment, symbol, Vec::new());
        let checked = self.checked_publication_facts(symbol, environment)?;
        let mut published = Vec::new();
        let mut expression_fields = Vec::new();
        for field in fields {
            let view = self.session.core.symbol(field);
            if view.kind() != Kind::Field {
                return Err(self.unsupported(field, "selected field form is not yet published"));
            }
            self.work.field_visits += 1;
            self.work.type_requests += 1;
            let field_fact = checked.fields.get(&(field, environment)).cloned()
                .ok_or_else(|| self.unsupported(field, "field has no checked publication fact"))?;
            let ty = field_fact.declared_type;
            let ty = self.session.store.unalias(ty);
            let declared_type = 
                self.v2_target(ty, field, local)?
            ;

            let node = self.append(field, View::Field { declared_type });
            self.nodes[node].path = self.nodes[record]
                .path
                .iter()
                .cloned()
                .chain(std::iter::once(self.nodes[node].name.clone()))
                .collect();
            self.nodes[node].context = Context {
                role: "owned_field",
                identity_owner: Some(record),
                definition: self.header(field),
                ..Context::default()
            };
            published.push(node);
            self.v2_register_checked_field(field, environment, node);
            self.expression_owners.insert((field, environment), node);
            expression_fields.push((node, field_fact));
        }
        self.nodes[record].view = View::Type { fields: published };
        for (node, fact) in expression_fields {
            self.publish_checked_field_facets(node, &fact, &checked)?;
        }
        Ok(record)
    }

    pub(super) fn component_node(&mut self, instance: InstanceId) -> Result<usize, Error> {
        if let Some(&node) = self.components.get(&instance) {
            return Ok(node);
        }
        let key = self.session.store.instance_key(instance);
        let node = self.append(key.declaration, View::Base);
        self.components.insert(instance, node);
        let parent = key
            .role_owner
            .map(|owner| self.component_node(owner))
            .transpose()?;
        let mut sites = self
            .session
            .store
            .creation_sites(key.creation)
            .collect::<Vec<_>>();
        sites.reverse();
        self.nodes[node].path = sites.iter()
            .map(|&site| self.session.core.symbol(site).name.clone())
            .chain(std::iter::once(self.nodes[node].name.clone()))
            .collect();
        let definition = self.session.published_component(instance).ok_or_else(|| {
            self.unsupported(
                key.declaration,
                "component has no retained definition snapshot",
            )
        })?;
        let arguments =
            if let Term::Application { arguments, .. } = *self.session.store.term(definition) {
                self.session
                    .store
                    .elements(arguments)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|item| {
                        
                            self.v2_binding_target(item, key.declaration, key.environment)
                        
                    })
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                Vec::new()
            };
        let mut found = map();
        let mut current = Some(key.environment);
        while let Some(environment) = current {
            for &(formal, actual) in self.session.store.bindings(environment) {
                found.entry(formal).or_insert(actual);
            }
            current = self.session.store.parent_environment(environment);
        }
        let mut entries = found.into_iter().collect::<Vec<_>>();
        entries.sort_by_key(|(formal, _)| {
            let view = self.session.core.symbol(*formal);
            (
                self.session.core.scope_file(view.scope).to_owned(),
                origin(&self.session.core, *formal).map(|o| (o.line, o.column)),
                view.name.clone(),
            )
        });
        let mut bindings = Vec::new();
        for (formal, actual) in entries {
            let formal = self.formal(formal);
            let actual = 
                self.v2_binding_target(actual, key.declaration, key.environment)?
            ;
            bindings.push((formal, actual));
        }
        let creation = sites
            .iter()
            .map(|&site| {
                let view = self.session.core.symbol(site);
                serde_json::json!([self.session.core.scope_file(view.scope), self.header(site)])
            })
            .collect::<Vec<_>>();
        self.nodes[node].context = Context {
            role: "component",
            arguments,
            bindings,
            definition: Some(
                serde_json::json!([self.header(key.declaration), creation]).to_string(),
            ),
            identity_owner: parent,
            identity_anchor: None,
        };
        Ok(node)
    }
}
