use super::*;

impl Metadata {
    pub(in crate::resolved_graph) fn canonical_reference(&self, index: usize) -> usize {
        self.reference_links
            .get(index)
            .and_then(|links| links.semantic_reference)
            .unwrap_or(index)
    }
    pub(in crate::resolved_graph) fn contextual_referent(&self, index: usize) -> Option<usize> {
        self.reference_links
            .get(self.canonical_reference(index))?
            .referent
    }
    pub(in crate::resolved_graph) fn validate_reference_links(
        &self,
        nodes: &[Node],
    ) -> Result<(), Error> {
        if self.reference_links.len() != nodes.len()
            || self.owners.len() != nodes.len()
            || self.declaration_views.len() != nodes.len()
        {
            return Err(bad("declaration reference metadata length mismatch"));
        }
        for (index, links) in self.reference_links.iter().enumerate() {
            for target in [links.semantic_reference, links.referent, links.role_owner]
                .into_iter()
                .flatten()
            {
                if target >= nodes.len() || target == index {
                    return Err(bad("dangling/self declaration reference"));
                }
            }
            if links.referent.is_some() != links.role_owner.is_some() {
                return Err(bad("contextual field reference pair is incomplete"));
            }
            if let Some(target) = links.semantic_reference {
                let canonical = &self.reference_links[target];
                if canonical.semantic_reference.is_some()
                    || links.referent.is_some()
                    || self.owners[index].is_some()
                    || self.declaration_views[index].is_some()
                    || nodes[index].kind != nodes[target].kind
                    || std::mem::discriminant(&nodes[index].view)
                        != std::mem::discriminant(&nodes[target].view)
                    || matches!(nodes[index].view, View::Constant { .. })
                    || nodes[index].kind == Kind::Parameter
                {
                    return Err(bad("invalid occurrence semantic reference"));
                }
            }
            if let Some(referent) = links.referent {
                if links.semantic_reference.is_some()
                    || nodes[index].kind != Kind::Field
                    || !matches!(nodes[index].view, View::Field { .. })
                    || nodes[referent].kind != Kind::Field
                    || !matches!(nodes[referent].view, View::Field { .. })
                    || self.reference_links[referent].semantic_reference.is_some()
                    || self.reference_links[referent].referent.is_some()
                    || self.owners[index].is_some()
                    || self.declaration_views[index].is_some()
                    || self.reference_links[links.role_owner.unwrap()]
                        .semantic_reference
                        .is_some()
                    || !self.owners[referent].is_some_and(|owner| {
                        owner < nodes.len()
                            && (matches!(
                                nodes[owner].view,
                                View::Type { .. } | View::CheckedType { .. }
                            ) || nodes[owner].kind == Kind::Target
                                && matches!(
                                    nodes[owner].view,
                                    View::Resource { .. } | View::CheckedResource { .. }
                                ))
                    })
                {
                    return Err(bad("invalid contextual field referent"));
                }
            }
        }
        Ok(())
    }
}

impl Metadata {
    pub(super) fn validate_projection(&self, nodes: &[Node], index: usize) -> Result<(), Error> {
        let view = &self.views[index];
        if !matches!(view.member_lookup_status, "complete" | "pending") {
            return Err(bad("invalid namespace member status"));
        }
        if view.role != "surface_projection" {
            if view.projection_of.is_some() || !view.projection_members.is_empty() {
                return Err(bad("nonprojection contains projection inputs"));
            }
            return Ok(());
        }
        let underlying = view
            .projection_of
            .and_then(|index| self.views.get(index))
            .ok_or_else(|| bad("projection lacks underlying namespace"))?;
        if underlying.role == "surface_projection"
            || underlying.facade == view.facade
            || nodes[underlying.definition].kind != Kind::Module
            || view.component != underlying.component
            || view.definition != underlying.definition
            || view.bindings != underlying.bindings
            || (underlying.member_lookup_status == "complete"
                && view.member_lookup_status != "complete")
            || self.owners[view.facade].is_some()
            || !view.members.is_empty()
            || !view.edges.is_empty()
            || !view.lexical_scopes.is_empty()
            || nodes[view.facade].kind != nodes[underlying.facade].kind
            || nodes[view.facade].name != nodes[underlying.facade].name
            || nodes[view.facade].path != nodes[underlying.facade].path
        {
            return Err(bad("invalid nonowning Surface projection"));
        }
        let mut canonical = self.domain(nodes, view.projection_of.unwrap(), "member");
        canonical.remove("Surface");
        let mut names = BTreeSet::new();
        for member in &view.projection_members {
            let Some(candidates) = canonical.get(&member.name) else {
                return Err(bad("projection partition contains unknown member name"));
            };
            if !names.insert(member.name.clone())
                || member.public_sources.iter().collect::<BTreeSet<_>>().len()
                    != member.public_sources.len()
                || member
                    .public_sources
                    .iter()
                    .any(|source| !candidates.contains(source))
            {
                return Err(bad("invalid projection raw source partition"));
            }
        }
        if names != canonical.keys().cloned().collect() {
            return Err(bad(
                "projection partition omits canonical known member name",
            ));
        }
        Ok(())
    }

    pub(super) fn validate_namespace_status(&self) -> Result<(), Error> {
        for view in &self.views {
            if view.member_lookup_status == "complete"
                && view.edges.iter().any(|&edge| {
                    let edge = &self.edges[edge];
                    matches!(edge.role, "owned_base" | "shared_base")
                        && self.views[edge.target_view].member_lookup_status == "pending"
                })
            {
                return Err(bad("complete namespace inherits a pending member universe"));
            }
        }
        Ok(())
    }

    pub(super) fn validate_lookup_projection(&self, lookup: &Lookup) -> Result<(), Error> {
        let view = &self.views[lookup.context_view];
        if view.role != "surface_projection" || lookup.outcome != "found" {
            return Ok(());
        }
        if lookup.mode != "member" {
            return Err(bad("projection lookup cannot use initial lexical mode"));
        }
        if lookup.name == "Surface" {
            if lookup.target != Some(view.facade)
                || lookup.continuation_view != Some(lookup.context_view)
            {
                return Err(bad("Surface projection intrinsic is not idempotent"));
            }
        } else if !view.projection_members.iter().any(|member| {
            member.name == lookup.name
                && lookup
                    .selected_source
                    .is_some_and(|source| member.public_sources.contains(&source))
        }) {
            return Err(bad("projection success selects an excluded source"));
        }
        Ok(())
    }
}

impl Metadata {
    pub(in crate::resolved_graph) fn selectable_fields(
        &self,
        nodes: &[Node],
        owner: usize,
    ) -> Vec<usize> {
        let mut result = Vec::new();
        let row_fields = match &nodes[owner].view {
            View::Relation { declared_row, .. } => {
                field_members(nodes, *declared_row).unwrap_or(&[])
            }
            View::CheckedResource { fields, .. } => fields.as_slice(),
            View::Resource {
                row_type: Some(row),
                ..
            } => field_members(nodes, *row).unwrap_or(&[]),
            _ => &[],
        };
        result.extend(row_fields);
        if let Some(view) = self.namespace_view(owner) {
            result.extend(self.views[view].members.iter().copied().filter(|&member| {
                nodes[member].kind == Kind::Field && self.owners[member] == Some(owner)
            }));
        }
        let mut seen = BTreeSet::new();
        result.retain(|member| seen.insert(*member));
        result
    }

    pub(in crate::resolved_graph) fn validate_contextual_fields(
        &self,
        nodes: &[Node],
    ) -> Result<(), Error> {
        let mut actual = BTreeMap::new();
        for (index, links) in self.reference_links.iter().enumerate() {
            let (Some(referent), Some(owner)) = (links.referent, links.role_owner) else {
                continue;
            };
            if self.canonical_reference(owner) != owner
                || !matches!(
                    (&nodes[owner].kind, &nodes[owner].view),
                    (Kind::Source | Kind::View, View::Relation { .. })
                        | (
                            Kind::Target,
                            View::Resource { .. } | View::CheckedResource { .. }
                        )
                )
                || self.owners[referent].is_none()
                || actual.insert((owner, referent), index).is_some()
            {
                return Err(bad("invalid/duplicate contextual field role owner"));
            }
        }
        let mut expected = BTreeSet::new();
        for (owner, node) in nodes.iter().enumerate() {
            if self.canonical_reference(owner) != owner {
                continue;
            }
            if !matches!(node.kind, Kind::Source | Kind::View | Kind::Target) {
                continue;
            }
            let fields = self.selectable_fields(nodes, owner);
            let mut contextual = Vec::new();
            for field in fields {
                expected.insert((owner, field));
                contextual.push(
                    *actual
                        .get(&(owner, field))
                        .ok_or_else(|| bad("missing contextual selectable-field mapping"))?,
                );
            }
            if let View::Relation {
                forwarded_fields, ..
            } = &node.view
            {
                if *forwarded_fields != contextual {
                    return Err(bad(
                        "relation contextual fields differ from canonical row order",
                    ));
                }
            }
        }
        if actual.keys().copied().collect::<BTreeSet<_>>() != expected {
            return Err(bad(
                "extra contextual field outside selectable-field domain",
            ));
        }
        Ok(())
    }
}
