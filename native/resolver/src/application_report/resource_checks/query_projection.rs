//! Inferred projection fields use the shared runtime facts and real row declarations.
use super::*;
use crate::cst::has_token;

impl<'r, 's, 'a> RuntimeChecker<'r, 's, 'a> {
    pub(super) fn inferred_query_projection(
        &mut self,
        at: &'a Value,
        source: TermId,
        projected: &'a Value,
        joined: bool,
        children: &mut Vec<usize>,
    ) -> Option<(TermId, Vec<ProjectionFact>)> {
        let grammar = self.state.session.core.grammar();
        let before = self.state.diagnostics.attempted_epoch();
        let pending = self.state.defer_epoch;
        let mut projection: Vec<ProjectionFact> = Vec::new();
        let mut origins = Vec::new();
        for item in grammar.named(projected, "projection_item") {
            let parts = nodes(item).collect::<Vec<_>>();
            let label = parts
                .first()
                .and_then(|path| relations::plain_path(self.state, path));
            let Some(label) = label else {
                self.fail(
                    item,
                    "E_COLLECTION_PROJECTION",
                    "projection labels require a static field name",
                );
                continue;
            };
            if joined
                && (label.len() != 1 || projection.iter().any(|field| field.field == label[0]))
            {
                self.fail(
                    item,
                    "E_COLLECTION_PROJECTION",
                    "projection labels must be distinct output fields",
                );
                continue;
            }
            let rhs = *parts.last()?;
            let Some((ty, root)) = self.expression(rhs) else {
                continue;
            };
            let ty = if joined {
                self.collection_expression(root);
                self.collection_effective_type(root)?
            } else {
                ty
            };
            children.push(root);
            if !joined && !has_token(item, "=") {
                continue;
            }
            let name = label.join(".");
            let field = ProjectionFact {
                field: name.clone(),
                expression: root,
                value_type: ty,
                declaration: None,
            };
            if let Some(index) = projection.iter().position(|field| field.field == name) {
                projection[index] = field;
                origins[index] = item;
            } else {
                projection.push(field);
                origins.push(item);
            }
        }
        if self.state.diagnostics.attempted_epoch() != before || self.state.defer_epoch != pending {
            return None;
        }
        let row = self.state.allocate_projection_row(
            self.owner,
            self.scope,
            self.environment,
            at,
            source,
            &mut projection,
            &origins,
            joined,
        )?;
        Some((row, projection))
    }
}
