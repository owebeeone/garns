use super::*;

impl Metadata {
    pub(in crate::resolved_graph) fn inventory(
        &self,
        nodes: &[Node],
        primary: usize,
    ) -> Result<Vec<usize>, Error> {
        enum Frame {
            View(usize),
            Declaration(usize),
        }
        let mut pending = vec![Frame::View(primary)];
        let mut seen_views = BTreeSet::new();
        let mut seen_declarations = BTreeSet::new();
        let definitions: BTreeSet<_> = self.views.iter().map(|view| view.definition).collect();
        let mut result = Vec::new();
        while let Some(frame) = pending.pop() {
            match frame {
                Frame::View(index) => {
                    if !seen_views.insert(index) {
                        continue;
                    }
                    let view = self
                        .views
                        .get(index)
                        .ok_or_else(|| bad("dangling component view"))?;
                    if view.role == "surface_projection" {
                        continue;
                    }
                    for &edge in view.edges.iter().rev() {
                        let edge = self
                            .edges
                            .get(edge)
                            .ok_or_else(|| bad("dangling component edge"))?;
                        pending.push(Frame::View(edge.target_view));
                    }
                    pending.extend(view.members.iter().rev().copied().map(Frame::Declaration));
                }
                Frame::Declaration(index) => {
                    let node = nodes
                        .get(index)
                        .ok_or_else(|| bad("dangling inventory declaration"))?;
                    if self.canonical_reference(index) != index
                        || self.contextual_referent(index).is_some()
                        || definitions.contains(&index)
                        || matches!(
                            node.kind,
                            Kind::Module
                                | Kind::World
                                | Kind::Instance
                                | Kind::Shared
                                | Kind::Parameter
                                | Kind::Local
                                | Kind::ProjectionRow
                        )
                        || !seen_declarations.insert(index)
                    {
                        continue;
                    }
                    result.push(index);
                    if matches!(
                        node.kind,
                        Kind::Record | Kind::Trait | Kind::Context | Kind::ValueType
                    ) {
                        if let Some(view) = self.namespace_view(index) {
                            pending.extend(
                                self.views[view]
                                    .members
                                    .iter()
                                    .rev()
                                    .copied()
                                    .map(Frame::Declaration),
                            );
                        } else if let View::Type { fields } | View::CheckedType { fields, .. } =
                            &node.view
                        {
                            pending.extend(fields.iter().rev().copied().map(Frame::Declaration));
                        }
                    }
                }
            }
        }
        Ok(result)
    }
}
