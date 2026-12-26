//! Selected-world publication uses the already resolved application plan/session.
//! Retain binding context while allocating inherited and shared declarations.
//! Populate expressions only after allocating the selected closure.
use super::*;
use crate::declarations::model::Id;
use std::collections::BTreeMap;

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
        self.checked = checked;
        let mut delayed = Vec::new();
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
            if !checked
                && nodes(at).any(|part| {
                    !matches!(
                        grammar.rule(part),
                        "name" | "template_parameters" | "module_body"
                    )
                })
            {
                return Err(self.unsupported(
                    key.declaration,
                    "selected world body publication is not yet supported",
                ));
            }
            let node = self.component_node(instance)?;
            let declarations = self.component_inventory(instance, checked, &mut delayed)?;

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
        // A query may reference a provider outside the world's inventory.
        // Allocate all checked provider identities before linking any body.
        for provider in std::mem::take(&mut self.retained.providers) {
            if !self.inventory.contains_key(&provider) {
                self.component_inventory(provider, checked, &mut delayed)?;
            }
        }
        // Decide once from the selected inventory, before linking forward references.
        self.retained.selected_operators = !self.retained.arithmetic.is_empty() || !self.retained.constants.is_empty() || self.session.core.operators.iter().any(|&(left, _, _, _)| {
            self.owned.keys().any(|&(symbol, _)| symbol == left)
        });
        if self.retained.selected_operators {
            self.retained.method_inputs.extend(self.retained.operator_inputs.drain());
        }
        self.link_relationships()?;
        // Populate the declaration once, including forward context reads.
        // Its selected type is also the result type at every reading site.
        for &(symbol, bound, owner, node) in &delayed {
            if let Some(&term) = self.retained.data_contexts.get(&(symbol, bound)) {
                let Target::Declaration(declared_type) = self.selected_target(term, symbol, owner)?
                else {
                    return Err(self.unsupported(symbol, "missing data context type"));
                };
                self.nodes[node].view = View::Field { declared_type };
            }
        }
        // A projection may precede its source declaration in the same body.
        delayed.sort_by_key(|&(_, _, _, node)| {
            !matches!(self.nodes[node].kind, Kind::Source | Kind::View)
        });
        for (symbol, bound, owner, node) in delayed {
            self.populate(symbol, bound, owner, node)?;
        }
        if checked {
            let mut records = self.owned_records.iter()
                .map(|(&(symbol, env), &node)| (node, symbol, env))
                .collect::<Vec<_>>();
            records.sort_by_key(|entry| entry.0);
            for (node, symbol, env) in records {
                self.record_rules(symbol, env, node)?;
            }
        }
        self.finish(roots)
    }

    // Do not descend into another record to find a resource. All selected
    // providers have arena identities now, even for cycles and forward references.
    fn link_relationships(&mut self) -> Result<(), Error> {
        for (field, owner, site, edge) in std::mem::take(&mut self.retained.relationship_fields) {
            if edge
                .inverse
                .iter()
                .chain(&edge.deletion)
                .any(|path| !property_path(path))
            {
                return Err(self.unsupported(site, "relationship properties require a static path"));
            }
            let provider = match self.session.store.environment_instance(edge.environment) {
                Some(instance) => self.component_node(instance)?,
                None => owner,
            };
            let target = *self
                .owned
                .get(&(edge.target, provider))
                .ok_or_else(|| self.unsupported(site, "missing checked relationship resource"))?;
            if !matches!(self.nodes[target].view, View::Resource { .. }) {
                return Err(self.unsupported(site, "invalid checked relationship resource"));
            }
            // Both relationship spellings denote the same applied identity
            // type for the same concrete resource, including its owner.
            let declared_type = self.applied_builtin("identity", target)?;
            if let Some(term) = edge.identity_type {
                self.terms.insert(term, Target::Declaration(declared_type));
            }
            self.nodes[field].view = View::Field { declared_type };
            self.nodes[field].facts.relationship = Some(Relationship {
                inverse_order: None,
                target,
                inverse: edge.inverse,
                deletion: edge.deletion,
                optional: edge.optional,
            });
        }
        Ok(())
    }

    // Named bases additionally provide unqualified lookup, using the same
    // owner/provider marker as an explicit sharing edge.
    fn provider_marker(&mut self, symbol: SymbolId, owner: usize, target: usize) -> usize {
        let marker = self.append(symbol, View::Alias { target });
        let name =
            self.nodes[target].path[self.nodes[target].path.len() - 2].clone();
        let mut path = self.nodes[owner].path.clone();
        path.pop();
        path.push(name.clone());
        self.nodes[marker].name = name;
        self.nodes[marker].kind = Kind::Shared;
        self.nodes[marker].path = path;
        self.nodes[marker].context = Context {
            role: "shared",
            identity_owner: Some(owner),
            ..Context::default()
        };
        marker
    }

    fn component_inventory(
        &mut self,
        world: InstanceId,
        checked: bool,
        delayed: &mut Vec<(SymbolId, EnvironmentId, usize, usize)>,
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
            let grammar = self.session.core.grammar();
            self.module_publishable(key.declaration)?;
            let body = grammar.first(at, "module_body").ok_or_else(|| {
                self.unsupported(key.declaration, "selected component has no published body")
            })?;
            for member in nodes(body).filter(|_| !checked) {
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
            let environment = self.session.store.component_environment(
                key.environment,
                key.declaration,
                instance,
            );
            let mut frames = vec![(key.declaration, environment)];
            let mut members = vec![];
            let mut names = std::collections::BTreeSet::new();
            let mut index = 0;
            while index < frames.len() {
                let frame = frames[index];
                index += 1;
                if let Some(bases) = self.retained.bases.get(&frame) {
                    for &base in bases {
                        if !frames.contains(&base) {
                            frames.push(base);
                        }
                    }
                }
                let Some(scope) = self.session.core.symbol(frame.0).members() else {
                    continue;
                };
                for (_, symbol) in self.session.core.names(scope).iter() {
                    let member = self.session.core.symbol(symbol);
                    // Shared edges are emitted below from retained provider facts.
                    if !(checked && member.kind() == Kind::Shared)
                        && !matches!(member.entity, Entity::Formal(_))
                        && names.insert(member.name.clone())
                    {
                        members.push((symbol, frame.1));
                    }
                }
            }
            let shared = self
                .retained
                .terms
                .get(&(key.declaration, environment))
                .cloned()
                .unwrap_or_default();
            // Several inheritance clauses can select the same provider.
            // Its marker identifies the owner/provider edge, not a clause.
            let mut providers = std::collections::BTreeSet::new();
            for (role, term) in shared {
                if role == "shared" {
                    if let Term::Component {
                        instance: provider, ..
                    } = *self.session.store.term(term)
                    {
                        let target = self.component_node(provider)?;
                        if !providers.insert(target) {
                            continue;
                        }
                        let marker = self.provider_marker(key.declaration, owner, target);
                        declarations.push(marker);
                        pending.push_back((provider, depth + 1));
                    } else {
                        return Err(self.unsupported(key.declaration, "invalid shared component"));
                    }
                }
            }
            if let Some(batch) = self.inventory.get(&instance) {
                declarations.extend_from_slice(batch);
                for &child in &batch.clone() {
                    if let View::Alias { target } = self.nodes[child].view
                        && let Some((&child, _)) =
                            self.components.iter().find(|(_, node)| **node == target)
                    {
                        pending.push_back((child, depth + 1));
                    }
                }
                continue;
            }
            let first = declarations.len();
            if checked {
                for &(symbol, bound) in &members {
                    if matches!(
                        self.session.core.symbol(symbol).kind(),
                        Kind::Source
                            | Kind::Primitive
                            | Kind::Signature | Kind::Member | Kind::Policy | Kind::Context
                            | Kind::Trait
                            | Kind::Task
                            | Kind::Value
                            | Kind::Format
                            | Kind::View
                            | Kind::Type
                            | Kind::Enum
                            | Kind::Intent
                            | Kind::ValueType
                            | Kind::Predicate
                            | Kind::Derived
                            | Kind::Host
                            | Kind::Query
                            | Kind::Concept
                            | Kind::Module
                            | Kind::NameAlias
                            | Kind::Coordination
                            | Kind::Workflow
                            | Kind::Operation
                            | Kind::Recipe
                            | Kind::Function
                    ) {
                        let node = self.allocate_owned(symbol, owner);
                        // Nested constructor arguments go through publish_term.
                        // Register the same instance before following any edge.
                        let decl = self.session.core.symbol(symbol);
                        if matches!(decl.kind(), Kind::Enum | Kind::Type | Kind::ValueType)
                            && decl.formals.is_empty() && bound == environment
                        {
                            let term = self.session.store.intern(Term::Bound {
                                symbol, environment: bound, category: crate::templates::Category::Type,
                            });
                            self.terms.insert(term, Target::Declaration(node));
                        }
                    }
                }
            }
            for (symbol, bound) in members {
                let begin = declarations.len();
                let inherited = bound != environment;
                let environment = bound;
                match self.session.core.symbol(symbol).kind() {
                    Kind::Record | Kind::Trait => {
                        let record = self.owned_record(symbol, environment, owner)?;
                        declarations.push(record);
                        if let View::Type { fields } = &self.nodes[record].view {
                            declarations.extend(fields.iter().copied());
                        }
                        if checked && let Some(scope) = self.session.core.symbol(symbol).members() {
                            for member in self
                                .session
                                .core
                                .names(scope)
                                .iter()
                                .map(|(_, m)| m)
                                .collect::<Vec<_>>()
                            {
                                if self.session.core.symbol(member).kind() != Kind::Derived {
                                    continue;
                                }
                                let node = self.allocate_owned(member, owner);
                                self.nodes[node].path = self.nodes[record]
                                    .path
                                    .iter()
                                    .cloned()
                                    .chain(std::iter::once(self.nodes[node].name.clone()))
                                    .collect();
                                self.nodes[node].context.identity_owner = Some(record);
                                declarations.push(node);
                                delayed.push((member, environment, record, node));
                            }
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
                        let term = if checked {
                            self.retained
                                .terms
                                .get(&(symbol, environment))
                                .and_then(|items| items.iter().find(|(role, _)| role == "create"))
                                .map(|(_, t)| *t)
                                .ok_or_else(|| {
                                    self.unsupported(symbol, "missing selected creation")
                                })?
                        } else {
                            self.session
                                .resolve_scheduled(name, view.scope, environment)
                                .map_err(|d| semantic(vec![d]))?
                        };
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
                        let view = self.session.core.symbol(symbol);
                        let named = grammar.is(view.origin.node().unwrap(), "base_spec");
                        let mut path = self.nodes[owner].path.clone();
                        path.pop();
                        path.push(view.name.clone());
                        let direct = &self.nodes[target].path[..self.nodes[target].path.len() - 1];
                        // Repeated diamond paths name the same allocation.
                        // Publish alternate paths as aliases, not creations.
                        if named && path != direct {
                            self.nodes[marker].kind = Kind::NameAlias;
                            self.nodes[marker].path = path;
                        } else {
                            self.nodes[marker].path = direct.to_vec();
                        }
                        self.nodes[marker].context = Context {
                            role: "creation",
                            identity_owner: Some(owner),
                            definition: self.header(symbol),
                            ..Context::default()
                        };
                        declarations.push(marker);
                        if named && providers.insert(target) {
                            let share = self.provider_marker(key.declaration, owner, target);
                            declarations.push(share);
                        }
                        pending.push_back((child, depth + 1));
                    }
                    _ if self.owned.contains_key(&(symbol, owner)) => {
                        let node = self.owned[&(symbol, owner)];
                        declarations.push(node);
                        if matches!(self.nodes[node].kind, Kind::Context | Kind::Signature) {
                            self.evidence_members(symbol, environment, owner, node, &mut declarations, delayed)?;
                        }
                        delayed.push((symbol, environment, owner, node));
                    }
                    _ => {
                        return Err(self.unsupported(
                            symbol,
                            "selected component declaration kind is not yet published",
                        ));
                    }
                }
                if let Some(&node) = declarations.get(begin) {
                    self.owned.insert((symbol, owner), node);
                    if inherited {
                        let bindings = self.captured_bindings(environment, symbol)?;
                        self.nodes[node].context.bindings = bindings;
                    }
                }
            }
            if checked {
                self.requirements(key.declaration, environment, owner, owner)?;
                let batch = declarations[first..].to_vec();
                for &index in &batch {
                    let path = self.nodes[index].path.clone();
                    let mut links = vec![];
                    for n in 1..path.len() {
                        if let Some(attachment) = self.attach(&path[..n])? {
                            links.push(attachment);
                        }
                    }
                    self.nodes[index].facts.scopes = links;
                    if self.nodes[index].kind == Kind::Target {
                        self.nodes[index].facts.target_name = self.attach(&path)?;
                    }
                }
                self.inventory.insert(instance, batch);
            }
        }
        for (marker, label) in
            shared_marker_labels(&self.nodes, &declarations).ok_or_else(|| {
                self.unsupported(
                    self.session.store.instance_key(world).declaration,
                    "missing shared provider path",
                )
            })?
        {
            let node = &mut self.nodes[marker];
            node.path.pop();
            node.path.push(label.clone());
            node.name = label;
        }
        Ok(declarations)
    }

    fn attach(&mut self, path: &[String]) -> Result<Option<Attachment>, Error> {
        let Some((site, t, origin)) = self.retained.attachments.get(path).cloned() else {
            return Ok(None);
        };
        let Target::Declaration(module) = self.publish_term(t, site)? else {
            return Err(self.unsupported(site, "invalid target attachment"));
        };
        Ok(Some(Attachment {
            module,
            path: path.to_vec(),
            origin,
        }))
    }

    pub(super) fn captured_bindings(
        &mut self,
        environment: EnvironmentId,
        site: SymbolId,
    ) -> Result<Vec<(usize, Target)>, Error> {
        let mut current = Some(environment);
        let mut entries = BTreeMap::new();
        while let Some(env) = current {
            for &(formal, actual) in self.session.store.bindings(env) {
                entries.entry(formal.index()).or_insert((formal, actual));
            }
            current = self.session.store.parent_environment(env);
        }
        entries
            .into_values()
            .map(|(formal, actual)| Ok((self.formal(formal), self.publish_term(actual, site)?)))
            .collect()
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
                .is_none_or(|d| !checked && d.modifiers.iter().next().is_some())
        {
            return Err(self.unsupported(symbol, "resource header is not yet published"));
        }
        let scope = view.scope;
        let grammar = self.session.core.grammar();
        let extent = grammar
            .first(at, "resource_extent")
            .ok_or_else(|| self.unsupported(symbol, "resource has no supported extent"))?;
        if nodes(extent).any(|part| {
            !grammar.is(part, "resource_body")
                && !(checked && grammar.is(part, "target_name_clause"))
        }) {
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
                && !(checked
                    && matches!(
                        grammar.rule(part),
                        "unique_clause"
                            | "rule_decl"
                            | "relationship_decl"
                            | "use_field"
                            | "catalogue_decl"
                    ))
        }) {
            return Err(self.unsupported(symbol, "resource constraints are not yet published"));
        }
        let identities = grammar.named(body, "identity_clause").collect::<Vec<_>>();
        // Preserve the explicit prefix in the resource's ordered syntax. An
        // ordinary resource with a missing identity never gains this marker.
        let marker = children(at)
            .iter()
            .find(|part| grammar.is(part, "KW_KEYLESS"));
        if view.is_keyless_resource() != marker.is_some()
            || (marker.is_some() && nodes(body).next().is_some())
        {
            return Err(self.unsupported(symbol, "invalid keyless resource declaration"));
        }
        let constraints = marker
            .into_iter()
            .chain(nodes(body).filter(|part| {
                !grammar.is(part, "identity_clause")
                    || (checked && grammar.first(part, "type_ref").is_some())
            }))
            .map(|part| syntax(grammar, part, self.session.core.scope_file(scope)))
            .collect::<Result<Vec<_>, _>>()?;
        if constraints.iter().any(|clause| {
            matches!(clause.kind.as_str(), "identity_clause" | "relationship_decl" | "use_field")
                && !super::super::import::constraint_shape(clause)
        }) {
            return Err(self.unsupported(symbol, "unsupported resource member syntax"));
        }
        if identities.len() > 1 {
            return Err(self.unsupported(
                symbol,
                "multiple resource identity clauses are not yet published",
            ));
        }
        let row_type = if let Some(typed) = crate::cst::after_token(at, "of") {
            let ty = if checked {
                *self
                    .retained
                    .types
                    .get(&(symbol, environment))
                    .ok_or_else(|| self.unsupported(symbol, "missing retained resource row"))?
            } else {
                self.session
                    .resolve_scheduled(typed, scope, environment)
                    .map_err(|d| semantic(vec![d]))?
            };
            let ty = self.session.store.unalias(ty);
            if let Some(row) = self.record_reference(ty, symbol, environment, owner, 0)? {
                Some(row)
            } else {
                let Target::Declaration(row) = self.publish_term(ty, symbol)? else {
                    return Err(self.unsupported(symbol, "resource row is not a declaration"));
                };
                if !matches!(self.nodes[row].view, View::Type { .. }) {
                    return Err(self.unsupported(symbol, "resource row category is not yet published"));
                }
                Some(row)
            }
        } else {
            None
        };
        if marker.is_some() && !row_type.is_some_and(|row| self.nodes[row].kind == Kind::Record) {
            return Err(self.unsupported(symbol, "keyless resource requires a record row"));
        }
        let mut identity_paths = None;
        if let Some(identity) = identities.first()
            && !(checked && grammar.first(identity, "type_ref").is_some())
        {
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
        // An identity argument can refer to a later resource in this
        // component. Complete the same node that its type already names.
        let resource = self.allocate_owned(symbol, owner);
        self.nodes[resource].view = View::Resource {
            row_type,
            identity_paths,
            constraints,
        };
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

    // Both resource rows and nested fields must follow the checked term.
    // A bound record belongs to its provider, even when the consumer has
    // another instance of the same declaration with identical arguments.
    pub(super) fn record_reference(
        &mut self,
        ty: TermId,
        site: SymbolId,
        environment: EnvironmentId,
        owner: usize,
        depth: usize,
    ) -> Result<Option<usize>, Error> {
        let (symbol, captured) = match *self.session.store.term(ty) {
            Term::Nominal { symbol, .. } => (symbol, environment),
            Term::Bound { symbol, environment, .. } => (symbol, environment),
            Term::Application { .. } if self.checked => {
                let Some(application) = self.session.published_application(ty) else {
                    return Ok(None);
                };
                application
            }
            _ => return Ok(None),
        };
        if self.session.core.symbol(symbol).kind() != Kind::Record {
            return Ok(None);
        }
        let provider = if self.checked {
            self.record_provider(symbol, captured)?
        } else if self.session.core.symbol(symbol).scope == self.session.core.symbol(site).scope
            || self.session.store.environment_instance(captured)
                .is_some_and(|i| Some(i) == self.session.store.environment_instance(environment))
        {
            owner
        } else {
            return Err(self.unsupported(site, "record has no selected provider"));
        };
        let row = self.owned_record_at(symbol, captured, provider, depth)?;
        self.terms.insert(ty, Target::Declaration(row));
        Ok(Some(row))
    }

    pub(super) fn record_provider(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
    ) -> Result<usize, Error> {
        if let Some(instance) = self.session.store.environment_instance(environment) {
            return self.component_node(instance);
        }
        // A module can be used for its types without ever being created.
        // Use its lexical definition and the record's captured bindings,
        // never an unrelated component from the consuming world.
        let scope = self.session.core.symbol(symbol).scope;
        if let crate::declarations::model::ScopeRole::Owned(module) = self.session.core.scope(scope).role
            && self.session.core.symbol(module).kind() == Kind::Module
        {
            return Ok(self.definition(module));
        }
        Err(self.unsupported(symbol, "record has no selected provider"))
    }

    pub(super) fn owned_record(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        self.owned_record_at(symbol, environment, owner, 0)
    }

    pub(super) fn owned_record_at(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
        depth: usize,
    ) -> Result<usize, Error> {
        // The named declaration lives in its enclosing frame. An
        // application additionally binds its own formals in a child frame.
        let formals = &self.session.core.symbol(symbol).formals;
        let generic = !formals.is_empty();
        let applied = formals.iter().any(|&f| self.session.store.binding(environment, f).is_some());
        let symbolic = applied && formals.iter().any(|&f| {
            self.session.store.binding(environment, f)
                .is_some_and(|v| self.session.store.contains_dependent(v))
        });
        let environment = if applied {
            environment
        } else {
            self.session.declaration_environment(symbol, environment)
        };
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
        if !(view.kind() == Kind::Record || (self.checked && view.kind() == Kind::Trait))
            || (generic && !self.checked)
            || view
                .declaration()
                .is_none_or(|d| !self.checked && d.modifiers.iter().next().is_some())
        {
            return Err(self.unsupported(symbol, "selected record header is not yet published"));
        }
        let at = view.origin.node().unwrap();
        let grammar = self.session.core.grammar();
        let extent = grammar.first(at, "record_extent");
        let conformed = extent
            .filter(|_| self.checked)
            .and_then(|node| grammar.first(node, "conformed_record_extent"));
        let body = conformed.or(extent)
            .and_then(|extent| grammar.first(extent, "record_body"))
            .or_else(|| grammar.first(at, "record_body"));
        if nodes(at)
            .any(|part| !matches!(grammar.rule(part), "name" | "record_extent" | "record_body")
                && !(generic && grammar.is(part, "template_parameters"))
                && !(self.checked && matches!(grammar.rule(part), "template_requires_clause" | "template_requires_all_clause")))
            || extent
                .is_some_and(|extent| nodes(extent).any(|part| {
                    !grammar.is(part, "record_body") && !(conformed.is_some()
                        && matches!(grammar.rule(part), "type_ref" | "conformed_record_extent"))
                }))
            || body.is_none_or(|body| {
                nodes(body).any(|part| {
                    // Documentation wraps a single member. Check that member
                    // using the same rules as its undocumented counterpart.
                    let part = if self.checked && grammar.is(part, "record_member") {
                        let mut members = nodes(part);
                        let Some(member) = members.next() else { return true };
                        if members.next().is_some() {
                            return true;
                        }
                        member
                    } else {
                        part
                    };
                    !grammar.is(part, "field_decl")
                        && !(self.checked
                            && matches!(grammar.rule(part), "relationship_decl" | "use_field" | "derived_decl" | "rule_decl" | "change_handler"))
                })
            })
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
            .filter(|field| !matches!(self.session.core.symbol(*field).entity, Entity::Formal(_)))
            .collect::<Vec<_>>();
        let formals = view.formals.clone();
        let mut arguments = Vec::new();
        for formal in formals.into_iter().filter(|_| applied) {
            let actual = self.session.store.binding(environment, formal)
                .ok_or_else(|| self.unsupported(symbol, "missing concrete record argument"))?;
            arguments.push(self.publish_term(actual, symbol)?);
        }
        let record = if self.session.core.symbol(symbol).kind() == Kind::Trait {
            self.allocate_owned(symbol, owner)
        } else {
            self.append(symbol, View::Type { fields: Vec::new() })
        };
        self.owned_records.insert((symbol, environment), record);
        self.work.record_visits += 1;
        let lexical = self.nodes[owner].context.role == "definition";
        let mut path = self.nodes[owner].path.clone();
        if !lexical {
            path.pop();
        }
        path.push(self.nodes[record].name.clone());
        self.nodes[record].path = path;
        self.nodes[record].context = Context {
            role: "owned_record",
            arguments,
            bindings: if applied || lexical { self.captured_bindings(environment, symbol)? } else { Vec::new() },
            identity_owner: Some(owner),
            definition: self.header(symbol),
            ..Context::default()
        };
        let local = if applied {
            environment
        } else {
            self.session.store.owned_environment(environment, symbol, Vec::new())
        };
        let mut published = Vec::new();
        for field in fields {
            let view = self.session.core.symbol(field);
            if self.checked && view.kind() == Kind::Derived {
                continue;
            }
            let at = view.origin.node().unwrap();
            let declared = view
                .declaration()
                .and_then(|d| d.declared_type)
                .ok_or_else(|| self.unsupported(field, "field has no type"))?;
            let name = self.session.core.grammar().first(at, "name").unwrap();
            let relationship = self
                .retained
                .relationships
                .get(&(field, environment))
                .or_else(|| self.retained.relationships.get(&(field, local)))
                .cloned();
            // The checked route already validated the member and retained
            // its type and relationship. Suffixes don't change field identity.
            // The unchecked route supports only plain name/type declarations.
            let supported = if self.checked {
                matches!(grammar.rule(at), "field_decl" | "use_field")
                    || (grammar.is(at, "relationship_decl") && relationship.is_some())
            } else {
                grammar.is(at, "field_decl") && children(at).iter().all(|part| match part {
                    Value::Token(token) => token.text == ":",
                    Value::Tree(_) => std::ptr::eq(part, name) || std::ptr::eq(part, declared),
                })
            };
            if view.kind() != Kind::Field || !supported {
                return Err(self.unsupported(field, "selected field form is not yet published"));
            }
            let scope = view.scope;
            self.work.field_visits += 1;
            self.work.type_requests += 1;
            let ty = if self.checked && symbolic {
                // No concrete analysis exists for this observation. Substitute
                // its actuals in the declaration frame, never in the consumer.
                let original = self.session.resolve_scheduled(declared, scope, local)
                    .map_err(|d| semantic(vec![d]))?;
                library::field_aliases(self.session, original)
            } else if self.checked {
                *self
                    .retained
                    .types
                    .get(&(field, environment))
                    .or_else(|| self.retained.types.get(&(field, local)))
                    .ok_or_else(|| self.unsupported(field, "missing retained field type"))?
            } else {
                self.session
                    .resolve_scheduled(declared, scope, local)
                    .map_err(|d| semantic(vec![d]))?
            };
            let original = ty;
            let ty = self.session.store.unalias(ty);
            let node = if let Some(edge) = relationship {
                let node = self.append(field, View::Base);
                self.retained
                    .relationship_fields
                    .push((node, owner, field, edge));
                node
            } else {
                let declared_type = if let Some(row) =
                    self.record_reference(ty, field, environment, owner, depth + 1)?
                {
                    if self.checked && matches!(self.session.store.term(original), Term::Alias { .. }) {
                        self.field_type(original, field, owner, declared, local, depth)?
                    } else {
                        row
                    }
                } else if self.checked {
                    self.field_type(original, field, owner, declared, local, depth)?
                } else if matches!(*self.session.store.term(ty), Term::Nominal {symbol, ..}
                    if self.session.core.symbol(symbol).kind() == Kind::BuiltinType
                    && self.session.core.symbol(symbol).formals.is_empty())
                {
                    let Target::Declaration(node) = self.publish_term(ty, field)? else {
                        unreachable!();
                    };
                    node
                } else {
                    return Err(self.unsupported(field, "selected field requires unpublished type category"));
                };
                self.append(field, View::Field { declared_type })
            };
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
            self.owned.insert((field, record), node);
            published.push(node);
        }
        self.nodes[record].view = View::Type { fields: published };
        if self.checked {
            self.requirements(symbol, local, owner, record)?;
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
        for &site in sites.iter().filter(|_| !self.checked) {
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

pub(super) fn syntax(
    g: crate::cst::Grammar<'_>,
    node: &Value,
    file: &str,
) -> Result<Syntax, Error> {
    let (span, text) = match node {
        Value::Token(t) => (t.span, Some(t.text.clone())),
        Value::Tree(tree) => (
            tree.span
                .ok_or_else(|| error("E_GRAPH_UNSUPPORTED", "missing constraint span", None))?,
            None,
        ),
    };
    let origin = Origin {
        start: Some(span.start.offset),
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
        start: Some(span.start.offset),
        kind: g.rule(node).into(),
        text,
        origin,
        children,
    })
}
