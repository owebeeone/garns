//! Publish canonical row/owned fields and selected contextual members from facts.
use super::*;

impl<'a> Builder<'_, 'a> {
    pub(super) fn owned_checked_relation(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        owner: usize,
    ) -> Result<usize, Error> {
        let environment = self.publication_environment(symbol, environment);
        if let Some(&node) = self.checked_declarations.get(&(symbol, environment)) {
            return Ok(node);
        }
        let node = self.reserve_checked(symbol, environment, owner, "owned_relation");
        let facts = self.checked_publication_facts(symbol, environment)?;
        let fact = facts.relations.get(&(symbol, environment)).cloned()
            .ok_or_else(|| self.unsupported(symbol, "relation has no checked publication fact"))?;
        let declared_row = self.v2_target(fact.row, symbol, fact.row_environment)?;
        self.nodes[node].view = View::Relation {
            declared_row,
            key_paths: fact.key,
            query: None,
            forwarded_fields: Vec::new(),
        };
        let mut forwarded_fields = Vec::new();
        for field in fact.forwarded_fields {
            forwarded_fields.push(self.v2_target(field, symbol, environment)?);
        }
        let query = fact.query_root.map(|root| self.publish_expression(root, &facts, &mut map(), &mut map(), node)).transpose()?;
        let View::Relation { forwarded_fields: target, query: target_query, .. } = &mut self.nodes[node].view else {
            unreachable!();
        };
        *target = forwarded_fields;
        *target_query = query;
        Ok(node)
    }

    pub(super) fn publish_resource_owned_fields(
        &mut self,
        resource: usize,
        symbol: SymbolId,
        environment: EnvironmentId,
        fields: &[crate::application_report::ResourceFieldFact],
    ) -> Result<(), Error> {
        let mut pending = Vec::new();
        for fact in fields {
            let (field, field_environment) = match *self.session.store.term(fact.declaration) {
                Term::Bound { symbol, environment, .. } => (symbol, environment),
                Term::Nominal { symbol, .. } => (symbol, environment),
                _ => return Err(self.unsupported(symbol, "owned resource field lacks an actual declaration")),
            };
            let node = self.append(field, View::Base);
            let mut path = self.nodes[resource].path.clone();
            path.push(self.nodes[node].name.clone());
            self.nodes[node].path = path;
            self.nodes[node].context = Context {
                role: "owned_field",
                identity_owner: Some(resource),
                definition: self.header(field),
                ..Context::default()
            };
            self.v2_register_checked_field(field, field_environment, node);
            pending.push((node, fact.declared_type));
        }
        for (node, term) in pending {
            let declared_type = self.v2_target(term, symbol, environment)?;
            self.nodes[node].view = View::Field { declared_type };
        }
        Ok(())
    }
}
