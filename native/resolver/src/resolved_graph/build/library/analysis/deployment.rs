//! Resolve deployment references in the selected consumer's environment.
//! External selectors are declarations, never evidence of a live backend.
use super::*;

impl<'a> Library<'a> {
    pub(super) fn configuration(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        part: &'a Value,
        walk: &mut Walk,
    ) {
        let g = self.session.core.grammar();
        let scope = self.session.core.symbol(id).members().unwrap();
        let role = first_text(part).unwrap_or_default();
        let mut refs = vec![];
        match g.rule(part) {
            "deployment_property" if matches!(role, "binding" | "transactions") => {
                let path = g.first(part, "path").unwrap();
                let words = descendant_tokens(path)
                    .map(|t| t.text.as_str())
                    .collect::<Vec<_>>();
                if words.iter().enumerate().any(|(i, w)| {
                    if i % 2 == 1 {
                        *w != "."
                    } else {
                        !w.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    }
                }) {
                    self.fail(
                        id,
                        path,
                        "E_CONFIGURATION_KIND",
                        "expected a static selector",
                    );
                    return;
                }
                let labels = g
                    .first(part, "name_list")
                    .map(|l| nodes(l).filter_map(first_text).collect::<Vec<_>>())
                    .unwrap_or_default();
                let (line, column) = position(part);
                walk.external.push(json!({"kind":if role=="binding"{"external binding declaration"}else{"transaction strategy selector"},"name":words.join(""),"capabilities":labels,"file":self.session.core.note(id).file,"line":line,"column":column}));
                return;
            }
            "publication" | "placement" | "deployment_property" if role != "world" => {
                for path in g.named(part, "path") {
                    if g.is(part, "publication")
                        && descendant_tokens(path)
                            .map(|t| t.text.as_str())
                            .eq(["cross_store_strong_operations"])
                    {
                        let (line, column) = position(path);
                        walk.external.push(json!({"kind":"publication operation selector","name":"cross_store_strong_operations","file":self.session.core.note(id).file,"line":line,"column":column}));
                    } else {
                        refs.push((path, g.is(part, "placement"), false));
                    }
                }
                for target in g.named(part, "placement_path") {
                    refs.push((
                        g.first(target, "path").unwrap(),
                        false,
                        crate::cst::has_token(target, ".*"),
                    ));
                }
            }
            "projection_decl" | "replica_decl" if !self.selected => {}
            "representation_overlay" if !self.selected => self.overlay(id, env, part, scope),
            "projection_decl" | "replica_decl" | "representation_overlay" => {
                self.fail(
                    id,
                    part,
                    "E_NATIVE_REPORT_UNSUPPORTED",
                    "unchecked deployment overlay or copy",
                );
            }
            _ => return,
        }
        for (path, store, wildcard) in refs {
            match self.session.resolve_scheduled(path, scope, env) {
                Err(d) => self.record(id, d),
                Ok(t) => {
                    let term = self.session.store.unalias(t);
                    // A component selector names a concrete provider, including
                    // its enclosing bindings. It does not itself name a store.
                    let selected = if wildcard
                        && matches!(self.session.store.term(term), Term::Component { .. })
                    {
                        context(&mut self.session, term)
                    } else {
                        self.row(term, env)
                    };
                    if let Some((symbol, bound)) = selected
                        && (!store || self.session.core.symbol(symbol).kind() == Kind::Store)
                    {
                        walk.configuration.push(json!({"role":role,"owner":self.selection(id,env),"selection":self.selection(symbol,bound)}));
                    } else {
                        self.fail(
                            id,
                            path,
                            "E_CONFIGURATION_KIND",
                            "invalid configuration reference or authority store",
                        );
                    }
                }
            }
        }
    }
}

impl<'a> Library<'a> {
    fn store_backend(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        path: &'a Value,
        scope: ScopeId,
    ) -> Option<String> {
        let term = self.checked_term(id, path, scope, env)?;
        let g = self.session.core.grammar();
        if let Some((owner, _)) = self.row(term, env)
            && self.session.core.symbol(owner).kind() == Kind::Store
            && let Some(site) = self.session.core.symbol(owner).origin.node()
            && let Some(ctor) = g.first(site, "backend_constructor")
            && let Some(label) = g.token_named(ctor, "STRING")
            && let Ok(name) = serde_json::from_str(&label.text)
        {
            return Some(name);
        }
        self.fail(
            id,
            path,
            "E_REPRESENTATION_STORE",
            "expected a selected store",
        );
        None
    }

    fn overlay(&mut self, id: SymbolId, env: EnvironmentId, part: &'a Value, scope: ScopeId) {
        let g = self.session.core.grammar();
        let mut parts = nodes(part);
        let Some(backend) = self.store_backend(id, env, parts.next().unwrap(), scope) else {
            return;
        };
        if crate::cst::has_token(part, "at") {
            self.fail(
                id,
                part,
                "E_UNSUPPORTED_LEAF_OVERLAY",
                "leaf overrides need a resolved field domain",
            );
            return;
        }
        while let Some(logical) = parts.next() {
            if !g.is(logical, "type_ref") {
                self.fail(
                    id,
                    logical,
                    "E_UNSUPPORTED_LEAF_OVERLAY",
                    "expected an explicit logical type",
                );
                return;
            }
            self.mapping(id, env, logical, parts.next().unwrap(), &backend);
        }
    }

    pub(in crate::resolved_graph::build::library) fn check_copy(
        &mut self,
        id: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) {
        let g = self.session.core.grammar();
        let scope = self.session.core.symbol(id).scope;
        let mut paths = g.named(at, "path");
        let source = paths.next().unwrap();
        let Some(resource) = self.checked_term(id, source, scope, env) else {
            return;
        };
        if !self
            .row(resource, env)
            .is_some_and(|(owner, _)| self.session.core.symbol(owner).kind() == Kind::Target)
        {
            self.fail(
                id,
                source,
                "E_CONFIGURATION_KIND",
                "expected a resource to copy",
            );
            return;
        }
        self.store_backend(id, env, paths.next().unwrap(), scope);
        for prop in g.named(g.first(at, "copy_body").unwrap(), "copy_property") {
            if let Some(path) = g.first(prop, "path") {
                self.store_backend(id, env, path, scope);
            }
            if let Some(list) = g.first(prop, "name_list") {
                let order = first_text(prop) == Some("order");
                if !order && descendant_tokens(list).map(|t| t.text.as_str()).eq(["all"]) {
                    continue;
                }
                for field in g.named(list, "name") {
                    let name = first_text(field).unwrap();
                    if order && matches!(name, "authority_epoch" | "revision") {
                        continue;
                    }
                    match self
                        .session
                        .executable_member(resource, field, scope, env, name)
                    {
                        Err(d) => self.record(id, d),
                        Ok(term)
                            if self.row(term, env).is_some_and(|(s, _)| {
                                self.session.core.symbol(s).kind() == Kind::Field
                            }) => {}
                        Ok(_) => self.fail(id, field, "E_MEMBER", "expected a stored field"),
                    }
                }
            }
        }
    }
}
