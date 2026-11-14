//! Checked anonymous rows use real synthetic declarations and computed fields.
use super::*;

impl<'a> Builder<'_, 'a> {
    pub(super) fn checked_query_row(&mut self, term: TermId, site: SymbolId) -> Result<Option<usize>, Error> {
        if let Some(&node) = self.query_rows.get(&term) {
            return Ok(Some(node));
        }
        let Some(facts) = self.query_row_sources.get(&term).cloned() else {
            return Ok(None);
        };
        let fact = facts.query_rows[&term].clone();
        let root = facts.queries.iter().find_map(|(&root, query)| {
            (query.result_row == term).then_some(root)
        }).ok_or_else(|| self.unsupported(site, "anonymous row lacks its checked query root"))?;
        let expression = &facts.expressions[root];
        let owner = *self.expression_owners.get(&(expression.owner, expression.environment))
            .ok_or_else(|| self.unsupported(site, "anonymous row lacks its checked expression owner"))?;
        let syntax = self.session.core.symbol(fact.symbol).origin.node()
            .ok_or_else(|| self.unsupported(site, "anonymous row lacks its real source occurrence"))?;
        let declaration = self.session.core.symbol(expression.owner).origin.node()
            .ok_or_else(|| self.unsupported(site, "anonymous row owner lacks its source declaration"))?;
        let mut entries = vec![(declaration, None, 0usize)];
        let mut stack = vec![0usize];
        let mut found = None;
        while let Some(index) = stack.pop() {
            let node = entries[index].0;
            if std::ptr::eq(node, syntax) {
                found = Some(index);
                break;
            }
            for (ordinal, child) in children(node).iter().enumerate().rev() {
                let child_index = entries.len();
                entries.push((child, Some(index), ordinal));
                stack.push(child_index);
            }
        }
        let mut index = found.ok_or_else(|| self.unsupported(site, "anonymous row is outside its checked owner"))?;
        let mut occurrence = Vec::new();
        while let Some(parent) = entries[index].1 {
            occurrence.push(entries[index].2);
            index = parent;
        }
        occurrence.reverse();
        let row = self.append(fact.symbol, View::Type { fields: Vec::new() });
        self.query_rows.insert(term, row);
        self.nodes[row].context = Context {
            role: "query_row",
            identity_owner: Some(owner),
            definition: Some(serde_json::json!(["query_row", occurrence]).to_string()),
            ..Context::default()
        };
        let mut fields = Vec::new();
        for field in fact.fields {
            let node = self.append(field.symbol, View::Base);
            self.nodes[node].path = self.nodes[row].path.iter().cloned().chain(std::iter::once(self.nodes[node].name.clone())).collect();
            self.nodes[node].context = Context {
                role: "owned_field",
                identity_owner: Some(row),
                definition: self.header(field.symbol),
                ..Context::default()
            };
            self.v2_register_checked_field(field.symbol, fact.environment, node);
            fields.push((node, field.value_type));
        }
        self.nodes[row].view = View::Type { fields: fields.iter().map(|(field, _)| *field).collect() };
        for (field, ty) in fields {
            let declared_type = self.v2_target(ty, site, fact.environment)?;
            self.nodes[field].view = View::Field { declared_type };
        }
        Ok(Some(row))
    }
}
