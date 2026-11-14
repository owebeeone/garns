//! Publish only the contextual identity retained by the successful member task.
use super::*;
use crate::resolved_graph::components::ReferenceLinks;

impl<'a> Builder<'_, 'a> {
    pub(super) fn contextual_field_view(
        &mut self,
        term: TermId,
        site: SymbolId,
        environment: EnvironmentId,
    ) -> Result<Option<usize>, Error> {
        let Some((referent_term, owner_term)) = self.session.contextual_field(term) else {
            return Ok(None);
        };
        if let Some(&field) = self
            .v2_state
            .contextual_fields
            .get(&(referent_term, owner_term))
        {
            return Ok(Some(field));
        }
        let referent = self.v2_target(referent_term, site, environment)?;
        let owner = self.v2_target(owner_term, site, environment)?;
        // Publishing the selected owner may itself expose this member. Reuse
        // that completed reference instead of allocating a second pair.
        if let Some(&field) = self
            .v2_state
            .contextual_fields
            .get(&(referent_term, owner_term))
        {
            return Ok(Some(field));
        }
        let View::Field { declared_type } = self.nodes[referent].view else {
            return Err(self.unsupported(site, "contextual member referent is not a checked field"));
        };
        if self.nodes[referent].kind != Kind::Field
            || !matches!(
                self.nodes[owner].kind,
                Kind::Source | Kind::View | Kind::Target
            )
        {
            return Err(
                self.unsupported(site, "contextual member has an invalid checked role owner")
            );
        }
        let bindings = self.contextual_field_bindings(referent, site)?;
        let canonical = &self.nodes[referent];
        let field = self.nodes.len();
        self.nodes.push(Node {
            name: canonical.name.clone(),
            kind: Kind::Field,
            path: canonical.path.clone(),
            origin: canonical.origin.clone(),
            view: View::Field { declared_type },
            context: Context {
                role: "contextual_field",
                arguments: canonical.context.arguments.clone(),
                bindings,
                definition: canonical.context.definition.clone(),
                identity_owner: None,
                identity_anchor: None,
            },
        });
        self.v2_state
            .contextual_fields
            .insert((referent_term, owner_term), field);
        self.v2_state.supported.insert(field);
        self.v2_sync();
        self.v2_state.metadata.reference_links[field] = ReferenceLinks {
            semantic_reference: None,
            referent: Some(referent),
            role_owner: Some(owner),
        };
        // No physical owner, view membership or routine roots are copied.
        self.v2_state.metadata.owners[field] = None;
        self.v2_state.metadata.declaration_views[field] = None;
        Ok(Some(field))
    }

    fn contextual_field_bindings(
        &self,
        referent: usize,
        site: SymbolId,
    ) -> Result<Vec<(usize, Target)>, Error> {
        let mut current = Some(referent);
        let mut seen = BTreeSet::new();
        while let Some(index) = current {
            if !seen.insert(index) {
                return Err(
                    self.unsupported(site, "contextual field has cyclic published context owners")
                );
            }
            let Some(node) = self.nodes.get(index) else {
                return Err(self.unsupported(
                    site,
                    "contextual field has a dangling published context owner",
                ));
            };
            if !node.context.bindings.is_empty() {
                return Ok(node.context.bindings.clone());
            }
            current = node.context.identity_owner;
        }
        Ok(Vec::new())
    }
}
