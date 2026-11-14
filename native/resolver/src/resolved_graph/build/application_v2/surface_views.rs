//! Snapshot the actual Surface namespace without copying canonical members.
use super::*;
use crate::resolved_graph::components::ProjectionMember;

impl<'a> Builder<'_, 'a> {
    pub(super) fn surface_view(
        &mut self,
        term: TermId,
        site: SymbolId,
        environment: EnvironmentId,
    ) -> Result<Option<usize>, Error> {
        let term = self.session.store.unalias(term);
        let Term::Surface(base) = *self.session.store.term(term) else {
            return Ok(None);
        };
        if let Some(&view) = self.v2_state.views.get(&term) {
            return Ok(Some(self.v2_state.metadata.views[view].facade));
        }
        if matches!(self.session.store.term(base), Term::Surface(_)) {
            return self.surface_view(base, site, environment);
        }
        let underlying_facade = self.v2_target(base, site, environment)?;
        let underlying = self
            .v2_state
            .metadata
            .namespace_view(underlying_facade)
            .ok_or_else(|| self.unsupported(site, "Surface has no actual underlying namespace"))?;
        let (symbol, selected_environment, _) = self.v2_state.contexts[underlying];
        if self.session.core.symbol(symbol).kind() != Kind::Module {
            return Err(
                self.unsupported(site, "Surface does not project an actual module namespace")
            );
        }
        let canonical = &self.nodes[underlying_facade];
        let facade = self.nodes.len();
        self.nodes.push(Node {
            name: canonical.name.clone(),
            kind: canonical.kind,
            path: canonical.path.clone(),
            origin: canonical.origin.clone(),
            view: View::Base,
            context: Context {
                role: "surface_projection",
                arguments: canonical.context.arguments.clone(),
                bindings: canonical.context.bindings.clone(),
                definition: canonical.context.definition.clone(),
                identity_owner: None,
                identity_anchor: Some(underlying_facade),
            },
        });
        let base_view = &self.v2_state.metadata.views[underlying];
        let view = self.v2_state.metadata.views.len();
        self.v2_state.metadata.views.push(ComponentView {
            role: "surface_projection",
            component: base_view.component,
            facade,
            definition: base_view.definition,
            bindings: base_view.bindings.clone(),
            members: Vec::new(),
            edges: Vec::new(),
            lexical_scopes: Vec::new(),
            member_lookup_status: base_view.member_lookup_status,
            projection_of: Some(underlying),
            projection_members: Vec::new(),
        });
        self.v2_state
            .contexts
            .push((symbol, selected_environment, term));
        self.v2_state.views.insert(term, view);
        self.v2_state.supported.insert(facade);
        self.v2_sync();
        Ok(Some(facade))
    }

    /// Called only after the growing ordinary namespace worklist is complete.
    pub(super) fn surface_namespace_members(&mut self, projection: usize) -> Result<(), Error> {
        let underlying = self.v2_state.metadata.views[projection]
            .projection_of
            .ok_or_else(|| {
                error(
                    "E_GRAPH_FORMAT",
                    "Surface snapshot lacks its underlying namespace",
                    None,
                )
            })?;
        let site = self.v2_state.contexts[underlying].0;
        let mut canonical = self
            .v2_state
            .metadata
            .domain(&self.nodes, underlying, "member");
        canonical.remove("Surface");
        let mut source_symbols = BTreeMap::new();
        for (&(symbol, _), &node) in &self.v2_state.declarations {
            source_symbols.entry(node).or_insert(symbol);
        }
        for (&(symbol, _), &node) in &self.expression_owners {
            source_symbols.entry(node).or_insert(symbol);
        }
        for (&symbol, &node) in self.definitions.iter().chain(self.identities.iter()) {
            source_symbols.entry(node).or_insert(symbol);
        }
        let mut universe_pending = false;
        let mut represented = BTreeSet::new();
        let mut public = BTreeSet::new();
        let mut pending = vec![(underlying, true)];
        let mut seen = BTreeSet::new();
        while let Some((view, eligible)) = pending.pop() {
            if !seen.insert((view, eligible)) {
                continue;
            }
            let context = &self.v2_state.metadata.views[view];
            for &member in &context.members {
                let name = self.nodes[member].name.clone();
                represented.insert((name.clone(), member));
                if eligible && self.surface_source_is_public(member, site, &source_symbols)? {
                    public.insert((name, member));
                }
            }
            let context_term = self.v2_state.contexts[view].2;
            let status = self.session.namespace_status(context_term).ok_or_else(|| {
                self.unsupported(site, "Surface namespace lacks its completed source status")
            })?;
            if eligible {
                if let crate::templates::NamespaceStatus::Pending(dependencies) = status {
                    universe_pending |= dependencies.iter().any(|dependency| {
                        self.session.source_surface_dependency_eligible(dependency)
                    });
                }
            }
            let native_edges = self
                .session
                .completed_composition_edges(context_term)
                .unwrap_or(&[]);
            let mut native_edges = native_edges.iter();
            for &index in &context.edges {
                let edge = &self.v2_state.metadata.edges[index];
                let native = if matches!(edge.role, "owned_base" | "shared_base") {
                    let actual = native_edges.next().ok_or_else(|| {
                        self.unsupported(site, "Surface base edge lacks completed source evidence")
                    })?;
                    if actual.alias != edge.alias
                        || actual.shared != (edge.role == "shared_base")
                        || actual.visibility.as_str() != edge.visibility
                    {
                        return Err(self.unsupported(
                            site,
                            "Surface base edge changed its completed source context",
                        ));
                    }
                    Some(actual)
                } else {
                    None
                };
                let target = self.v2_state.metadata.views[edge.target_view].facade;
                if edge.role == "supplied_component" {
                    let formal = edge.binding_formal.ok_or_else(|| {
                        self.unsupported(site, "supplied component lacks its actual formal")
                    })?;
                    let name = edge
                        .alias
                        .clone()
                        .unwrap_or_else(|| self.nodes[formal].name.clone());
                    represented.insert((name.clone(), formal));
                    if eligible && self.surface_source_is_public(formal, site, &source_symbols)? {
                        public.insert((name, formal));
                    }
                } else if let Some(alias) = &edge.alias {
                    represented.insert((alias.clone(), target));
                    let actual = native.ok_or_else(|| {
                        self.unsupported(
                            site,
                            "Surface header alias lacks its completed source edge",
                        )
                    })?;
                    if eligible && self.session.source_surface_alias_eligible(actual) {
                        public.insert((alias.clone(), target));
                    }
                }
                if matches!(edge.role, "owned_base" | "shared_base") {
                    // Exact completed source-edge public input: private shared
                    // routes are excluded; owned bases still contribute names.
                    let actual = native.expect("base source evidence checked above");
                    let eligible = eligible && self.session.source_surface_edge_eligible(actual);
                    pending.push((edge.target_view, eligible));
                }
            }
            if native_edges.next().is_some() {
                return Err(
                    self.unsupported(site, "Surface snapshot omits a completed source base edge")
                );
            }
        }
        let mut members = Vec::new();
        for (name, candidates) in canonical {
            let mut public_sources = Vec::new();
            for candidate in candidates {
                if !represented.contains(&(name.clone(), candidate)) {
                    return Err(self.unsupported(
                        site,
                        "Surface candidate lacks an actual source/member-edge input",
                    ));
                }
                if public.contains(&(name.clone(), candidate)) {
                    public_sources.push(candidate);
                }
            }
            members.push(ProjectionMember {
                name,
                public_sources,
            });
        }
        self.v2_state.metadata.views[projection].member_lookup_status = if universe_pending {
            "pending"
        } else {
            "complete"
        };
        self.v2_state.metadata.views[projection].projection_members = members;
        Ok(())
    }

    fn surface_source_is_public(
        &self,
        node: usize,
        site: SymbolId,
        sources: &BTreeMap<usize, SymbolId>,
    ) -> Result<bool, Error> {
        let symbol = *sources.get(&node).ok_or_else(|| {
            self.unsupported(
                site,
                "Surface raw candidate has no retained source declaration",
            )
        })?;
        Ok(self.session.source_symbol_is_public(symbol))
    }
}
