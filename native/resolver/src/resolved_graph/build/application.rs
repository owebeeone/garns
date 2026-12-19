//! Selected-world publication uses the already resolved application plan/session.
//! Plain selected records/fields retain component ownership and bindings. Other
//! body forms are explicit unsupported coverage, never fabricated empty output.
use super::*;

impl Builder<'_, '_> {
    pub(super) fn application_graph(
        self,
        targets: Vec<crate::application::Target>,
    ) -> Result<ResolvedGraph, Error> {
        let diagnostics = targets
            .iter()
            .filter_map(|target| target.outcome.as_ref().err().cloned())
            .collect::<Vec<_>>();
        if !diagnostics.is_empty() {
            return Err(semantic(diagnostics));
        }
        self.publish_worlds(
            targets
                .into_iter()
                .flat_map(|t| t.outcome.expect("checked outcomes").worlds),
            false,
        )
    }

    pub(super) fn publish_worlds(
        mut self,
        worlds: impl IntoIterator<Item = TermId>,
        checked: bool,
    ) -> Result<ResolvedGraph, Error> {
        let mut roots = Vec::new();
        let mut seen = map();
        for world in worlds {
            if seen.insert(world, ()).is_some() {
                continue;
            }
            let Term::Component { instance, .. } = *self.session.store.term(world) else {
                return Err(error(
                    "E_INTERNAL",
                    "application plan supplied an uncreated world",
                    None,
                ));
            };
            let key = self.session.store.instance_key(instance);
            let view = self.session.core.symbol(key.declaration);
            let at = view.origin.node().unwrap();
            let grammar = self.session.core.grammar();
            if nodes(at).any(|part| {
                !matches!(
                    grammar.rule(part),
                    "name" | "template_parameters" | "module_body"
                )
            }) {
                return Err(self.unsupported(
                    key.declaration,
                    "selected world body publication is not yet supported",
                ));
            }
            let node = self.component_node(instance)?;
            let declarations = self.component_inventory(instance, checked)?;
            self.nodes[node].view = View::World { declarations };
            let creator = self
                .session
                .store
                .creation_sites(key.creation)
                .next()
                .unwrap();
            roots.push(Root {
                role: "world",
                request: RootRequest {
                    file: self
                        .session
                        .core
                        .scope_file(self.session.core.symbol(creator).scope)
                        .to_owned(),
                    selector: self.nodes[node].path[..self.nodes[node].path.len() - 1].to_vec(),
                },
                declaration: Some(node),
                diagnostics: Vec::new(),
            });
        }
        self.finish(roots)
    }

    fn component_inventory(
        &mut self,
        world: InstanceId,
        checked: bool,
    ) -> Result<Vec<usize>, Error> {
        let mut declarations = Vec::new();
        let mut pending = std::collections::VecDeque::from([(world, 0usize)]);
        let mut visited = std::collections::BTreeSet::new();
        while let Some((instance, depth)) = pending.pop_front() {
            if !visited.insert(instance) {
                continue;
            }
            let key = self.session.store.instance_key(instance);
            if depth >= self.session.store.max_depth {
                return Err(error(
                    "E_CREATION_LIMIT",
                    "selected component closure exceeds the configured depth",
                    origin(&self.session.core, key.declaration),
                ));
            }
            if visited.len() > 1000 {
                return Err(error(
                    "E_ANALYZE_LIMIT",
                    "selected component closure exceeds 1000 references",
                    origin(&self.session.core, key.declaration),
                ));
            }
            let owner = self.component_node(instance)?;
            let view = self.session.core.symbol(key.declaration);
            let at = view.origin.node().unwrap();
            let scope = view.members().unwrap();
            let grammar = self.session.core.grammar();
            self.module_publishable(key.declaration)?;
            let body = grammar.first(at, "module_body").ok_or_else(|| {
                self.unsupported(key.declaration, "selected component has no published body")
            })?;
            for member in nodes(body) {
                let direct = |part| {
                    matches!(
                        grammar.rule(part),
                        "record_decl" | "create_decl" | "resource_decl"
                    )
                };
                let supported = direct(member)
                    || (grammar.is(member, "declaration")
                        && nodes(member).any(direct)
                        && nodes(member).all(|part| {
                            direct(part)
                                || matches!(
                                    grammar.rule(part),
                                    "visibility" | "declaration_modifier"
                                )
                        }));
                if !supported {
                    return Err(self.unsupported(
                        key.declaration,
                        "selected component member is not yet published",
                    ));
                }
            }
            let members = self
                .session
                .core
                .names(scope)
                .iter()
                .map(|(_, symbol)| symbol)
                .filter(|&symbol| {
                    !matches!(self.session.core.symbol(symbol).entity, Entity::Formal(_))
                })
                .collect::<Vec<_>>();
            let environment = self.session.store.component_environment(
                key.environment,
                key.declaration,
                instance,
            );
            for symbol in members {
                match self.session.core.symbol(symbol).kind() {
                    Kind::Record => {
                        let record = self.owned_record(symbol, environment, owner)?;
                        declarations.push(record);
                        if let View::Type { fields } = &self.nodes[record].view {
                            declarations.extend(fields.iter().copied());
                        }
                    }
                    Kind::Target => {
                        declarations.push(self.owned_resource(
                            symbol,
                            environment,
                            owner,
                            checked,
                        )?);
                    }
                    Kind::Instance => {
                        let view = self.session.core.symbol(symbol);
                        let name = self
                            .session
                            .core
                            .grammar()
                            .first(view.origin.node().unwrap(), "name")
                            .unwrap();
                        let term = self
                            .session
                            .resolve_scheduled(name, view.scope, environment)
                            .map_err(|d| semantic(vec![d]))?;
                        let Term::Component {
                            instance: child, ..
                        } = *self.session.store.term(self.session.store.unalias(term))
                        else {
                            return Err(self.unsupported(
                                symbol,
                                "owned creation is not a complete component",
                            ));
                        };
                        let target = self.component_node(child)?;
                        let marker = self.append(symbol, View::Alias { target });
                        self.nodes[marker].path =
                            self.nodes[target].path[..self.nodes[target].path.len() - 1].to_vec();
                        self.nodes[marker].context = Context {
                            role: "creation",
                            identity_owner: Some(owner),
                            definition: self.header(symbol),
                            ..Context::default()
                        };
                        declarations.push(marker);
                        pending.push_back((child, depth + 1));
                    }
                    _ => {
                        return Err(self.unsupported(
                            symbol,
                            "selected component declaration kind is not yet published",
                        ));
                    }
                }
            }
        }
        Ok(declarations)
    }

    fn owned_resource(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
        checked: bool,
    ) -> Result<usize, Error> {
        let view = self.session.core.symbol(symbol);
        let at = view.origin.node().unwrap();
        if !view.formals.is_empty()
            || view
                .declaration()
                .is_none_or(|d| d.modifiers.iter().next().is_some())
        {
            return Err(self.unsupported(symbol, "resource header is not yet published"));
        }
        let scope = view.scope;
        let grammar = self.session.core.grammar();
        let extent = grammar
            .first(at, "resource_extent")
            .ok_or_else(|| self.unsupported(symbol, "resource has no supported extent"))?;
        if nodes(extent).any(|part| !grammar.is(part, "resource_body")) {
            return Err(self.unsupported(
                symbol,
                "resource inheritance or attachment is not yet published",
            ));
        }
        let body = grammar
            .first(extent, "resource_body")
            .ok_or_else(|| self.unsupported(symbol, "resource has no supported body"))?;
        if nodes(body).any(|part| {
            !grammar.is(part, "identity_clause")
                && !(checked && matches!(grammar.rule(part), "unique_clause" | "rule_decl"))
        }) {
            return Err(self.unsupported(symbol, "resource constraints are not yet published"));
        }
        let identities = grammar.named(body, "identity_clause").collect::<Vec<_>>();
        let constraints = nodes(body)
            .filter(|part| !grammar.is(part, "identity_clause"))
            .map(|part| syntax(grammar, part, self.session.core.scope_file(scope)))
            .collect::<Result<Vec<_>, _>>()?;
        if identities.len() > 1 {
            return Err(self.unsupported(
                symbol,
                "multiple resource identity clauses are not yet published",
            ));
        }
        let row_type = if let Some(typed) = crate::cst::after_token(at, "of") {
            let ty = self
                .session
                .resolve_scheduled(typed, scope, environment)
                .map_err(|d| semantic(vec![d]))?;
            let ty = self.session.store.unalias(ty);
            match *self.session.store.term(ty) {
                Term::Nominal { symbol: row, .. }
                    if self.session.core.symbol(row).kind() == Kind::Record =>
                {
                    if self.session.core.symbol(row).scope != scope {
                        return Err(self.unsupported(
                            symbol,
                            "external row declaration publication is not yet connected",
                        ));
                    }
                    Some(self.owned_record(row, environment, owner)?)
                }
                Term::Bound {
                    symbol: row,
                    environment: captured,
                    ..
                } if self.session.core.symbol(row).kind() == Kind::Record => {
                    if self.session.core.symbol(row).scope != scope {
                        return Err(self.unsupported(
                            symbol,
                            "external row declaration publication is not yet connected",
                        ));
                    }
                    Some(self.owned_record(row, captured, owner)?)
                }
                _ => {
                    let Target::Declaration(row) = self.publish_term(ty, symbol)? else {
                        return Err(self.unsupported(symbol, "resource row is not a declaration"));
                    };
                    if !matches!(self.nodes[row].view, View::Type { .. }) {
                        return Err(
                            self.unsupported(symbol, "resource row category is not yet published")
                        );
                    }
                    Some(row)
                }
            }
        } else {
            None
        };
        let mut identity_paths = None;
        if let Some(identity) = identities.first() {
            let listed = grammar.first(identity, "path_list").ok_or_else(|| {
                self.unsupported(
                    symbol,
                    "typed resource identity publication is not yet connected",
                )
            })?;
            let mut paths = Vec::new();
            for path in nodes(listed) {
                let reference = crate::declarations::references::spine(grammar, path)
                    .ok()
                    .flatten()
                    .ok_or_else(|| {
                        self.unsupported(symbol, "resource identity requires a static path")
                    })?;
                let Some(name) = reference.name else {
                    return Err(
                        self.unsupported(symbol, "resource identity requires a named field")
                    );
                };
                let mut parts = vec![name.to_owned()];
                for step in reference.steps {
                    let crate::declarations::references::Step::Member { name, .. } = step else {
                        return Err(self
                            .unsupported(symbol, "resource identity requires a plain field path"));
                    };
                    parts.push(name.to_owned());
                }
                if row_type
                    .and_then(|row| field_path(&self.nodes, row, &parts))
                    .is_none()
                {
                    let (line, column) = crate::cst::position(path);
                    return Err(semantic(vec![Diagnostic {
                        code: "E_MEMBER",
                        message: format!("resource has no field path {}", parts.join(".")),
                        file: self.session.core.scope_file(scope).to_owned(),
                        line,
                        column,
                        related: Vec::new(),
                        source_node: Some(path as *const Value as usize),
                        cycle_origin: None,
                    }]));
                }
                paths.push(parts);
            }
            identity_paths = Some(paths);
        }
        let resource = self.append(
            symbol,
            View::Resource {
                row_type,
                identity_paths,
                constraints,
            },
        );
        self.nodes[resource].path = self.nodes[owner].path[..self.nodes[owner].path.len() - 1]
            .iter()
            .cloned()
            .chain(std::iter::once(self.nodes[resource].name.clone()))
            .collect();
        self.nodes[resource].context = Context {
            role: "owned_resource",
            identity_owner: Some(owner),
            definition: self.header(symbol),
            ..Context::default()
        };
        Ok(resource)
    }

    fn owned_record(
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
        let mut published = Vec::new();
        for field in fields {
            let view = self.session.core.symbol(field);
            let at = view.origin.node().unwrap();
            let declared = view
                .declaration()
                .and_then(|d| d.declared_type)
                .ok_or_else(|| self.unsupported(field, "field has no type"))?;
            let name = self.session.core.grammar().first(at, "name").unwrap();
            if view.kind() != Kind::Field
                || children(at).iter().any(|part| match part {
                    Value::Token(token) => token.text != ":",
                    Value::Tree(_) => !std::ptr::eq(part, name) && !std::ptr::eq(part, declared),
                })
            {
                return Err(self.unsupported(field, "selected field form is not yet published"));
            }
            let scope = view.scope;
            self.work.field_visits += 1;
            self.work.type_requests += 1;
            let ty = self
                .session
                .resolve_scheduled(declared, scope, local)
                .map_err(|d| semantic(vec![d]))?;
            let ty = self.session.store.unalias(ty);
            let (target, captured) = match *self.session.store.term(ty) {
                Term::Nominal { symbol, .. } => (symbol, environment),
                Term::Bound {
                    symbol,
                    environment,
                    ..
                } => (symbol, environment),
                _ => {
                    return Err(
                        self.unsupported(field, "selected field requires unpublished type view")
                    );
                }
            };
            let declared_type = match self.session.core.symbol(target).kind() {
                Kind::BuiltinType if self.session.core.symbol(target).formals.is_empty() => {
                    let Target::Declaration(node) = self.publish_term(ty, field)? else {
                        unreachable!();
                    };
                    node
                }
                Kind::Record
                    if self.session.core.symbol(target).scope
                        == self.session.core.symbol(symbol).scope
                        && self.session.store.environment_instance(captured)
                            == self.session.store.environment_instance(environment) =>
                {
                    self.owned_record_at(target, captured, owner, depth + 1)?
                }
                _ => {
                    return Err(self
                        .unsupported(field, "selected field requires unpublished type category"));
                }
            };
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
        }
        self.nodes[record].view = View::Type { fields: published };
        Ok(record)
    }

    fn component_node(&mut self, instance: InstanceId) -> Result<usize, Error> {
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
        for &site in &sites {
            let at = self.session.core.symbol(site).origin.node().unwrap();
            if nodes(at).any(|part| self.session.core.grammar().is(part, "target_scope_clause")) {
                return Err(self.unsupported(site, "creation attachments are not yet published"));
            }
        }
        self.nodes[node].path = sites
            .iter()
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
                    .map(|item| self.publish_term(item, key.declaration))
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
            bindings.push((formal, self.publish_term(actual, key.declaration)?));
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
        };
        Ok(node)
    }
}

fn syntax(g: crate::cst::Grammar<'_>, node: &Value, file: &str) -> Result<Syntax, Error> {
    let (span, text) = match node {
        Value::Token(t) => (t.span, Some(t.text.clone())),
        Value::Tree(tree) => (
            tree.span
                .ok_or_else(|| error("E_GRAPH_UNSUPPORTED", "missing constraint span", None))?,
            None,
        ),
    };
    let origin = Origin {
        file: file.into(),
        line: span.start.line,
        column: span.start.column,
        end_line: Some(span.end.line),
        end_column: Some(span.end.column),
    };
    let children = children(node)
        .iter()
        .map(|n| syntax(g, n, file))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Syntax {
        kind: g.rule(node).into(),
        text,
        origin,
        children,
    })
}
