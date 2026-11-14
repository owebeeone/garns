//! Stored field traversal preserves scheduler identities, lexical bindings and presence.
use super::*;
use crate::declarations::references::{Step, spine};

pub(super) fn plain_path<'a>(state: &State<'_, 'a>, at: &'a Value) -> Option<Vec<String>> {
    let view = spine(state.session.core.grammar(), at).ok()??;
    let mut names = vec![view.name?.to_owned()];
    for step in view.steps {
        match step {
            Step::Member { name, .. } => names.push(name.to_owned()),
            _ => return None,
        }
    }
    Some(names)
}

impl<'s, 'a> State<'s, 'a> {
    pub(in crate::application_report) fn field_optional(&self, node: &Value) -> bool {
        crate::cst::has_token(node, "optional")
            || self
                .session
                .core
                .grammar()
                .first(node, "field_block")
                .is_some_and(|block| crate::cst::has_token(block, "optional"))
    }

    pub(super) fn resource_path(
        &mut self,
        symbol: SymbolId,
        owner_env: EnvironmentId,
        path: &'a Value,
        own: Option<(ScopeId, EnvironmentId)>,
        row: Option<(ScopeId, EnvironmentId)>,
        stable: bool,
    ) -> Option<(TermId, bool)> {
        let first = descendant_tokens(path).next().map(|t| t.text.as_str());
        // Choose the owning row before scheduling the full path. Do not retry a
        // failed resolution in a different lexical scope: that hides diagnostics.
        let selected = own
            .filter(|(scope, _)| {
                first.is_some_and(|name| {
                    self.session
                        .core
                        .names(*scope)
                        .iter()
                        .any(|(key, _)| key == name)
                })
            })
            .or(row)
            .or(own);
        let Some((scope, env)) = selected else {
            return None;
        };
        let grammar = self.session.core.grammar();
        let Ok(Some(spine)) = crate::declarations::references::spine(grammar, path) else {
            self.resource_error(
                symbol,
                path,
                "E_STATIC_PATH",
                "resource key needs a plain field path",
            );
            return None;
        };
        let mut scope = scope;
        let mut env = env;
        let mut part = spine.root;
        let mut steps = spine.steps.into_iter();
        let mut present = true;
        loop {
            let Some(name) = descendant_tokens(part).next().map(|t| t.text.as_str()) else {
                return None;
            };
            if !self
                .session
                .core
                .names(scope)
                .iter()
                .any(|(key, _)| key == name)
            {
                self.resource_error(symbol, part, "E_MEMBER", "resource row has no such field");
                return None;
            }
            let Some(term) = self.resolve(part, scope, env) else {
                return None;
            };
            if self.session.store.contains_dependent(term) {
                self.relation_deferred.insert((symbol, owner_env));
                self.defer_reference(symbol, term, path, "<resource field path>");
                return None;
            }
            let Some((field, _)) = self.context(term) else {
                self.resource_error(
                    symbol,
                    part,
                    "E_MEMBER",
                    "resource path must select a stored field",
                );
                return None;
            };
            if self.session.core.symbol(field).kind() != Kind::Field {
                self.resource_error(
                    symbol,
                    part,
                    "E_MEMBER",
                    "resource path must select a stored field",
                );
                return None;
            }
            if self
                .session
                .core
                .symbol(field)
                .origin
                .node()
                .is_some_and(|node| self.field_optional(node))
            {
                present = false;
                if stable {
                    self.resource_error(
                        symbol,
                        part,
                        "E_COLLECTION_KEY",
                        "key paths require present stored fields",
                    );
                    return None;
                }
            }
            let Some(typed) = self.field_value_type(term, env) else {
                return None;
            };
            if self.session.store.contains_dependent(typed) {
                self.relation_deferred.insert((symbol, owner_env));
                self.defer_reference(symbol, typed, path, "<resource field type>");
                return None;
            }
            match steps.next() {
                Some(crate::declarations::references::Step::Member { at, .. }) => {
                    let Some((record, selected_env)) = self.resource_shape_context(typed, env)
                    else {
                        self.resource_error(
                            symbol,
                            at,
                            "E_MEMBER",
                            "resource path field has no record members",
                        );
                        return None;
                    };
                    let Some(selected_scope) = self.session.core.symbol(record).members() else {
                        self.resource_error(
                            symbol,
                            at,
                            "E_MEMBER",
                            "resource path field has no record members",
                        );
                        return None;
                    };
                    scope = selected_scope;
                    env = if selected_env == self.session.store.empty_environment() {
                        self.session.declaration_environment(record, env)
                    } else {
                        selected_env
                    };
                    let Some(name) = nodes(at).next() else {
                        return None;
                    };
                    part = name;
                }
                Some(_) => {
                    self.resource_error(
                        symbol,
                        path,
                        "E_STATIC_PATH",
                        "resource key needs a plain field path",
                    );
                    return None;
                }
                None => {
                    if stable && !self.stable_resource_key(typed) {
                        self.resource_error(
                            symbol,
                            path,
                            "E_COLLECTION_KEY",
                            "key needs a present stable scalar",
                        );
                    }
                    return Some((typed, present));
                }
            }
        }
    }

    pub(super) fn field_value_type(
        &mut self,
        term: TermId,
        inherited_env: EnvironmentId,
    ) -> Option<TermId> {
        let (symbol, selected_env) = self.context(term)?;
        let env = if selected_env == self.session.store.empty_environment() {
            inherited_env
        } else {
            selected_env
        };
        if let Some(ty) = self.session.synthetic_field_type(symbol, env) {
            return Some(ty);
        }
        let view = self.session.core.symbol(symbol);
        if view.kind() != Kind::Field {
            return Some(term);
        }
        let typed = view.declaration()?.declared_type?;
        self.resolve_type(typed, view.scope, env)
    }
}
