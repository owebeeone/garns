//! A definition-time relation is not a concrete provider instance.
use super::*;
use crate::declarations::model::ScopeRole;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn defer_collection_scope(
        &mut self,
        owner: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> bool {
        let mut missing = Vec::new();
        let mut scope = Some(self.session.core.symbol(owner).scope);
        while let Some(current) = scope {
            let view = self.session.core.scope(current);
            if let ScopeRole::Owned(symbol) = view.role {
                missing.extend(
                    self.session
                        .core
                        .symbol(symbol)
                        .formals
                        .iter()
                        .copied()
                        .filter(|formal| self.session.store.binding(env, *formal).is_none()),
                );
            }
            scope = view.parent;
        }
        for formal in &missing {
            let view = self.session.core.symbol(*formal);
            let scope = view.scope;
            let name = view
                .origin
                .node()
                .and_then(|node| self.session.core.grammar().first(node, "name"));
            if let Some(name) = name {
                if let Some(term) = self.resolve(name, scope, env) {
                    self.defer_reference(owner, term, at, "<concrete collection analysis>");
                }
            }
        }
        if !missing.is_empty() {
            self.relation_deferred.insert((owner, env));
        }
        !missing.is_empty()
    }
}
