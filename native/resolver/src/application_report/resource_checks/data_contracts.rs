//! Materialized row layouts retain the concrete selected carrier and field types.
use super::relations::plain_path;
use super::*;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn collection_data_contracts(
        &mut self,
        owner: SymbolId,
        term: TermId,
        inherited_env: EnvironmentId,
        at: &'a Value,
        seen: &mut HashSet<(TermId, EnvironmentId)>,
    ) -> Vec<Json> {
        if !seen.insert((term, inherited_env)) {
            return Vec::new();
        }
        let selected = self.describe_authored_type(term);
        let mut contract = json!({"type":selected});
        let mut nested = Vec::new();
        let mut root = self.session.store.unalias(term);
        while let Term::Declared { reference, .. } = *self.session.store.term(root) {
            root = self.session.store.unalias(reference);
        }
        if let Term::Application {
            family, arguments, ..
        } = *self.session.store.term(root)
        {
            let args = self.session.store.elements(arguments).collect::<Vec<_>>();
            if let Some((symbol, _)) = self.resource_family_context(family) {
                if self.session.core.symbol(symbol).kind() == Kind::BuiltinType
                    && self.session.core.symbol(symbol).name == "identity"
                    && args.len() == 1
                {
                    let resource = args[0];
                    contract["resource"] = self.describe(resource);
                    if let Some((target, env)) = self.context(resource) {
                        if self.session.core.symbol(target).kind() == Kind::Target {
                            self.identity_data_contract(
                                owner,
                                target,
                                env,
                                at,
                                &mut contract,
                                &mut nested,
                            );
                        }
                    }
                } else {
                    contract["arguments"] = json!(
                        args.iter()
                            .map(|arg| self.describe_authored_type(*arg))
                            .collect::<Vec<_>>()
                    );
                    nested.extend(args.into_iter().map(|arg| (arg, inherited_env)));
                }
            }
        }
        if let Some((symbol, selected_env)) = self.context(term) {
            let view = self.session.core.symbol(symbol);
            let kind = view.kind();
            let scope = view.scope;
            let members = view.members();
            let declared = view.declaration().and_then(|d| d.declared_type);
            let env = if selected_env == self.session.store.empty_environment() {
                inherited_env
            } else {
                selected_env
            };
            if matches!(
                kind,
                Kind::Type | Kind::Intent | Kind::Format | Kind::ValueType
            ) && declared.is_some()
            {
                let node = view.origin.node();
                if node.is_some_and(|node| crate::cst::has_token(node, "subset")) {
                    self.unsupported(
                        owner,
                        "native collection subset contracts are not yet materialized",
                    );
                    return Vec::new();
                }
                if let Some(carrier) = declared
                    .and_then(|typed| self.resolve_type(typed, members.unwrap_or(scope), env))
                {
                    contract["carrier"] = self.describe_authored_type(carrier);
                    nested.push((carrier, env));
                    if node.is_some_and(|node| crate::cst::has_token(node, "requires")) {
                        if let Some(validation) =
                            self.collection_validator(owner, symbol, env, carrier, at)
                        {
                            contract["validation"] = validation;
                        }
                    }
                    if let Some(existence) = self
                        .type_facts
                        .get(&(symbol, env))
                        .and_then(|fact| fact.existence.clone())
                    {
                        contract["existence"] = json!(existence);
                    }
                }
            } else if kind == Kind::Enum {
                contract["variants"] = json!(
                    members
                        .map(|scope| self
                            .session
                            .core
                            .names(scope)
                            .iter()
                            .filter(|(_, symbol)| self.session.core.symbol(*symbol).kind()
                                == Kind::EnumVariant)
                            .map(|(name, _)| name.to_owned())
                            .collect::<Vec<_>>())
                        .unwrap_or_default()
                );
            } else if matches!(kind, Kind::Record | Kind::Trait | Kind::ValueType) {
                let mut fields = members
                    .map(|scope| {
                        self.session
                            .core
                            .names(scope)
                            .iter()
                            .filter(|(_, field)| {
                                self.session.core.symbol(*field).kind() == Kind::Field
                            })
                            .map(|(name, field)| (name.to_owned(), field))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                fields.sort_by(|a, b| a.0.cmp(&b.0));
                let mut layouts = Vec::new();
                for (name, field) in fields {
                    let field = self.session.core.symbol(field);
                    let optional = field
                        .origin
                        .node()
                        .is_some_and(|node| self.field_optional(node));
                    let field_scope = field.scope;
                    if let Some(typed) = field.declaration().and_then(|d| d.declared_type) {
                        if let Some(typed) = self.resolve_type(typed, field_scope, env) {
                            let typed = if optional {
                                RuntimeChecker::new(self, owner, field_scope, env)
                                    .optional_type(typed)
                            } else {
                                typed
                            };
                            layouts.push(json!({"name":name,"value_type":self.describe_authored_type(typed)}));
                            nested.push((typed, env));
                        }
                    }
                }
                contract["fields"] = json!(layouts);
            }
        }
        let mut result = vec![contract];
        for (typed, env) in nested {
            result.extend(self.collection_data_contracts(owner, typed, env, at, seen));
        }
        result
    }

    fn identity_data_contract(
        &mut self,
        owner: SymbolId,
        target: SymbolId,
        env: EnvironmentId,
        at: &'a Value,
        contract: &mut Json,
        nested: &mut Vec<(TermId, EnvironmentId)>,
    ) {
        let view = self.session.core.symbol(target);
        let scope = view.scope;
        let members = view.members();
        let node = view.origin.node();
        let typed = view.declaration().and_then(|d| d.declared_type);
        let row = typed.and_then(|typed| self.resolve_type(typed, scope, env));
        let row_scope = row
            .and_then(|row| self.resource_shape_context(row, env))
            .and_then(|(row, row_env)| {
                self.session.core.symbol(row).members().map(|scope| {
                    (
                        scope,
                        if row_env == self.session.store.empty_environment() {
                            env
                        } else {
                            row_env
                        },
                    )
                })
            });
        let g = self.session.core.grammar();
        let Some(body) = node
            .and_then(|node| g.first(node, "resource_extent"))
            .and_then(|extent| {
                g.first(extent, "resource_body").or_else(|| {
                    g.first(extent, "conformed_resource_extent")
                        .and_then(|extent| g.first(extent, "resource_body"))
                })
            })
        else {
            return;
        };
        let Some(identity) = g.first(body, "identity_clause") else {
            return;
        };
        if let Some(paths) = g.first(identity, "path_list") {
            let mut components = Vec::new();
            for path in nodes(paths) {
                if let Some((typed, _)) = self.resource_path(
                    target,
                    env,
                    path,
                    members.map(|scope| (scope, env)),
                    row_scope,
                    false,
                ) {
                    if let Some(parts) = plain_path(self, path) {
                        components.push(
                            json!({"path":parts,"value_type":self.describe_authored_type(typed)}),
                        );
                        nested.push((typed, env));
                    }
                }
            }
            let allocation = g
                .first(identity, "allocation_mode")
                .and_then(|mode| descendant_tokens(mode).next())
                .map(|token| token.text.clone());
            contract["resource_key"] = json!({"components":components,"allocation":allocation});
        } else if let Some(typed) = g.first(identity, "type_ref") {
            if let Some(typed) = self.resolve_type(typed, scope, env) {
                contract["resource_key"] = json!({"value_type":self.describe_authored_type(typed),"allocation":"external"});
                nested.push((typed, env));
            }
        } else {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_KEY",
                "resource identity needs concrete components",
            );
        }
    }
    pub(super) fn relation_data(
        &mut self,
        owner: SymbolId,
        owner_env: EnvironmentId,
        term: TermId,
        env: EnvironmentId,
        at: &'a Value,
        seen: &mut HashSet<TermId>,
    ) {
        let term = self.canonical_type(term);
        if self.session.store.contains_dependent(term) {
            self.relation_deferred.insert((owner, owner_env));
            self.defer_reference(owner, term, at, "<collection data>");
            return;
        }
        if !seen.insert(term) {
            return;
        }
        if self.stable_resource_key(term) {
            return;
        }
        if let Term::Application {
            family, arguments, ..
        } = *self.session.store.term(term)
        {
            let args = self.session.store.elements(arguments).collect::<Vec<_>>();
            if let Some((symbol, _)) = self.resource_family_context(family) {
                if self.session.core.symbol(symbol).kind() == Kind::BuiltinType
                    && matches!(
                        self.session.core.symbol(symbol).name.as_str(),
                        "list" | "set" | "optional"
                    )
                {
                    for arg in args {
                        self.relation_data(owner, owner_env, arg, env, at, seen);
                    }
                    return;
                }
            }
        }
        let Some((symbol, selected_env)) = self.context(term) else {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_DATA",
                "collection records require data-only fields",
            );
            return;
        };
        let view = self.session.core.symbol(symbol);
        let kind = view.kind();
        if matches!(
            kind,
            Kind::Type | Kind::Intent | Kind::Format | Kind::ValueType
        ) {
            let env = if selected_env == self.session.store.empty_environment() {
                env
            } else {
                selected_env
            };
            if let Some(fact) = self.type_facts.get(&(symbol, env)).cloned() {
                self.relation_data(owner, owner_env, fact.carrier, env, at, seen);
                return;
            }
        }
        if matches!(kind, Kind::Null | Kind::Enum) {
            return;
        }
        if kind == Kind::Primitive {
            self.resource_error(
                owner,
                at,
                "E_COLLECTION_CONTRACT",
                "primitive refinements are not lowered in portable row contracts",
            );
            return;
        }
        if kind == Kind::BuiltinType
            && matches!(
                view.name.as_str(),
                "Text" | "Integer" | "Boolean" | "Bytes" | "ExactNumber" | "Float64" | "Unit"
            )
        {
            return;
        }
        if matches!(kind, Kind::Record | Kind::Trait | Kind::ValueType) {
            let env = if selected_env == self.session.store.empty_environment() {
                env
            } else {
                selected_env
            };
            let scope = view.members();
            self.relation_record_contracts(owner, owner_env, symbol, env, at, seen);
            let fields = scope
                .map(|scope| {
                    self.session
                        .core
                        .names(scope)
                        .iter()
                        .map(|(_, s)| s)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            for field in fields {
                let view = self.session.core.symbol(field);
                if view.kind() != Kind::Field {
                    self.resource_error(
                        owner,
                        at,
                        "E_COLLECTION_CONTRACT",
                        "collection rows require stored fields",
                    );
                    continue;
                }
                let field_scope = view.scope;
                let typed = view.declaration().and_then(|d| d.declared_type);
                self.relation_field_contract(owner, field, at);
                if let Some(typed) = typed {
                    if let Some(term) = self.resolve_type(typed, field_scope, env) {
                        self.relation_data(owner, owner_env, term, env, at, seen);
                    }
                }
            }
            return;
        }
        self.resource_error(
            owner,
            at,
            "E_COLLECTION_DATA",
            "collection records require data-only fields, not host evidence",
        );
    }
}
