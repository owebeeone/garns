use super::*;
impl<'s, 'a> State<'s, 'a> {
    pub(in crate::application_report) fn check_representation_overlay(
        &mut self,
        owner: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) {
        let view = self.session.core.symbol(owner);
        let scope = view.members().unwrap_or(view.scope);
        let g = self.session.core.grammar();
        if descendant_tokens(at).any(|token| token.text == "at") {
            self.representation_error(owner,at,DomainError::new("E_UNSUPPORTED_LEAF_OVERLAY","leaf override needs resolved field-domain projection before representation admission"),&[]);
            return;
        }
        let Some(store_path) = g.first(at, "path") else {
            return;
        };
        let Some(store) = self.resolve(store_path, scope, env) else {
            return;
        };
        let Some(backend) = self.representation_store(owner, store, scope, at) else {
            return;
        };
        let mut logical = None;
        for child in nodes(at) {
            if g.rule(child) == "type_ref" {
                logical = self.resolve_type(child, scope, env);
            } else if g.rule(child) == "path" && !std::ptr::eq(child, store_path) {
                let Some(logical) = logical.take() else {
                    self.representation_error(owner,child,DomainError::new("E_UNSUPPORTED_LEAF_OVERLAY","leaf override needs resolved field-domain projection before representation admission"),&[]);
                    continue;
                };
                if let Some(implementation) = self.resolve(child, scope, env) {
                    self.check_numeric_mapping(
                        owner,
                        logical,
                        implementation,
                        &backend,
                        scope,
                        env,
                        child,
                    );
                }
            }
        }
    }
    fn representation_store(
        &mut self,
        owner: SymbolId,
        store: TermId,
        _scope: ScopeId,
        at: &Value,
    ) -> Option<String> {
        let (symbol, _) = self.context(store)?;
        if self.session.core.symbol(symbol).kind() != Kind::Store {
            self.representation_error(
                owner,
                at,
                DomainError::new("E_REPRESENTATION_STORE", "overlay needs a selected store"),
                &[symbol],
            );
            return None;
        }
        let node = self.session.core.symbol(symbol).origin.node()?;
        let constructor = self
            .session
            .core
            .grammar()
            .first(node, "backend_constructor")?;
        descendant_tokens(constructor)
            .find_map(|token| serde_json::from_str::<String>(&token.text).ok())
    }
    pub(in crate::application_report) fn check_representation_configuration(
        &mut self,
        owner: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
    ) -> bool {
        let g = self.session.core.grammar();
        match g.rule(at) {
            "representation_overlay" => {
                self.check_representation_overlay(owner, env, at);
                true
            }
            "placement" => {
                let scope = self
                    .session
                    .core
                    .symbol(owner)
                    .members()
                    .unwrap_or(self.session.core.symbol(owner).scope);
                for (index, path) in nodes(at).enumerate() {
                    let path = if g.rule(path) == "placement_path" {
                        g.first(path, "path").unwrap_or(path)
                    } else {
                        path
                    };
                    if let Some(target) = self.resolve(path, scope, env) {
                        if index == 0
                            && !self.context(target).is_some_and(|(symbol, _)| {
                                self.session.core.symbol(symbol).kind() == Kind::Store
                            })
                        {
                            self.representation_error(
                                owner,
                                at,
                                DomainError::new(
                                    "E_CONFIGURATION_KIND",
                                    "authority target is not a store",
                                ),
                                &[],
                            );
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }
    pub(super) fn check_representation_copy(&mut self, owner: SymbolId, env: EnvironmentId) {
        let view = self.session.core.symbol(owner);
        let Some(at) = view.origin.node() else {
            return;
        };
        let scope = view.scope;
        let g = self.session.core.grammar();
        let paths = nodes(at)
            .filter(|node| g.rule(node) == "path")
            .collect::<Vec<_>>();
        let Some(target_path) = paths.first() else {
            return;
        };
        let Some(target) = self.resolve(target_path, scope, env) else {
            return;
        };
        let row = self.relation_fact(target, target_path).map(|fact| fact.row);
        for store_path in paths.iter().skip(1) {
            self.resolve(store_path, scope, env);
        }
        if let Some(body) = g.first(at, "copy_body") {
            for property in nodes(body) {
                match first_text(property).unwrap_or_default() {
                    "source" => {
                        for path in nodes(property) {
                            self.resolve(path, scope, env);
                        }
                    }
                    "fields" | "order" => {
                        if let Some(row) = row {
                            for names in nodes(property) {
                                let names = nodes(names).collect::<Vec<_>>();
                                let keyword = first_text(property).unwrap_or_default();
                                if keyword == "fields"
                                    && names.len() == 1
                                    && first_text(names[0]) == Some("all")
                                {
                                    continue;
                                }
                                for name in names {
                                    if let Some(spelling) = first_text(name) {
                                        let keyword = first_text(property).unwrap_or_default();
                                        if keyword == "order"
                                            && matches!(spelling, "authority_epoch" | "revision")
                                        {
                                            continue;
                                        }
                                        self.representation_member(row, spelling, name, scope, env);
                                    }
                                }
                            }
                        }
                    }
                    "delivery" | "apply" | "read" | "authorize" => {}
                    _ => self.unsupported(owner, "copy property is not checked"),
                }
            }
        }
    }
}
