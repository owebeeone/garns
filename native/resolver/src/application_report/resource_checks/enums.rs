//! Closed enum declarations retain actual variant symbols and nominal identity.
use super::*;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_enum_type(&mut self, symbol: SymbolId, env: EnvironmentId) -> bool {
        let view = self.session.core.symbol(symbol);
        if view.kind() == Kind::EnumVariant {
            if let crate::declarations::model::ScopeRole::Owned(owner) =
                self.session.core.scope(view.scope).role
            {
                if self.session.core.symbol(owner).kind() == Kind::Enum {
                    let owner_env = self.session.declaration_environment(owner, env);
                    self.check(owner, owner_env);
                    return true;
                }
            }
            self.unsupported(symbol, "enum variant has no checked declaring enum");
            return true;
        }
        if view.kind() != Kind::Enum {
            return false;
        }
        let Some(at) = view.origin.node() else {
            return true;
        };
        let note = self.session.core.note(symbol);
        let g = self.session.core.grammar();
        let mut names = HashSet::new();
        let mut valid = true;
        for variant in g.named(at, "enum_name") {
            let name = descendant_tokens(variant)
                .map(|token| token.text.as_str())
                .collect::<String>();
            if !names.insert(name) {
                valid = false;
                let (line, column) = position(variant);
                let existing = self
                    .session
                    .core
                    .diagnostics()
                    .iter()
                    .find(|diagnostic| {
                        diagnostic.code == "E_DUPLICATE"
                            && diagnostic.file == note.file
                            && diagnostic.line == line
                            && diagnostic.column == column
                    })
                    .cloned();
                if let Some(diagnostic) = existing {
                    self.diagnostics.record(diagnostic);
                } else {
                    self.resource_error(symbol, variant, "E_DUPLICATE", "duplicate enum variant");
                }
            }
        }
        if valid {
            self.enum_types.insert((symbol, env));
        }
        true
    }

    pub(in crate::application_report) fn enum_type(
        &mut self,
        term: TermId,
        inherited_env: EnvironmentId,
    ) -> Option<TermId> {
        let term = self.resource_shape_type(term, inherited_env);
        let (symbol, selected_env) = self.context(term)?;
        let env = if selected_env == self.session.store.empty_environment() {
            inherited_env
        } else {
            selected_env
        };
        match self.session.core.symbol(symbol).kind() {
            Kind::Enum => {
                self.check(symbol, env);
                self.enum_types.contains(&(symbol, env)).then_some(term)
            }
            Kind::EnumVariant => self.enum_variant_type(term, env),
            _ => None,
        }
    }

    pub(super) fn enum_variant_type(
        &mut self,
        term: TermId,
        inherited_env: EnvironmentId,
    ) -> Option<TermId> {
        let (symbol, env) = self.context(term)?;
        let view = self.session.core.symbol(symbol);
        if view.kind() != Kind::EnumVariant {
            return None;
        }
        let crate::declarations::model::ScopeRole::Owned(owner) =
            self.session.core.scope(view.scope).role
        else {
            return None;
        };
        let owner_view = self.session.core.symbol(owner);
        let name = owner_view
            .origin
            .node()
            .and_then(|node| self.session.core.grammar().first(node, "name"))?;
        let scope = owner_view.scope;
        let env = if env == self.session.store.empty_environment() {
            inherited_env
        } else {
            env
        };
        self.resolve_type(name, scope, env)
    }
}
