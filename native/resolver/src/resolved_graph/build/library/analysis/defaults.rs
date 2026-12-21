//! Stored field defaults in their owning declaration frame.
use super::*;

impl<'a> Library<'a> {
    pub(super) fn optional_payload(&self, ty: TermId) -> Option<TermId> {
        let store = &self.session.store;
        let Term::Application {
            family, arguments, ..
        } = *store.term(store.unalias(ty))
        else {
            return None;
        };
        let Term::Family { symbol, .. } = *store.term(family) else {
            return None;
        };
        if Some(symbol) != self.session.core.intrinsic("optional") {
            return None;
        }
        store.elements(arguments).next()
    }

    fn default_atom(&self, mut site: &'a Value) -> &'a Value {
        let g = self.session.core.grammar();
        while matches!(g.rule(site), "boolean_sequence" | "grouped") && nodes(site).count() == 1 {
            site = nodes(site).next().unwrap();
        }
        site
    }

    // For a stored field, a required runtime value supplies a typed input.
    // It cannot participate in a compile-time argument or constant expression.
    pub(in crate::resolved_graph::build::library) fn required_default(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        scope: crate::declarations::model::ScopeId,
        env: EnvironmentId,
        required: TermId,
        fact: &Json,
    ) -> bool {
        let atom = self.default_atom(site);
        let core = &self.session.core;
        if !core.grammar().is(atom, "path") || nodes(atom).count() != 1 {
            return false;
        }
        let Some(target) = first_text(atom).and_then(|name| core.lookup(name, scope)) else {
            return false;
        };
        let value = core.symbol(target);
        if value.kind() != Kind::Value
            || !value
                .origin
                .node()
                .is_some_and(|n| core.grammar().is(n, "host_requirement"))
        {
            return false;
        }
        let outer = value.scope;
        let Some(ty) = value.declaration().and_then(|d| d.declared_type) else {
            self.fail(id, site, "E_TYPE", "expected a typed value requirement");
            return true;
        };
        let Some(actual) = self.checked_term(id, ty, outer, env) else {
            return true;
        };
        let expected = self.host_result_constraint(id, env, actual, required);
        let store = &self.session.store;
        if !self.selected
            && (store.contains_dependent(actual) || store.contains_dependent(expected))
        {
            self.obligation(id, site, "field default", None, fact);
        } else if !store.equivalent(actual, expected) {
            self.fail(id, site, "E_TYPE", "incompatible required value");
        }
        true
    }

    // Check scalar literals against the direct carrier. The intent and its
    // runtime validation stay attached to the field's original declared type.
    pub(in crate::resolved_graph::build::library) fn literal_constraint(
        &mut self,
        id: SymbolId,
        site: &'a Value,
        env: EnvironmentId,
        ty: TermId,
        fact: &Json,
    ) -> TermId {
        let atom = self.default_atom(site);
        let g = self.session.core.grammar();
        let scalar = match g.rule(atom) {
            "true" | "false" | "string" | "number" => true,
            "negate" => nodes(atom)
                .next()
                .is_some_and(|n| g.is(self.default_atom(n), "number")),
            _ => false,
        };
        if !scalar {
            return ty;
        }
        let mut inner = ty;
        while let Some(payload) = self.optional_payload(inner) {
            inner = payload;
        }
        let Some((owner, frame)) = self.row(inner, env) else {
            return ty;
        };
        let s = self.session.core.symbol(owner);
        if s.kind() != Kind::Intent {
            return ty;
        }
        let Some(base) = s.declaration().and_then(|d| d.declared_type) else {
            return ty;
        };
        let scope = s.members().unwrap_or(s.scope);
        let Some(carrier) = self.checked_term(id, base, scope, frame) else {
            return ty;
        };
        if !self.selected && self.session.store.contains_dependent(carrier) {
            self.obligation(id, site, "field default", None, fact);
        }
        carrier
    }
}
