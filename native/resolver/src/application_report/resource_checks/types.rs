//! Concrete row and scalar constructor admission over scheduled terms.
use super::*;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_opaque_type(&mut self, symbol: SymbolId, env: EnvironmentId) -> bool {
        let view = self.session.core.symbol(symbol);
        if view.kind() != Kind::Primitive {
            return false;
        }
        let Some(at) = view.origin.node() else {
            return true;
        };
        if nodes(at).any(|node| self.session.core.grammar().rule(node) == "primitive_property") {
            self.unsupported(symbol, "native primitive properties are not yet checked");
        } else {
            self.opaque_types.insert((symbol, env));
        }
        true
    }

    pub(in crate::application_report) fn supported_resource_type(&mut self, term: TermId) -> bool {
        self.supported_resource_type_in(term, self.session.store.empty_environment())
    }

    pub(in crate::application_report) fn supported_resource_type_in(
        &mut self,
        term: TermId,
        inherited_env: EnvironmentId,
    ) -> bool {
        if self
            .query_rows
            .contains_key(&self.session.store.unalias(term))
        {
            return true;
        }
        if let Some((symbol, selected_env)) = self.context(term) {
            if matches!(
                self.session.core.symbol(symbol).kind(),
                Kind::Type | Kind::Intent | Kind::Format | Kind::ValueType
            ) && self
                .session
                .core
                .symbol(symbol)
                .declaration()
                .is_some_and(|declaration| declaration.declared_type.is_some())
            {
                let env = if selected_env == self.session.store.empty_environment() {
                    inherited_env
                } else {
                    selected_env
                };
                if self.type_active.contains(&(symbol, env)) {
                    if let Some(at) = self.session.core.symbol(symbol).origin.node() {
                        self.resource_error(
                            symbol,
                            at,
                            "E_ALIAS_CYCLE",
                            "cyclic type carrier declaration",
                        );
                    }
                    return false;
                }
                self.check(symbol, env);
                return self
                    .type_facts
                    .get(&(symbol, env))
                    .cloned()
                    .is_some_and(|fact| self.supported_resource_type_in(fact.carrier, env));
            }
        }
        if self.supported_type(term) {
            return true;
        }
        let term = self.canonical_type(term);
        if let Some((symbol, env)) = self.context(term) {
            let view = self.session.core.symbol(symbol);
            if view.kind() == Kind::Null {
                return true;
            }
            if view.kind() == Kind::Enum {
                let env = if env == self.session.store.empty_environment() {
                    inherited_env
                } else {
                    env
                };
                self.check(symbol, env);
                return self.enum_types.contains(&(symbol, env));
            }
            if matches!(view.kind(), Kind::Context | Kind::Trait | Kind::ValueType) {
                let env = if env == self.session.store.empty_environment() {
                    inherited_env
                } else {
                    env
                };
                let before = self.diagnostics.attempted_epoch();
                let pending = self.defer_epoch;
                self.check(symbol, env);
                // An active recursive body may refer to its own nominal shape.
                // Completed failed/deferred checks propagate through State.check.
                return self.interface_types.contains(&(symbol, env))
                    || self.checked.contains(&(symbol, env))
                        && self.diagnostics.attempted_epoch() == before
                        && self.defer_epoch == pending;
            }
            if view.kind() == Kind::Primitive {
                let env = if env == self.session.store.empty_environment() {
                    inherited_env
                } else {
                    env
                };
                self.check(symbol, env);
                return self.opaque_types.contains(&(symbol, env));
            }
            if view.kind() == Kind::BuiltinType && matches!(view.name.as_str(), "Float64" | "Unit")
            {
                return true;
            }
            if view.kind() == Kind::Record {
                let env = if env == self.session.store.empty_environment() {
                    self.session.declaration_environment(symbol, inherited_env)
                } else {
                    env
                };
                self.check(symbol, env);
                return true;
            }
        }
        if let Term::Application {
            family, arguments, ..
        } = *self.session.store.term(term)
        {
            let args = self.session.store.elements(arguments).collect::<Vec<_>>();
            if let Some((symbol, _)) = self.resource_family_context(family) {
                let view = self.session.core.symbol(symbol);
                let kind = view.kind();
                let name = view.name.clone();
                if kind == Kind::BuiltinType && name == "identity" && args.len() == 1 {
                    if let Some((resource, resource_env)) = self.context(args[0]) {
                        if self.session.core.symbol(resource).kind() == Kind::Target {
                            self.check(resource, resource_env);
                            return true;
                        }
                    }
                }
                if kind == Kind::BuiltinType
                    && matches!(name.as_str(), "list" | "set" | "optional")
                    && args.len() == 1
                {
                    return self.supported_resource_type_in(args[0], inherited_env);
                }
            }
        }
        false
    }

    pub(super) fn resource_shape_context(
        &mut self,
        term: TermId,
        env: EnvironmentId,
    ) -> Option<(SymbolId, EnvironmentId)> {
        let term = self.resource_shape_type(term, env);
        self.context(term)
    }

    pub(in crate::application_report) fn resource_shape_type(
        &mut self,
        mut term: TermId,
        inherited_env: EnvironmentId,
    ) -> TermId {
        let mut seen = HashSet::new();
        while seen.insert(term) {
            let Some((symbol, selected_env)) = self.context(term) else {
                break;
            };
            if !matches!(
                self.session.core.symbol(symbol).kind(),
                Kind::Type | Kind::Intent | Kind::Format | Kind::ValueType
            ) {
                break;
            }
            let env = if selected_env == self.session.store.empty_environment() {
                inherited_env
            } else {
                selected_env
            };
            self.check(symbol, env);
            let Some(fact) = self.type_facts.get(&(symbol, env)) else {
                break;
            };
            term = fact.carrier;
        }
        self.canonical_type(term)
    }

    pub(super) fn collection_nominal_type(
        &mut self,
        term: TermId,
        inherited_env: EnvironmentId,
    ) -> TermId {
        let term = self.session.store.unalias(term);
        if let Some((symbol, selected_env)) = self.context(term) {
            let kind = self.session.core.symbol(symbol).kind();
            if matches!(
                kind,
                Kind::Type | Kind::Intent | Kind::Format | Kind::ValueType
            ) {
                let env = if selected_env == self.session.store.empty_environment() {
                    inherited_env
                } else {
                    selected_env
                };
                self.check(symbol, env);
                if let Some(fact) = self.type_facts.get(&(symbol, env)).cloned() {
                    let carrier = self.collection_nominal_type(fact.carrier, env);
                    let identity = match *self.session.store.term(carrier) {
                        Term::Application { family, .. } => self
                            .resource_family_context(family)
                            .is_some_and(|(family, _)| {
                                self.session.core.symbol(family).kind() == Kind::BuiltinType
                                    && self.session.core.symbol(family).name == "identity"
                            }),
                        _ => false,
                    };
                    if kind == Kind::Type || identity {
                        return carrier;
                    }
                }
                return match *self.session.store.term(term) {
                    Term::Declared { reference, .. } => reference,
                    _ => term,
                };
            }
        }
        if let Term::Application {
            family,
            arguments,
            category,
        } = *self.session.store.term(term)
        {
            let args = self.session.store.elements(arguments).collect::<Vec<_>>();
            let args = args
                .into_iter()
                .map(|arg| self.collection_nominal_type(arg, inherited_env))
                .collect::<Vec<_>>();
            let arguments = self.session.store.pack(args);
            return self.session.store.intern(Term::Application {
                family,
                arguments,
                category,
            });
        }
        term
    }

    pub(in crate::application_report) fn resource_family_context(
        &mut self,
        term: TermId,
    ) -> Option<(SymbolId, EnvironmentId)> {
        match *self.session.store.term(self.session.store.unalias(term)) {
            Term::Family {
                symbol,
                environment,
                ..
            } => Some((symbol, environment)),
            _ => self.context(term),
        }
    }

    pub(super) fn stable_resource_key(&mut self, term: TermId) -> bool {
        let term = self.resource_shape_type(term, self.session.store.empty_environment());
        if self.supported_type(term) {
            return true;
        }
        if self
            .context(term)
            .is_some_and(|(symbol, _)| self.session.core.symbol(symbol).kind() == Kind::Enum)
        {
            return true;
        }
        if let Term::Application {
            family, arguments, ..
        } = *self.session.store.term(term)
        {
            let args = self.session.store.elements(arguments).collect::<Vec<_>>();
            if let Some((symbol, _)) = self.resource_family_context(family) {
                if self.session.core.symbol(symbol).kind() == Kind::BuiltinType
                    && self.session.core.symbol(symbol).name == "identity"
                    && args.len() == 1
                {
                    return self.context(args[0]).is_some_and(|(resource, _)| {
                        self.session.core.symbol(resource).kind() == Kind::Target
                    });
                }
            }
        }
        false
    }
}
