use super::*;
impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_catalogue(&mut self, owner: SymbolId, env: EnvironmentId) {
        let view = self.session.core.symbol(owner);
        let Some(at) = view.origin.node() else {
            return;
        };
        let scope = view.members().unwrap_or(view.scope);
        let g = self.session.core.grammar();
        for backend in nodes(at).filter(|node| g.rule(node) == "backend_decl") {
            let Some(path) = g.first(backend, "path") else {
                continue;
            };
            let backend_name = tokens(path);
            for mapping in nodes(backend).filter(|node| g.rule(node) == "representation_default") {
                let Some(typed) = g.first(mapping, "type_ref") else {
                    continue;
                };
                let result = self.session.resolve_type_scheduled(typed, scope, env);
                let result = result.map_err(|mut diagnostic| {
                    if diagnostic.code == "E_ALIAS_CYCLE" {
                        diagnostic.code = "E_REPRESENTATION_DOMAIN";
                        diagnostic.message = "cyclic or unproved numeric domain".into();
                        (diagnostic.line, diagnostic.column) = position(mapping);
                    }
                    diagnostic
                });
                let Some(logical) = self.observe_resolution(typed, scope, result) else {
                    continue;
                };
                if let Some(call) = g.first(mapping, "expr_call") {
                    let mut checker =
                        super::super::expressions::RuntimeChecker::new(self, owner, scope, env);
                    checker.expression(call);
                    continue;
                }
                if let Some(path) = g.first(mapping, "path") {
                    if let Some(implementation) = self.resolve(path, scope, env) {
                        self.check_numeric_mapping(
                            owner,
                            logical,
                            implementation,
                            &backend_name,
                            scope,
                            env,
                            mapping,
                        );
                    }
                }
            }
        }
    }
    pub(super) fn representation_member(
        &mut self,
        receiver: TermId,
        name: &str,
        at: &'a Value,
        scope: ScopeId,
        env: EnvironmentId,
    ) -> Option<TermId> {
        let result = self
            .session
            .resolve_member_scheduled(receiver, name, at, scope, env);
        self.observe_resolution(at, scope, result)
    }
    fn representation_carrier(&mut self, term: TermId, inherited: EnvironmentId) -> Option<TermId> {
        let (symbol, mut env) = self.context(term)?;
        if env == self.session.store.empty_environment() {
            env = self.session.declaration_environment(symbol, inherited);
        }
        self.check(symbol, env);
        if let Some(fact) = self.type_facts.get(&(symbol, env)) {
            return Some(fact.carrier);
        }
        let view = self.session.core.symbol(symbol);
        let scope = view.scope;
        let typed = view.declaration()?.declared_type?;
        self.resolve_type(typed, scope, env)
    }
    pub(super) fn check_numeric_mapping(
        &mut self,
        owner: SymbolId,
        logical: TermId,
        implementation: TermId,
        backend: &str,
        scope: ScopeId,
        env: EnvironmentId,
        at: &'a Value,
    ) {
        if self.session.store.contains_dependent(logical)
            || self.session.store.contains_dependent(implementation)
        {
            let term = if self.session.store.contains_dependent(logical) {
                logical
            } else {
                implementation
            };
            self.defer_reference(owner, term, at, "<representation domain>");
            return;
        }
        let Some((logical_symbol, _)) = self.context(logical) else {
            return;
        };
        let Some((implementation_symbol, _)) = self.context(implementation) else {
            return;
        };
        let mut carrier = implementation;
        if self.session.core.symbol(implementation_symbol).kind() == Kind::Module {
            let Some(declared) =
                self.representation_member(implementation, "Logical", at, scope, env)
            else {
                return;
            };
            let Some(promised) = self.representation_carrier(declared, env) else {
                return;
            };
            if let Err(mut diagnostic) = self
                .session
                .admit_compatible_scheduled(logical, promised, at, scope, env)
            {
                if diagnostic.code == "E_CONSTRAINT" {
                    diagnostic.code = "E_REPRESENTATION_TYPE";
                    diagnostic.message = "support logical type does not cover selected type".into();
                }
                self.diagnostics.record(diagnostic);
                return;
            }
            let Some(declared) =
                self.representation_member(implementation, "Carrier", at, scope, env)
            else {
                return;
            };
            let Some(selected) = self.representation_carrier(declared, env) else {
                return;
            };
            carrier = selected;
            let Some(declared) =
                self.representation_member(implementation, "Backend", at, scope, env)
            else {
                return;
            };
            let Some(tag) = self.representation_carrier(declared, env) else {
                return;
            };
            let Some(tag_field) = self.representation_member(tag, "backend_name", at, scope, env)
            else {
                return;
            };
            let tag_name = self
                .context(tag_field)
                .and_then(|(symbol, _)| self.session.core.symbol(symbol).origin.node())
                .and_then(|node| {
                    nodes(node).find(|modifier| {
                        self.session.core.grammar().rule(modifier) == "field_modifier"
                            && first_text(modifier) == Some("default")
                    })
                })
                .and_then(|modifier| {
                    let texts = descendant_tokens(modifier)
                        .skip(1)
                        .map(|token| token.text.as_str())
                        .collect::<Vec<_>>();
                    if texts.len() == 1 {
                        serde_json::from_str::<String>(texts[0]).ok()
                    } else {
                        None
                    }
                });
            let Some(tag_name) = tag_name else {
                self.representation_error(
                    owner,
                    at,
                    DomainError::new(
                        "E_REPRESENTATION_BACKEND",
                        "backend tag needs a declared literal backend_name",
                    ),
                    &[implementation_symbol],
                );
                return;
            };
            if tag_name != backend {
                self.representation_error(
                    owner,
                    at,
                    DomainError::new(
                        "E_REPRESENTATION_BACKEND",
                        format!("support backend {tag_name} does not match placement {backend}"),
                    ),
                    &[implementation_symbol],
                );
                return;
            }
        }
        let Some(wanted) = self.numeric_domain(owner, logical, env, at) else {
            return;
        };
        let Some(offered) = self.numeric_domain(owner, carrier, env, at) else {
            return;
        };
        let failure = if wanted.epoch != offered.epoch {
            Some((
                "E_REPRESENTATION_EPOCH",
                "different epochs require an explicit codec proof",
            ))
        } else if wanted.minimum < offered.minimum || wanted.maximum > offered.maximum {
            Some((
                "E_REPRESENTATION_RANGE",
                "carrier does not cover the logical range",
            ))
        } else if !wanted.minimum.integral_multiple_of(&offered.quantum)
            || (!wanted.quantum.integral_multiple_of(&offered.quantum)
                && wanted.minimum != wanted.maximum)
        {
            Some((
                "E_REPRESENTATION_PRECISION",
                "carrier quantum loses logical values",
            ))
        } else {
            None
        };
        let carrier_symbol = self
            .context(carrier)
            .map(|(symbol, _)| symbol)
            .unwrap_or(implementation_symbol);
        if let Some((code, message)) = failure {
            self.representation_error(
                owner,
                at,
                DomainError::new(code, message),
                &[logical_symbol, carrier_symbol],
            );
            return;
        }
        let (line, _) = position(at);
        let check = json!({"file":self.session.core.scope_file(scope),"line":line,"logical":uid(self.session,logical_symbol),"implementation":uid(self.session,implementation_symbol),"carrier":uid(self.session,carrier_symbol),"backend":backend,"logical_range":[wanted.minimum.to_string(),wanted.maximum.to_string()],"carrier_range":[offered.minimum.to_string(),offered.maximum.to_string()],"logical_quantum":wanted.quantum.to_string(),"carrier_quantum":offered.quantum.to_string(),"admitted_numeric_domain":true,"codec_laws_proved":false});
        if !self.representation_checks.contains(&check) {
            self.representation_checks.push(check);
        }
    }
}
