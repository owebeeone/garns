use super::*;

impl Metadata {
    pub(in crate::resolved_graph) fn namespace_view(&self, declaration: usize) -> Option<usize> {
        let declaration = self.canonical_reference(declaration);
        let view = self.declaration_views.get(declaration).copied().flatten()?;
        (self.views.get(view)?.facade == declaration).then_some(view)
    }

    /// Finite name/candidate domain, independent of winner/access semantics.
    pub(in crate::resolved_graph) fn domain(
        &self,
        nodes: &[Node],
        view: usize,
        mode: &str,
    ) -> Domain {
        let mut result = BTreeMap::new();
        let root_view = view;
        let view = self
            .views
            .get(view)
            .and_then(|view| view.projection_of)
            .unwrap_or(view);
        let mut pending = vec![view];
        let mut seen = BTreeSet::new();
        while let Some(view_id) = pending.pop() {
            if !seen.insert(view_id) {
                continue;
            }
            let Some(view) = self.views.get(view_id) else {
                continue;
            };
            let mut members = view.members.clone();
            if let Some(facade) = nodes.get(view.facade) {
                match &facade.view {
                    View::Type { fields }
                    | View::CheckedType { fields, .. }
                    | View::CheckedResource { fields, .. } => members.extend(fields),
                    View::Relation { declared_row, .. } => {
                        if let Some(fields) = field_members(nodes, *declared_row) {
                            members.extend(fields);
                        }
                    }
                    View::Resource {
                        row_type: Some(row),
                        ..
                    } => {
                        if let Some(fields) = field_members(nodes, *row) {
                            members.extend(fields);
                        }
                    }
                    _ => {}
                }
            }
            for member in members {
                if let Some(node) = nodes.get(member) {
                    result
                        .entry(node.name.clone())
                        .or_insert_with(BTreeSet::new)
                        .insert(member);
                }
            }
            for &edge_id in &view.edges {
                let Some(edge) = self.edges.get(edge_id) else {
                    continue;
                };
                let Some(target) = self.views.get(edge.target_view) else {
                    continue;
                };
                if edge.role == "supplied_component" {
                    if let Some(formal) = edge.binding_formal {
                        if let Some(node) = nodes.get(formal) {
                            result
                                .entry(edge.alias.clone().unwrap_or_else(|| node.name.clone()))
                                .or_insert_with(BTreeSet::new)
                                .insert(formal);
                        }
                    }
                } else if let Some(alias) = &edge.alias {
                    result
                        .entry(alias.clone())
                        .or_insert_with(BTreeSet::new)
                        .insert(target.facade);
                }
                if matches!(edge.role, "owned_base" | "shared_base") {
                    pending.push(edge.target_view);
                }
            }
        }
        if mode == "initial" {
            if let Some(view) = self.views.get(view) {
                for scope in &view.lexical_scopes {
                    for &member in &scope.members {
                        if let Some(node) = nodes.get(member) {
                            result
                                .entry(node.name.clone())
                                .or_insert_with(BTreeSet::new)
                                .insert(member);
                        }
                    }
                }
            }
        }
        if let Some(view) = self.views.get(root_view) {
            if view.role == "surface_projection"
                || nodes
                    .get(view.definition)
                    .is_some_and(|node| node.kind == Kind::Module)
            {
                let target = if view.role == "surface_projection" {
                    view.facade
                } else {
                    self.views
                        .iter()
                        .find(|candidate| candidate.projection_of == Some(root_view))
                        .map_or(view.facade, |candidate| candidate.facade)
                };
                result.entry("Surface".into()).or_default().insert(target);
            }
        }
        result
    }

    pub(in crate::resolved_graph) fn suffix_views(
        &self,
        nodes: &[Node],
        declaration: usize,
    ) -> BTreeSet<usize> {
        let mut result = BTreeSet::new();
        let mut seen = BTreeSet::new();
        let mut pending = vec![self.canonical_reference(declaration)];
        while let Some(index) = pending.pop() {
            if !seen.insert(index) {
                continue;
            }
            if let Some(view) = self.namespace_view(index) {
                result.insert(view);
                continue;
            }
            match &nodes[index].view {
                View::Alias { target } => pending.push(*target),
                View::Field { declared_type } => pending.push(*declared_type),
                View::Resource {
                    row_type: Some(row),
                    ..
                } => pending.push(*row),
                View::Type { fields } | View::CheckedResource { fields, .. } => {
                    pending.extend(fields.iter().copied())
                }
                View::CheckedType {
                    fields, base_type, ..
                } => {
                    if fields.is_empty() {
                        pending.push(*base_type);
                    } else {
                        pending.extend(fields.iter().copied());
                    }
                }
                _ => {}
            }
        }
        result
    }
}
