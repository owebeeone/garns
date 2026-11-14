//! Component v2 publication over one existing scheduler session.
use super::*;
use crate::declarations::model::ScopeRole;
use crate::resolved_graph::components::{
    ComponentEdge, ComponentView, LexicalScope, Lookup, Metadata, WorldMetadata,
};
use crate::templates::Category;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
mod member_views;
mod relation_namespaces;
mod surface_views;

#[derive(Default)]
pub(super) struct State {
    pub metadata: Metadata,
    views: Map<TermId, usize>,
    contexts: Vec<(SymbolId, EnvironmentId, TermId)>,
    declarations: Map<(SymbolId, EnvironmentId), usize>,
    definition_views: Map<(SymbolId, EnvironmentId, Option<usize>), usize>,
    supported: BTreeSet<usize>,
    scalars: Map<usize, usize>,
    processed: usize,
    packs: Map<(PackId, EnvironmentId), usize>,
    builtin_instances: Map<(TermId, EnvironmentId), usize>,
    contextual_fields: Map<(TermId, TermId), usize>,
    surface_processed: BTreeSet<usize>,
    surface_requested: BTreeSet<TermId>,
}
impl<'a> Builder<'_, 'a> {
    pub(super) fn application_graph_v2(
        mut self,
        targets: Vec<crate::application::Target>,
    ) -> Result<ResolvedGraph, Error> {
        let mut roots = Vec::new();
        let mut worlds = Vec::new();
        let mut seen = BTreeSet::new();
        for target in targets {
            let selected = target
                .outcome
                .map_err(|diagnostic| semantic(vec![diagnostic]))?;
            for world in selected.worlds {
                if !seen.insert(world) {
                    continue;
                }
                let view = self.v2_component(world)?;
                let (symbol, environment, _) = self.v2_state.contexts[view];
                // One shared checked arena covers the selected world's admitted
                // closure; specialized publishers consume its retained roots.
                self.checked_publication_facts(symbol, environment)?;
                let node = self.v2_state.metadata.views[view].facade;
                let Term::Component { instance, .. } = *self.session.store.term(world) else {
                    return Err(self
                        .unsupported(self.v2_state.contexts[view].0, "world is not a component"));
                };
                let key = self.session.store.instance_key(instance);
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
                        selector: self.session.store.creation_sites(key.creation)
                            .map(|site| self.session.core.symbol(site).name.clone())
                            .collect::<Vec<_>>().into_iter().rev().collect(),
                    },
                    declaration: Some(node),
                    diagnostics: Vec::new(),
                });
                worlds.push((world, view, node));
            }
        }
        self.v2_fill()?;
        for &(_, view, _) in &worlds {
            self.v2_lexical(view)?;
        }
        self.v2_fill()?;
        self.finalize_checked_views()?;
        for &(world, view, node) in &worlds {
            self.v2_lookups(world, view, node)?;
        }
        self.v2_sync();
        for &(_, view, node) in &worlds {
            let declarations = self.v2_state.metadata.inventory(&self.nodes, view)?;
            self.nodes[node].view = View::World { declarations };
        }
        self.v2_state.metadata.validate(&self.nodes)?;
        self.finish(roots)
    }
    fn v2_fill(&mut self) -> Result<(), Error> {
        // Finish the complete growing underlying namespace closure before a
        // Surface partition snapshots canonical member candidates.
        while self.v2_state.processed < self.v2_state.contexts.len() {
            let view = self.v2_state.processed;
            self.v2_state.processed += 1;
            if self.v2_state.metadata.views[view].role != "surface_projection" {
                self.v2_members(view)?;
            }
        }
        let contexts = self.v2_state.contexts.clone();
        for (symbol, environment, term) in contexts {
            if self.session.core.symbol(symbol).kind() == Kind::Module
                && self.v2_state.surface_requested.insert(term) {
                let source = self.session.core.symbol(symbol);
                let at = source.origin.node().ok_or_else(|| self.unsupported(symbol, "module has no source anchor"))?;
                match self.session.resolve_member_scheduled(term, "Surface", at, source.scope, environment) {
                    Ok(surface) => { self.surface_view(surface, symbol, environment)?; }
                    Err(diagnostic) if diagnostic.code == "E_FAMILY_SURFACE" => {}
                    Err(diagnostic) => return Err(semantic(vec![diagnostic])),
                }
            }
        }
        // An actual pending remainder is inherited through retained base edges;
        // this closes the immutable universe without inventing unknown members.
        let mut parents = vec![Vec::new(); self.v2_state.metadata.views.len()];
        for edge in &self.v2_state.metadata.edges {
            if matches!(edge.role, "owned_base" | "shared_base") {
                parents[edge.target_view].push(edge.source_view);
            }
        }
        let mut pending = self.v2_state.metadata.views.iter().enumerate()
            .filter_map(|(view, metadata)| (metadata.member_lookup_status == "pending").then_some(view))
            .collect::<VecDeque<_>>();
        while let Some(child) = pending.pop_front() {
            for &parent in &parents[child] {
                if self.v2_state.metadata.views[parent].member_lookup_status != "pending" {
                    self.v2_state.metadata.views[parent].member_lookup_status = "pending";
                    pending.push_back(parent);
                }
            }
        }
        let projections = self.v2_state.metadata.views.iter().enumerate()
            .filter_map(|(view, metadata)| (metadata.role == "surface_projection" && !self.v2_state.surface_processed.contains(&view)).then_some(view))
            .collect::<Vec<_>>();
        for view in projections {
            self.surface_namespace_members(view)?;
            self.v2_state.surface_processed.insert(view);
        }
        Ok(())
    }
    pub(super) fn v2_sync(&mut self) {
        let len = self.nodes.len();
        self.v2_state.metadata.owners.resize(len, None);
        self.v2_state
            .metadata
            .reference_links
            .resize(len, Default::default());
        self.v2_state.metadata.declaration_views.resize(len, None);
        self.v2_state.metadata.declaration_views.fill(None);
        for (view, metadata) in self.v2_state.metadata.views.iter().enumerate() {
            self.v2_state.metadata.declaration_views[metadata.facade] = Some(view);
        }
        for index in 0..len {
            self.v2_state.metadata.owners[index] = self.nodes[index].context.identity_owner;
            if self.v2_state.metadata.declaration_views[index].is_none() {
                let mut owner = self.v2_state.metadata.owners[index];
                let mut seen = BTreeSet::new();
                while let Some(current) = owner {
                    if !seen.insert(current) {
                        break;
                    }
                    if let Some(view) = self.v2_state.metadata.declaration_views[current] {
                        self.v2_state.metadata.declaration_views[index] = Some(view);
                        break;
                    }
                    owner = self.nodes[current].context.identity_owner;
                }
            }
        }
        // Source definitions and template descriptors retain definition ownership.
        for (&symbol, &node) in &self.definitions {
            let _ = symbol;
            self.v2_state.metadata.declaration_views[node] = None;
        }
        for (&symbol, &node) in &self.identities {
            if matches!(self.session.core.symbol(symbol).entity, Entity::Formal(_)) {
                self.v2_state.metadata.declaration_views[node] = None;
            }
        }
    }
    fn v2_component(&mut self, term: TermId) -> Result<usize, Error> {
        let term = self.session.store.unalias(term);
        if let Some(&view) = self.v2_state.views.get(&term) {
            return Ok(view);
        }
        let (selected, captured, instance) =
            self.session.component_view_context(term).ok_or_else(|| {
                error(
                    "E_GRAPH_UNSUPPORTED",
                    "component has no retained selected context",
                    None,
                )
            })?;
        let definition = self
            .session
            .published_component(instance)
            .ok_or_else(|| self.unsupported(selected, "component has no primary definition"))?;
        let primary = self.session.store.intern(Term::Component {
            instance,
            definition,
        });
        let canonical = self.component_node(instance)?;
        let is_primary = primary == term;
        if !is_primary {
            self.v2_component(primary)?;
        }
        let environment = self
            .session
            .store
            .component_environment(captured, selected, instance);
        let facade = if is_primary {
            canonical
        } else {
            let facade = self.append(selected, View::Base);
            self.nodes[facade].path = self.nodes[canonical].path
                [..self.nodes[canonical].path.len() - 1]
                .iter()
                .cloned()
                .chain(std::iter::once(self.nodes[facade].name.clone()))
                .collect();
            self.nodes[facade].context = Context {
                role: "base_facade",
                identity_owner: Some(canonical),
                definition: self.header(selected),
                ..Context::default()
            };
            facade
        };
        self.checked_declarations.insert((selected, environment), facade);
        self.expression_owners.insert((selected, environment), facade);
        let source = self.definition(selected);
        let view = self.v2_state.metadata.views.len();
        self.v2_state.views.insert(term, view);
        self.v2_state.contexts.push((selected, environment, term));
        self.v2_state.metadata.views.push(ComponentView {
            role: if is_primary {
                "created_primary"
            } else {
                "owned_base"
            },
            component: Some(canonical),
            facade,
            definition: source,
            bindings: Vec::new(),
            members: Vec::new(),
            edges: Vec::new(),
            lexical_scopes: Vec::new(),
            member_lookup_status: "complete",
            projection_of: None,
            projection_members: Vec::new(),
        });
        self.v2_sync();
        self.v2_state.metadata.declaration_views[facade] = Some(view);
        let bindings = self.v2_bindings(environment, selected)?;
        self.nodes[facade].context.bindings = bindings.clone();
        self.v2_state.metadata.views[view].bindings = bindings;
        Ok(view)
    }
    fn v2_definition(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: Option<usize>,
        source_term: Option<TermId>,
    ) -> Result<usize, Error> {
        // Retain the actual source reference and its authoritative body frame;
        // a Family or pending application must not be replaced with a Bound.
        let source = self.session.core.symbol(symbol);
        let at = source.origin.node().ok_or_else(|| self.unsupported(symbol, "namespace has no source anchor"))?;
        let scope = source.scope;
        let term = if let Some(term) = source_term {
            term
        } else {
            let name = self.session.core.grammar().first(at, "name")
                .ok_or_else(|| self.unsupported(symbol, "namespace has no source name"))?;
            self.session.resolve_scheduled(name, scope, environment)
                .map_err(|diagnostic| semantic(vec![diagnostic]))?
        };
        let Some((actual, environment)) = self.session.declaration_body_context(term, at, scope)
            .map_err(|diagnostic| semantic(vec![diagnostic]))? else {
            return Err(self.unsupported(symbol, "namespace has no retained body context"));
        };
        if actual != symbol {
            return Err(self.unsupported(symbol, "namespace body context selected another declaration"));
        }
        let key = (symbol, environment, owner);
        if let Some(&view) = self.v2_state.definition_views.get(&key) {
            self.v2_state.contexts[view].2 = term;
            self.v2_state.views.insert(term, view);
            return Ok(view);
        }
        let kind = self.session.core.symbol(symbol).kind();
        let facade = if matches!(kind, Kind::Enum | Kind::Signature) {
            let enclosing = owner.unwrap_or_else(|| self.definition(symbol));
            if kind == Kind::Signature {
                self.owned_checked_signature(symbol, environment, enclosing)?
            } else {
                self.owned_checked_type(symbol, environment, enclosing)?
            }
        } else {
            self.append(symbol, View::Base)
        };
        self.nodes[facade].context = Context {
            role: "definition_facade",
            identity_owner: owner,
            definition: self.header(symbol),
            ..Context::default()
        };
        let definition = self.definition(symbol);
        let view = self.v2_state.metadata.views.len();
        self.v2_state.definition_views.insert(key, view);
        self.v2_state.views.insert(term, view);
        self.v2_state.contexts.push((symbol, environment, term));
        self.v2_state.metadata.views.push(ComponentView {
            role: "definition",
            component: None,
            facade,
            definition,
            bindings: Vec::new(),
            members: Vec::new(),
            edges: Vec::new(),
            lexical_scopes: Vec::new(),
            member_lookup_status: "complete",
            projection_of: None,
            projection_members: Vec::new(),
        });
        self.v2_sync();
        self.v2_state.metadata.declaration_views[facade] = Some(view);
        let bindings = self.v2_bindings(environment, symbol)?;
        self.nodes[facade].context.bindings = bindings.clone();
        self.v2_state.metadata.views[view].bindings = bindings;
        Ok(view)
    }
    fn v2_bindings(
        &mut self,
        environment: EnvironmentId,
        site: SymbolId,
    ) -> Result<Vec<(usize, Target)>, Error> {
        let mut bindings = BTreeMap::new();
        let mut current = Some(environment);
        while let Some(env) = current {
            for &(formal, actual) in self.session.store.bindings(env) {
                bindings.entry(formal).or_insert(actual);
            }
            current = self.session.store.parent_environment(env);
        }
        let mut result = Vec::new();
        for (formal, actual) in bindings {
            let formal = self.formal(formal);
            result.push((formal, self.v2_binding_target(actual, site, environment)?));
        }
        Ok(result)
    }
    pub(super) fn v2_binding_target(
        &mut self,
        term: TermId,
        site: SymbolId,
        environment: EnvironmentId,
    ) -> Result<Target, Error> {
        let term = self.session.store.unalias(term);
        match *self.session.store.term(term) {
            Term::Constant { .. } => self.publish_term(term, site),
            Term::Pack(pack) => {
                if let Some(&pack) = self.v2_state.packs.get(&(pack, environment)) {
                    return Ok(Target::Pack(pack));
                }
                let index = self.packs.len();
                self.packs.push(Vec::new());
                self.v2_state.packs.insert((pack, environment), index);
                let actuals = self.session.store.elements(pack).collect::<Vec<_>>();
                let items = actuals
                    .into_iter()
                    .map(|actual| self.v2_binding_target(actual, site, environment))
                    .collect::<Result<Vec<_>, _>>()?;
                self.packs[index] = items;
                Ok(Target::Pack(index))
            }
            Term::Variable { symbol, .. } | Term::FamilyVariable { symbol, .. } => {
                Ok(Target::Declaration(self.formal(symbol)))
            }
            _ => self
                .v2_target(term, site, environment)
                .map(Target::Declaration),
        }
    }
    fn v2_members(&mut self, view: usize) -> Result<(), Error> {
        let (selected, environment, term) = self.v2_state.contexts[view];
        let facade = self.v2_state.metadata.views[view].facade;
        if matches!(self.nodes[facade].view, View::Relation { .. } | View::CheckedResource { .. }) {
            return self.relation_namespace_members(view);
        }
        let symbol = self.session.core.symbol(selected);
        let Some(scope) = symbol.members() else {
            return Ok(());
        };
        let at = symbol.origin.node();
        if let Some(at) = at {
            self.session
                .composition_scheduled(term, at, symbol.scope)
                .map_err(|diagnostic| semantic(vec![diagnostic]))?;
            self.v2_state.metadata.views[view].member_lookup_status = match self.session.namespace_status(term) {
                Some(crate::templates::NamespaceStatus::Complete) => "complete",
                Some(crate::templates::NamespaceStatus::Pending(_)) => "pending",
                None => return Err(self.unsupported(selected, "namespace has no completed status fact")),
            };
            let edges = self
                .session
                .completed_composition_edges(term)
                .unwrap_or(&[])
                .to_vec();
            for edge in edges {
                let target = self.v2_view_term(edge.target, facade)?;
                let edge_index = self.v2_state.metadata.edges.len();
                self.v2_state.metadata.edges.push(ComponentEdge {
                    source_view: view,
                    target_view: target,
                    role: if edge.shared {
                        "shared_base"
                    } else {
                        "owned_base"
                    },
                    alias: edge.alias,
                    visibility: edge.visibility.as_str(),
                    origin: origin(&self.session.core, selected),
                    binding_formal: None,
                });
                self.v2_state.metadata.views[view].edges.push(edge_index);
            }
        }
        let members = self
            .session
            .core
            .names(scope)
            .iter()
            .map(|(_, symbol)| symbol)
            .collect::<Vec<_>>();
        for member in members {
            let node =
                self.v2_symbol(
                    member,
                    environment,
                    Some(facade),
                    self.v2_state.metadata.views[view].component.is_some()
                        || self
                            .session
                            .core
                            .symbol(selected)
                            .formals
                            .iter()
                            .all(|&formal| {
                                self.session.store.binding(environment, formal).is_some_and(
                                    |actual| !self.session.store.contains_dependent(actual),
                                )
                            }),
                )?;
            self.v2_state.metadata.views[view].members.push(node);
            if self.session.core.symbol(member).kind() == Kind::Instance {
                if let View::Alias { target } = self.nodes[node].view {
                    if let Some(target_view) = self.v2_state.metadata.namespace_view(target) {
                        // This authored creation belongs to this exact selected
                        // body, including a bound inherited base facade.
                        self.nodes[target].context.identity_owner = Some(facade);
                        self.v2_state.metadata.owners[target] = Some(facade);
                        let edge = self.v2_state.metadata.edges.len();
                        self.v2_state.metadata.edges.push(ComponentEdge {
                            source_view: view,
                            target_view: target_view,
                            role: "owned_creation",
                            alias: None,
                            visibility: self.session.core.symbol(member).visibility.as_str(),
                            origin: origin(&self.session.core, member),
                            binding_formal: None,
                        });
                        self.v2_state.metadata.views[view].edges.push(edge);
                    }
                }
            }
        }
        self.v2_sync();
        Ok(())
    }
    fn v2_view_term(&mut self, term: TermId, owner: usize) -> Result<usize, Error> {
        let term = self.session.store.unalias(term);
        if let Some(&view) = self.v2_state.views.get(&term) {
            return Ok(view);
        }
        if matches!(self.session.store.term(term), Term::Component { .. }) {
            return self.v2_component(term);
        }
        let (symbol, environment) = self.v2_term_symbol(term).ok_or_else(|| {
            error(
                "E_GRAPH_UNSUPPORTED",
                "namespace term has no selected definition",
                None,
            )
        })?;
        let target_owner = match self
            .session
            .core
            .scope(self.session.core.symbol(symbol).scope)
            .role
        {
            ScopeRole::Owned(lexical) => self
                .v2_state
                .contexts
                .iter()
                .enumerate()
                .find(|(_, context)| context.0 == lexical && context.1 == environment)
                .map(|(view, _)| self.v2_state.metadata.views[view].facade),
            _ => None,
        };
        let _ = owner;
        self.v2_definition(symbol, environment, target_owner, Some(term))
    }
    fn v2_term_symbol(&self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        match *self.session.store.term(term) {
            Term::Nominal { symbol, .. } => Some((symbol, self.session.store.empty_environment())),
            Term::Bound {
                symbol,
                environment,
                ..
            }
            | Term::Family {
                symbol,
                environment,
                ..
            } => Some((symbol, environment)),
            Term::Declared { reference, .. } | Term::Alias { reference, .. } => {
                self.v2_term_symbol(reference)
            }
            Term::Application { .. } => self.session.published_application(term),
            _ => None,
        }
    }
    pub(super) fn v2_cached_declaration(&mut self, symbol: SymbolId, environment: EnvironmentId) -> Option<usize> {
        if let Some(&node) = self.checked_declarations.get(&(symbol, environment)).or_else(|| self.v2_state.declarations.get(&(symbol, environment))) {
            return Some(node);
        }
        let environment = self.publication_environment(symbol, environment);
        self.checked_declarations.get(&(symbol, environment)).or_else(|| self.v2_state.declarations.get(&(symbol, environment))).copied()
    }
    pub(super) fn v2_pending_declaration(
        &self,
        symbol: SymbolId,
        environment: EnvironmentId,
    ) -> Option<usize> {
        self.v2_state
            .declarations
            .get(&(symbol, environment))
            .copied()
            .filter(|&node| {
                self.nodes[node].context.role == "lexical_descriptor"
                    && matches!(self.nodes[node].view, View::Base)
            })
    }

    pub(super) fn v2_register_checked_field(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        node: usize,
    ) {
        let environment = self.session.declaration_environment(symbol, environment);
        self.v2_state
            .declarations
            .insert((symbol, environment), node);
    }

    fn v2_symbol(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: Option<usize>,
        body: bool,
    ) -> Result<usize, Error> {
        let environment = if body
            && (matches!(
                self.session.core.symbol(symbol).kind(),
                Kind::Module | Kind::World
            ) || !self.session.core.symbol(symbol).formals.is_empty())
            && self.session.store.environment_owner(environment) == Some(symbol)
        {
            environment
        } else {
            self.session.declaration_environment(symbol, environment)
        };
        if let Some(&node) = self.v2_state.declarations.get(&(symbol, environment)) {
            if !body || self.v2_pending_declaration(symbol, environment).is_none() {
                return Ok(node);
            }
        }
        let source = self.session.core.symbol(symbol);
        let kind = source.kind();
        if matches!(source.entity, Entity::Formal(_)) {
            let node = self.formal(symbol);
            self.v2_state
                .declarations
                .insert((symbol, environment), node);
            return Ok(node);
        }
        let actual_owner = match owner {
            Some(owner) => owner,
            None if body
                && (matches!(
                    kind,
                    Kind::Record
                        | Kind::Target
                        | Kind::Type
                        | Kind::Intent
                        | Kind::Concept
                        | Kind::Primitive
                        | Kind::Format
                        | Kind::ValueType
                        | Kind::Context
                        | Kind::Trait
                ) || super::expressions::callable_kind(kind)) =>
            {
                self.definition(symbol)
            }
            None => usize::MAX,
        };
        let node = match kind {
            Kind::Module | Kind::World | Kind::Enum | Kind::Signature => {
                let view = self.v2_definition(symbol, environment, owner, None)?;
                self.v2_state.metadata.views[view].facade
            }
            Kind::EnumVariant => {
                let node = self.append(symbol, View::Base);
                self.nodes[node].context = Context {
                    role: "enum_variant",
                    identity_owner: owner,
                    definition: self.header(symbol),
                    ..Context::default()
                };
                node
            }
            Kind::Null => self
                .identities
                .get(&symbol)
                .copied()
                .unwrap_or_else(|| self.insert(symbol, View::Base)),
            Kind::BuiltinFunction => {
                let node = self.append(
                    symbol,
                    View::Callable {
                        parameters: Vec::new(),
                        body: None,
                        implementation_kind: "builtin",
                    },
                );
                self.v2_state.supported.insert(node);
                node
            }
            Kind::RepresentationCatalogue | Kind::Replica | Kind::Projection if body => {
                self.checked_publication_facts(symbol, environment)?;
                let node = self
                    .v2_pending_declaration(symbol, environment)
                    .unwrap_or_else(|| self.append(symbol, View::Base));
                self.nodes[node].context = Context {
                    role: "checked_declaration",
                    identity_owner: owner,
                    definition: self.header(symbol),
                    ..Context::default()
                };
                self.v2_state.supported.insert(node);
                node
            }
            Kind::BuiltinType => self
                .identities
                .get(&symbol)
                .copied()
                .unwrap_or_else(|| self.insert(symbol, View::Type { fields: Vec::new() })),
            Kind::Concept if body => {
                self.owned_checked_concept(symbol, environment, actual_owner)?
            }
            Kind::Context | Kind::Trait if body => {
                self.owned_checked_signature(symbol, environment, actual_owner)?
            }
            Kind::ValueType if body => {
                let facts = self.checked_publication_facts(symbol, environment)?;
                if facts.interface_types.contains(&(symbol, environment)) {
                    self.owned_checked_signature(symbol, environment, actual_owner)?
                } else {
                    self.owned_checked_type(symbol, environment, actual_owner)?
                }
            }
            Kind::Type | Kind::Intent | Kind::Primitive | Kind::Format if body => {
                self.owned_checked_type(symbol, environment, actual_owner)?
            }
            Kind::Record if body => self.owned_record(symbol, environment, actual_owner)?,
            Kind::Field if body => {
                let ScopeRole::Owned(container) = self
                    .session
                    .core
                    .scope(self.session.core.symbol(symbol).scope)
                    .role
                else {
                    return Err(self.unsupported(symbol, "field has no source declaration owner"));
                };
                let container_env = self.session.declaration_environment(container, environment);
                let container_scope = self.session.core.symbol(container).scope;
                let owner = self
                    .v2_state
                    .contexts
                    .iter()
                    .enumerate()
                    .find(|(_, context)| {
                        self.session.core.symbol(context.0).members() == Some(container_scope)
                            && context.1 == container_env
                    })
                    .map(|(view, _)| self.v2_state.metadata.views[view].facade);
                let container_node = self.v2_symbol(container, container_env, owner, true)?;
                let fields = field_members(&self.nodes, container_node).ok_or_else(|| {
                    self.unsupported(symbol, "field owner has no published field links")
                })?;
                fields
                    .iter()
                    .copied()
                    .find(|&field| self.nodes[field].name == self.session.core.symbol(symbol).name)
                    .ok_or_else(|| {
                        self.unsupported(symbol, "checked field is absent from its owning record")
                    })?
            }

            Kind::Source | Kind::View if body => {
                self.owned_checked_relation(symbol, environment, actual_owner)?
            }
            Kind::Target if body => {
                self.owned_checked_resource(symbol, environment, actual_owner)?
            }
            kind if body && super::expressions::callable_kind(kind) => {
                self.owned_callable(symbol, environment, actual_owner)?
            }
            Kind::Instance if !body && owner.is_some() => {
                let node = self.append(symbol, View::Base);
                self.nodes[node].context = Context {
                    role: "lexical_descriptor",
                    identity_owner: owner,
                    definition: self.header(symbol),
                    ..Context::default()
                };
                node
            }
            Kind::Instance => {
                let source = self.session.core.symbol(symbol);
                let at = source.origin.node().unwrap();
                let name = self.session.core.grammar().first(at, "name").unwrap();
                let term = match self
                    .session
                    .resolve_scheduled(name, source.scope, environment)
                {
                    Ok(term) => term,
                    Err(_) if !body => {
                        let node = self.append(symbol, View::Base);
                        self.nodes[node].context = Context {
                            role: "lexical_descriptor",
                            identity_owner: owner,
                            definition: self.header(symbol),
                            ..Context::default()
                        };
                        self.v2_state
                            .declarations
                            .insert((symbol, environment), node);
                        self.v2_sync();
                        return Ok(node);
                    }
                    Err(diagnostic) => return Err(semantic(vec![diagnostic])),
                };
                let view = self.v2_component(term)?;
                let target = self.v2_state.metadata.views[view].facade;
                let node = self.append(symbol, View::Alias { target });
                self.nodes[node].context = Context {
                    role: "creation",
                    identity_owner: owner,
                    definition: self.header(symbol),
                    ..Context::default()
                };
                node
            }
            Kind::ContextAlias if body => {
                let facts = self.checked_publication_facts(symbol, environment)?;
                let term = *facts.context_aliases.get(&(symbol, environment))
                    .ok_or_else(|| self.unsupported(symbol, "context alias has no checked target"))?;
                let target = self.v2_target(term, symbol, environment)?;
                let node = self.v2_pending_declaration(symbol, environment)
                    .unwrap_or_else(|| self.append(symbol, View::Base));
                self.nodes[node].view = View::Alias { target };
                self.nodes[node].context = Context {
                    role: "owned_alias", identity_owner: owner, definition: self.header(symbol), ..Context::default()
                };
                node
            }
            Kind::Shared if body => {
                let source = self.session.core.symbol(symbol);
                let at = source.origin.node().ok_or_else(|| self.unsupported(symbol, "shared declaration has no source"))?;
                let name = self.session.core.grammar().first(at, "name")
                    .ok_or_else(|| self.unsupported(symbol, "shared declaration has no actual name"))?;
                let term = self.session.resolve_scheduled(name, source.scope, environment)
                    .map_err(|diagnostic| semantic(vec![diagnostic]))?;
                let target = self.v2_target(term, symbol, environment)?;
                let node = self.v2_pending_declaration(symbol, environment)
                    .unwrap_or_else(|| self.append(symbol, View::Base));
                self.nodes[node].view = View::Alias { target };
                self.nodes[node].context = Context {
                    role: "owned_alias",
                    identity_owner: owner,
                    definition: self.header(symbol),
                    ..Context::default()
                };
                node
            }
            Kind::NameAlias if body => {
                let source = self.session.core.symbol(symbol);
                let rhs = crate::cst::after_token(source.origin.node().unwrap(), "=")
                    .ok_or_else(|| self.unsupported(symbol, "alias has no target"))?;
                let term = self
                    .session
                    .resolve_scheduled(rhs, source.members().unwrap_or(source.scope), environment)
                    .map_err(|diagnostic| semantic(vec![diagnostic]))?;
                let target = self.v2_target(term, symbol, environment)?;
                let node = self
                    .v2_pending_declaration(symbol, environment)
                    .unwrap_or_else(|| self.append(symbol, View::Base));
                self.nodes[node].view = View::Alias { target };
                self.nodes[node].context = Context {
                    role: "owned_alias",
                    identity_owner: owner,
                    definition: self.header(symbol),
                    ..Context::default()
                };
                node
            }
            _ => {
                if body {
                    return Err(self.unsupported(
                        symbol,
                        "component member has no specialized checked graph view",
                    ));
                }
                let node = self.append(symbol, View::Base);
                self.nodes[node].context = Context {
                    role: "lexical_descriptor",
                    identity_owner: owner,
                    definition: self.header(symbol),
                    ..Context::default()
                };
                node
            }
        };
        if owner.is_none()
            && matches!(
                self.session
                    .core
                    .scope(self.session.core.symbol(symbol).scope)
                    .role,
                ScopeRole::File(_) | ScopeRole::Builtins
            )
        {
            self.nodes[node].context.identity_owner = None;
        }
        self.v2_state
            .declarations
            .insert((symbol, environment), node);
        if !matches!(self.nodes[node].view, View::Base) {
            self.v2_state.supported.insert(node);
        }
        if matches!(self.nodes[node].view, View::Relation { .. } | View::CheckedResource { .. }) {
            let facts = self.checked_publication_facts(symbol, environment)?;
            let term = if let Some(fact) = facts.relations.get(&(symbol, environment)) {
                fact.relation
            } else if let Some(fact) = facts.resources.get(&(symbol, environment)) {
                fact.resource
            } else {
                return Err(self.unsupported(symbol, "namespace lacks its checked receiver"));
            };
            self.relation_namespace(term, symbol, environment, node)?;
        }
        self.v2_sync();
        Ok(node)
    }
    pub(super) fn v2_target(
        &mut self,
        term: TermId,
        site: SymbolId,
        context: EnvironmentId,
    ) -> Result<usize, Error> {
        match *self.session.store.term(term) {
            Term::Variable { symbol, .. } | Term::FamilyVariable { symbol, .. } => return Ok(self.formal(symbol)),
            Term::Alias { target, .. } => return self.v2_target(target, site, context),
            Term::Declared { reference, .. } => return self.v2_target(reference, site, context),
            Term::Component { .. } => {
                let view = self.v2_component(term)?;
                return Ok(self.v2_state.metadata.views[view].facade);
            }
            _ => {}
        }
        if let Some(surface) = self.surface_view(term, site, context)? {
            return Ok(surface);
        }
        if let Some(row) = self.checked_query_row(term, site)? {
            return Ok(row);
        }
        if let Some(field) = self.contextual_field_view(term, site, context)? {
            return Ok(field);
        }
        let term = self.session.store.unalias(term);
        if let Term::Application {
            family, arguments, ..
        } = *self.session.store.term(term)
        {
            if let Some((symbol, _)) = self.v2_term_symbol(family) {
                if self.session.core.symbol(symbol).kind() == Kind::BuiltinType {
                    if let Some(&node) = self.v2_state.builtin_instances.get(&(term, context)) {
                        return Ok(node);
                    }
                    let actuals = self.session.store.elements(arguments).collect::<Vec<_>>();
                    let formals = self.session.core.symbol(symbol).formals.clone();
                    if formals.len() != actuals.len() {
                        return Err(self.unsupported(
                            site,
                            "checked builtin constructor arity is inconsistent",
                        ));
                    }
                    let environment = self.session.store.owned_environment(
                        context,
                        symbol,
                        formals.into_iter().zip(actuals.iter().copied()).collect(),
                    );
                    let arguments = actuals
                        .into_iter()
                        .map(|actual| self.v2_binding_target(actual, site, context))
                        .collect::<Result<Vec<_>, _>>()?;
                    let Target::Declaration(node) =
                        self.contextual(term, symbol, environment, "application", arguments, site)?
                    else {
                        return Err(self.unsupported(
                            site,
                            "checked builtin constructor has no declaration view",
                        ));
                    };
                    self.v2_state
                        .builtin_instances
                        .insert((term, context), node);
                    return Ok(node);
                }
            }
        }
        if matches!(self.session.store.term(term), Term::Constant { .. }) {
            let Target::Value(value) = self.publish_term(term, site)? else {
                return Err(self.unsupported(site, "constant reference has no value"));
            };
            if let Some(&node) = self.v2_state.scalars.get(&value) {
                return Ok(node);
            }
            let node = self.nodes.len();
            self.nodes.push(Node {
                name: "value".into(),
                kind: Kind::Value,
                path: vec!["value".into()],
                origin: None,
                view: View::Constant { value },
                context: Context {
                    role: "scalar_facade",
                    definition: Some(format!("{:?}", self.values[value])),
                    ..Context::default()
                },
            });
            self.v2_state.scalars.insert(value, node);
            self.v2_state.supported.insert(node);
            self.v2_sync();
            return Ok(node);
        }
        if self
            .v2_term_symbol(term)
            .is_some_and(|(symbol, environment)| {
                self.session.core.symbol(symbol).kind() == Kind::BuiltinType
                    && self
                        .session
                        .core
                        .symbol(symbol)
                        .formals
                        .iter()
                        .any(|&formal| self.session.store.binding(environment, formal).is_some())
            })
            && !matches!(self.session.store.term(term), Term::Nominal { .. })
        {
            let Target::Declaration(node) = self.publish_term(term, site)? else {
                return Err(
                    self.unsupported(site, "builtin type application has no declaration view")
                );
            };
            return Ok(node);
        }
        let (symbol, raw_environment) = self
            .v2_term_symbol(term)
            .ok_or_else(|| self.unsupported(site, "lookup target is not a declaration"))?;
        let environment = if raw_environment == self.session.store.empty_environment() {
            self.session.declaration_environment(symbol, context)
        } else {
            raw_environment
        };
        let captured = self.session.declaration_environment(symbol, environment);
        let matching = self
            .v2_state
            .contexts
            .iter()
            .enumerate()
            .find(|(_, context)| {
                self.session.core.symbol(symbol).scope
                    == self
                        .session
                        .core
                        .symbol(context.0)
                        .members()
                        .unwrap_or(self.session.core.symbol(context.0).scope)
                    && captured == context.1
            })
            .map(|(view, _)| view);
        let target_owner = matching.map(|view| self.v2_state.metadata.views[view].facade);
        if matches!(self.session.core.symbol(symbol).kind(), Kind::Module | Kind::World | Kind::Enum | Kind::Signature) {
            let view = self.v2_definition(symbol, environment, target_owner, Some(term))?;
            return Ok(self.v2_state.metadata.views[view].facade);
        }
        self.v2_symbol(symbol, environment, target_owner, true)
    }
    fn v2_lexical(&mut self, view: usize) -> Result<(), Error> {
        let (symbol, environment, _) = self.v2_state.contexts[view];
        let mut scope = Some(self.session.core.symbol(symbol).scope);
        while let Some(current) = scope {
            let symbols = self
                .session
                .core
                .names(current)
                .iter()
                .map(|(_, symbol)| symbol)
                .collect::<Vec<_>>();
            let mut members = Vec::new();
            for symbol in symbols {
                members.push(self.v2_symbol(symbol, environment, None, false)?);
            }
            let bindings = self.v2_bindings(environment, symbol)?;
            self.v2_state.metadata.views[view]
                .lexical_scopes
                .push(LexicalScope { members, bindings });
            scope = self.session.core.scope(current).parent;
        }
        self.v2_sync();
        Ok(())
    }
    fn v2_lookups(&mut self, root: TermId, primary: usize, world: usize) -> Result<(), Error> {
        let mut pending = VecDeque::from([(primary, "initial")]);
        let mut seen = BTreeSet::new();
        let mut entries = Vec::new();
        while let Some((view, mode)) = pending.pop_front() {
            if !seen.insert((view, mode)) {
                continue;
            }
            let (_, environment, context) = self.v2_state.contexts[view];
            let source_symbol = self.v2_state.contexts[view].0;
            let at = self
                .session
                .core
                .symbol(source_symbol)
                .origin
                .node()
                .ok_or_else(|| {
                    self.unsupported(source_symbol, "lookup context has no authored anchor")
                })?;
            let domain = self.v2_state.metadata.domain(&self.nodes, view, mode);
            for (name, candidates) in domain {
                let checked = self.session.lookup_for_publication(
                    root,
                    context,
                    &name,
                    mode == "initial",
                    at,
                );
                let mut entry = Lookup {
                    root_world: world,
                    context_view: view,
                    mode,
                    name,
                    outcome: "found",
                    selected_source: None,
                    target: None,
                    continuation_view: None,
                    candidates: Vec::new(),
                    unavailable_reason: None,
                };
                match checked {
                    Ok(checked) => {
                        let source_node = if let Some(source) = checked.source {
                            match self.v2_target(source, source_symbol, environment) {
                                Ok(node) => Some(node),
                                Err(failure) if failure.code() == "E_GRAPH_UNSUPPORTED" => {
                                    entry.outcome = "unavailable";
                                    entry.unavailable_reason = Some(if self.v2_state.metadata.views[view].member_lookup_status == "pending" { "pending" } else { "unsupported" });
                                    let index = self.v2_state.metadata.lookups.len();
                                    self.v2_state.metadata.lookups.push(entry);
                                    entries.push(index);
                                    continue;
                                }
                                Err(failure) => return Err(failure),
                            }
                        } else {
                            None
                        };
                        let target =
                            match self.v2_target(checked.target, source_symbol, environment) {
                                Ok(target) => target,
                                Err(failure) if failure.code() == "E_GRAPH_UNSUPPORTED" => {
                                    entry.outcome = "unavailable";
                                    entry.unavailable_reason = Some(if self.v2_state.metadata.views[view].member_lookup_status == "pending" { "pending" } else { "unsupported" });
                                    let index = self.v2_state.metadata.lookups.len();
                                    self.v2_state.metadata.lookups.push(entry);
                                    entries.push(index);
                                    continue;
                                }
                                Err(failure) => return Err(failure),
                            };
                        self.v2_fill()?;
                        let source = source_node.or(Some(target));
                        let source = source
                            .filter(|source| candidates.contains(source))
                            .ok_or_else(|| {
                                self.unsupported(
                                    source_symbol,
                                    &format!("checked lookup source {:?} for {} is absent from namespace inputs {:?}", source_node.map(|node| (&self.nodes[node].path,self.nodes[node].context.role)), entry.name, candidates.iter().map(|&node| (&self.nodes[node].path,self.nodes[node].context.role)).collect::<Vec<_>>()),
                                )
                            })?;
                        if (matches!(self.nodes[source].view, View::Base)
                            && matches!(self.nodes[source].kind, Kind::NameAlias | Kind::Instance))
                            || (matches!(self.nodes[target].view, View::Base)
                                && !self.v2_state.supported.contains(&target)
                                && self.v2_state.metadata.namespace_view(target).is_none()
                                && !matches!(
                                    self.nodes[target].kind,
                                    Kind::BuiltinType | Kind::Null | Kind::EnumVariant
                                ))
                        {
                            entry.outcome = "unavailable";
                            entry.unavailable_reason = Some("unsupported");
                        } else {
                            entry.selected_source = Some(source);
                            entry.target = Some(target);
                            entry.continuation_view = self.v2_state.metadata.namespace_view(target);
                            for next in self.v2_state.metadata.suffix_views(&self.nodes, target) {
                                pending.push_back((next, "member"));
                            }
                        }
                    }
                    Err(diagnostic) => {
                        if matches!(
                            diagnostic.code,
                            "E_VISIBILITY" | "E_PRIVATE" | "E_PROTECTED"
                        ) {
                            entry.outcome = "inaccessible";
                            entry.candidates = candidates.iter().copied().collect();
                        } else if diagnostic.code == "E_MEMBER" || diagnostic.code == "E_NAME" {
                            entry.outcome = "absent";
                        } else if diagnostic.code.contains("AMBIGU") {
                            entry.outcome = "ambiguous";
                            entry.candidates = candidates.iter().copied().collect();
                        } else {
                            entry.outcome = "unavailable";
                            entry.unavailable_reason = Some(if self.v2_state.metadata.views[view].member_lookup_status == "pending" { "pending" } else { "unsupported" });
                        }
                    }
                }
                let index = self.v2_state.metadata.lookups.len();
                self.v2_state.metadata.lookups.push(entry);
                entries.push(index);
            }
            let _ = environment;
        }
        self.v2_state.metadata.worlds.insert(
            world,
            WorldMetadata {
                primary_view: primary,
                lookups: entries,
            },
        );
        Ok(())
    }
}
