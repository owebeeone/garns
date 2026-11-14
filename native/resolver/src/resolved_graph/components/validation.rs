use super::*;

impl Metadata {
    pub(in crate::resolved_graph) fn validate(&self, nodes: &[Node]) -> Result<(), Error> {
        let count = nodes.len();
        if self.owners.len() != count || self.declaration_views.len() != count {
            return Err(bad("component declaration metadata length mismatch"));
        }
        let declaration = |index: usize| -> Result<(), Error> {
            if index >= count {
                return Err(bad("dangling component declaration reference"));
            }
            Ok(())
        };
        let view_ref = |index: usize| -> Result<(), Error> {
            if index >= self.views.len() {
                return Err(bad("dangling component view reference"));
            }
            Ok(())
        };
        for owner in self.owners.iter().flatten() {
            declaration(*owner)?;
        }
        for view in self.declaration_views.iter().flatten() {
            view_ref(*view)?;
        }
        self.validate_declaration_links(nodes)?;
        let mut facade_ids = BTreeSet::new();
        let mut primary_components = BTreeMap::new();
        for (index, view) in self.views.iter().enumerate() {
            declaration(view.facade)?;
            declaration(view.definition)?;
            if view.facade == view.definition
                || !facade_ids.insert(view.facade)
                || self.declaration_views[view.facade] != Some(index)
            {
                return Err(bad("component view/facade relationship is not unique"));
            }
            if let Some(component) = view.component {
                declaration(component)?;
            }
            self.validate_projection(nodes, index)?;
            match view.role {
                "created_primary" => {
                    if view.component != Some(view.facade)
                        || !matches!(
                            nodes[view.facade].kind,
                            Kind::Module | Kind::World | Kind::Build | Kind::Deployment
                        )
                        || primary_components.insert(view.facade, index).is_some()
                    {
                        return Err(bad("invalid canonical primary component view"));
                    }
                }
                "owned_base" => {
                    let component = view
                        .component
                        .ok_or_else(|| bad("owned base lacks canonical component"))?;
                    if component == view.facade || self.owners[view.facade] != Some(component) {
                        return Err(bad("base facade must belong to canonical creation"));
                    }
                }
                "definition" if view.component.is_none() => {}
                "surface_projection" => {}
                _ => return Err(bad("invalid component view role/canonical component")),
            }
            let mut members = BTreeSet::new();
            for &member in &view.members {
                declaration(member)?;
                if nodes[member].kind == Kind::ProjectionRow {
                    return Err(bad(
                        "computed query row is not an authored component member",
                    ));
                }
                if self.reference_links.get(member).is_some_and(|links| {
                    links.semantic_reference.is_some() || links.referent.is_some()
                }) {
                    return Err(bad(
                        "occurrence/contextual reference is not an owned member",
                    ));
                }
                if !members.insert(member) {
                    return Err(bad("duplicate direct component member"));
                }
                let formal = nodes[member].kind == Kind::Parameter
                    && matches!(nodes[member].view, View::Base);
                if formal {
                    if self.owners[member] != Some(view.definition)
                        || self.declaration_views[member].is_some()
                    {
                        return Err(bad("template formal descriptor has a captured owner/view"));
                    }
                } else if self.owners[member] != Some(view.facade)
                    || (self.namespace_view(member).is_none()
                        && self.declaration_views[member] != Some(index))
                {
                    return Err(bad("direct member disagrees with exact body facade/view"));
                }
            }
            let mut edges = BTreeSet::new();
            for &edge in &view.edges {
                if edge >= self.edges.len()
                    || !edges.insert(edge)
                    || self.edges[edge].source_view != index
                {
                    return Err(bad("invalid or duplicate component edge membership"));
                }
            }
            self.validate_bindings(nodes, &view.bindings)?;
            for scope in &view.lexical_scopes {
                let mut scope_members = BTreeSet::new();
                for &member in &scope.members {
                    declaration(member)?;
                    if nodes[member].kind == Kind::ProjectionRow {
                        return Err(bad("computed query row is not a lexical declaration"));
                    }
                    if self.reference_links.get(member).is_some_and(|links| {
                        links.semantic_reference.is_some() || links.referent.is_some()
                    }) {
                        return Err(bad(
                            "occurrence/contextual reference is not a lexical declaration",
                        ));
                    }
                    if !scope_members.insert(member) {
                        return Err(bad("duplicate captured lexical member"));
                    }
                }
                self.validate_bindings(nodes, &scope.bindings)?;
            }
            if let View::Type { fields } | View::CheckedType { fields, .. } =
                &nodes[view.facade].view
            {
                let direct: Vec<_> = view
                    .members
                    .iter()
                    .copied()
                    .filter(|&member| nodes[member].kind == Kind::Field)
                    .collect();
                if direct != *fields {
                    return Err(bad(
                        "record namespace fields disagree with declared field order",
                    ));
                }
            }
        }
        for view in &self.views {
            if self.namespace_view(view.definition).is_some()
                || self.declaration_views[view.definition].is_some()
            {
                return Err(bad(
                    "source definition metadata must be context independent",
                ));
            }
            if let Some(component) = view.component {
                if !primary_components.contains_key(&component) {
                    return Err(bad("component view has no canonical primary view"));
                }
            }
            if self.owners[view.facade].is_some_and(|owner| self.namespace_view(owner).is_none()) {
                return Err(bad(
                    "namespace facade has a nonnamespace enclosing declaration",
                ));
            }
            let mut source_owner = self.owners[view.definition];
            let mut source_ancestors = BTreeSet::new();
            while let Some(owner) = source_owner {
                if !source_ancestors.insert(owner) || self.declaration_views[owner].is_some() {
                    return Err(bad("source definition owner depends on a captured view"));
                }
                source_owner = self.owners[owner];
            }
        }
        let mut edge_membership = vec![0usize; self.edges.len()];
        for view in &self.views {
            for &edge in &view.edges {
                edge_membership[edge] += 1;
            }
        }
        for (index, edge) in self.edges.iter().enumerate() {
            view_ref(edge.source_view)?;
            view_ref(edge.target_view)?;
            if edge_membership[index] != 1
                || !matches!(edge.visibility, "public" | "protected" | "private")
                || edge.alias.as_ref().is_some_and(String::is_empty)
            {
                return Err(bad("invalid component edge payload/membership"));
            }
            let source = &self.views[edge.source_view];
            let target = &self.views[edge.target_view];
            match edge.role {
                "owned_base" => {
                    let created_base = source.component.is_some()
                        && source.component == target.component
                        && target.role == "owned_base";
                    let definition_base = source.role == "definition"
                        && target.role == "definition"
                        && source.component.is_none()
                        && target.component.is_none();
                    if !created_base && !definition_base {
                        return Err(bad(
                            "owned base changes canonical component/definition context",
                        ));
                    }
                }
                "shared_base" => {
                    if target.component.is_none() {
                        return Err(bad("shared base does not reference a created provider"));
                    }
                }
                "owned_creation" => {
                    if target.role != "created_primary"
                        || source.component == target.component
                        || self.owners[target.facade] != Some(source.facade)
                    {
                        return Err(bad("owned creation has inconsistent declaring facade"));
                    }
                }
                "supplied_component" => {
                    let formal = edge
                        .binding_formal
                        .ok_or_else(|| bad("supplied component lacks formal descriptor"))?;
                    declaration(formal)?;
                    if nodes[formal].kind != Kind::Parameter
                        || !matches!(nodes[formal].view, View::Base)
                        || target.component.is_none()
                        || !source.bindings.iter().any(|&(candidate, actual)| {
                            candidate == formal && actual == Target::Declaration(target.facade)
                        })
                    {
                        return Err(bad(
                            "supplied component disagrees with captured formal actual",
                        ));
                    }
                }
                _ => return Err(bad("unknown component edge role")),
            }
            if edge.role != "supplied_component" && edge.binding_formal.is_some() {
                return Err(bad("only supplied edge may carry binding formal"));
            }
        }
        self.validate_acyclic_owners()?;
        self.validate_aliases(nodes)?;
        self.validate_owned_edges()?;
        self.validate_namespace_status()?;
        for (index, view) in self.views.iter().enumerate() {
            if view.role != "owned_base" {
                continue;
            }
            let primary = primary_components[&view.component.unwrap()];
            let mut pending = vec![primary];
            let mut seen = BTreeSet::new();
            while let Some(view) = pending.pop() {
                if !seen.insert(view) {
                    continue;
                }
                pending.extend(
                    self.views[view]
                        .edges
                        .iter()
                        .map(|&edge| &self.edges[edge])
                        .filter(|edge| edge.role == "owned_base")
                        .map(|edge| edge.target_view),
                );
            }
            if !seen.contains(&index) {
                return Err(bad("base facade has no authorized owned-base route"));
            }
        }
        let mut typed_owners = BTreeMap::new();
        for (owner, node) in nodes.iter().enumerate() {
            let children = match &node.view {
                View::Type { fields } | View::CheckedType { fields, .. } => fields.as_slice(),
                View::Callable { parameters, .. } => parameters.as_slice(),
                _ => &[],
            };
            if self.canonical_reference(owner) != owner {
                continue;
            }
            for &child in children {
                let correct_kind = if matches!(node.view, View::Callable { .. }) {
                    matches!(nodes[child].kind, Kind::Local | Kind::Parameter)
                } else {
                    nodes[child].kind == Kind::Field
                };
                if self.canonical_reference(child) != child
                    || self.contextual_referent(child).is_some()
                    || !correct_kind
                    || !matches!(nodes[child].view, View::Field { .. })
                    || typed_owners.insert(child, owner).is_some()
                    || self.owners[child] != Some(owner)
                    || self.declaration_views[child] != self.declaration_views[owner]
                {
                    return Err(bad("invalid field/runtime parameter ownership"));
                }
            }
        }
        for (index, node) in nodes.iter().enumerate() {
            if self.canonical_reference(index) != index || self.contextual_referent(index).is_some()
            {
                continue;
            }
            if matches!(node.view, View::Field { .. }) && !typed_owners.contains_key(&index) {
                let owner = self.owners[index];
                let runtime_local = node.kind == Kind::Local
                    && owner.is_some_and(|owner| {
                        (matches!(
                            nodes[owner].view,
                            View::Callable { .. } | View::Relation { .. }
                        ) || matches!(
                            nodes[owner].kind,
                            Kind::Record
                                | Kind::Trait
                                | Kind::Context
                                | Kind::ValueType
                                | Kind::Type
                                | Kind::Intent
                        )) && self.declaration_views[index] == self.declaration_views[owner]
                    });
                let resource_field = node.kind == Kind::Field
                    && owner.is_some_and(|owner| {
                        nodes[owner].kind == Kind::Target
                            && self
                                .namespace_view(owner)
                                .is_some_and(|view| self.views[view].members.contains(&index))
                            && self.declaration_views[index] == self.declaration_views[owner]
                    });
                if !runtime_local && !resource_field {
                    return Err(bad("field/runtime local has no semantic owner"));
                }
            }
        }
        self.validate_lookups(nodes)?;
        Ok(())
    }
}
