//! Formats declare a carrier and reference-bearing canonical properties.
//! Limits and operation labels are facts; checking them does not prove a codec.
use super::*;
impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_format(&mut self, symbol: SymbolId, env: EnvironmentId) {
        let view = self.session.core.symbol(symbol);
        let Some(at) = view.origin.node() else {
            return;
        };
        let scope = view.scope;
        let local_scope = view.members().unwrap_or(scope);
        let typed = view
            .declaration()
            .and_then(|declaration| declaration.declared_type);
        let before = self.diagnostics.attempted_epoch();
        let deferred = self.defer_epoch;
        if !self.type_active.insert((symbol, env)) {
            self.representation_error(
                symbol,
                at,
                DomainError::new("E_ALIAS_CYCLE", "cyclic format carrier declaration"),
                &[symbol],
            );
            return;
        }
        let carrier = typed.and_then(|typed| self.resolve_type(typed, local_scope, env));
        if let Some(carrier) = carrier {
            self.usage_type(symbol, env, carrier);
            if self.session.store.contains_dependent(carrier) && !self.abstract_schema_type(carrier)
            {
                self.defer_reference(symbol, carrier, typed.unwrap_or(at), "<format carrier>");
            }
        }
        for property in nodes(at)
            .filter(|node| self.session.core.grammar().rule(node) == "format_property")
            .collect::<Vec<_>>()
        {
            if first_text(property) == Some("canonical") {
                if let Some(path) = nodes(property).next() {
                    if let Some(reference) = self.resolve(path, local_scope, env) {
                        self.usage_edge(symbol, env, reference, path);
                    }
                }
            }
        }
        if self.diagnostics.attempted_epoch() == before && self.defer_epoch == deferred {
            if let Some(carrier) = carrier {
                self.type_facts.insert(
                    (symbol, env),
                    super::super::resource_checks::TypeFact {
                        carrier,
                        validation_root: None,
                        validator: None,
                        existence: None,
                    },
                );
            }
        }
        self.type_active.remove(&(symbol, env));
    }
}
