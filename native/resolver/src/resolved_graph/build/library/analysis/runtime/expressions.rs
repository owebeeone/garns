//! Context-sensitive operands shared by the native runtime checker.
use super::*;

impl<'a> Library<'a> {
    // Only a declared key of a required single relationship is readable here.
    pub(super) fn relationship_key(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> Option<(TermId, EnvironmentId)> {
        let mut words = descendant_tokens(at).map(|x| x.text.as_str());
        let name = words.next()?;
        if words.next()? != "." {
            return None;
        }
        let field = words.next()?;
        if words.next().is_some() {
            return None;
        }
        let term = self.field_term(id, (id, env), name)?;
        let core = &self.session.core;
        let decl = core
            .symbol(core.names(core.symbol(id).members()?).get(name)?)
            .origin
            .node()?;
        let g = core.grammar();
        if crate::cst::child_tokens(self.field_modifiers(decl)).any(|x| x.text == "optional")
            || self.optional_payload(term).is_some()
        {
            return None;
        }
        let selected = self.endpoint(term, env, g.is(decl, "relationship_decl"))?;
        let resource = core.symbol(selected.0).origin.node()?;
        let body = g.first(g.first(resource, "resource_extent")?, "resource_body")?;
        let key = g.first(g.first(body, "identity_clause")?, "path_list")?;
        if !descendant_tokens(key).map(|x| x.text.as_str()).eq([field]) {
            return None;
        }
        let row = self.resource_record(selected)?;
        let ty = self.field_term(id, row, field)?;
        Some((ty, row.1))
    }

    // Keep the exact checked member and provider frame. Two creations
    // can select the same enum symbol with identical template arguments.
    pub(in crate::resolved_graph::build::library::analysis) fn retain_variant(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
        actual: TermId,
    ) -> Option<(SymbolId, EnvironmentId)> {
        let owner = self.enum_identity(actual)?;
        let Term::Bound { symbol, .. } = *self.session.store.term(self.session.store.unalias(actual))
        else {
            return None;
        };
        let key = std::ptr::from_ref(path) as usize;
        self.retained.enum_values.insert((id, env, key), (symbol, owner.0, owner.1));
        Some(owner)
    }

    // For ($ == E.only) or rhs the right side excludes E precisely when
    // the checked argument has two arms, one the singleton E and one exact.
    pub(in crate::resolved_graph::build::library::analysis) fn guarded_exact(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        input: TermId,
    ) -> Option<&'a Value> {
        let g = self.session.core.grammar();
        let mut parts = nodes(at);
        let guard = parts.next()?;
        let op = parts.next()?;
        let rhs = parts.next()?;
        if parts.next().is_some()
            || !g.is(guard, "comparison")
            || first_text(op) != Some("or")
            || !crate::cst::child_tokens(guard)
                .map(|x| x.text.as_str())
                .eq(["=="])
        {
            return None;
        }
        let mut operands = nodes(guard);
        if !g.is(operands.next()?, "validation_input") {
            return None;
        }
        let variant = operands.next()?;
        if !g.is(variant, "path") || nodes(variant).count() != 2 {
            return None;
        }
        let sym = self.session.core.symbol(id);
        let scope = sym.members().unwrap_or(sym.scope);
        let term = self.session.resolve_scheduled(variant, scope, env).ok()?;
        if !self.exact_complement(input, term, env) {
            return None;
        }
        self.retain_variant(id, env, variant, term)?;
        Some(rhs)
    }

    pub(in crate::resolved_graph::build::library::analysis) fn number_token(
        &self,
        site: &'a Value,
    ) -> Option<(&'a str, bool)> {
        let g = self.session.core.grammar();
        let mut atom = self.default_atom(site);
        let neg = g.is(atom, "negate");
        if neg {
            atom = self.default_atom(nodes(atom).next()?);
        }
        if !g.is(atom, "number") {
            return None;
        }
        Some((first_text(atom)?, neg))
    }
}
