use super::*;
use crate::cst::{descendant_tokens, nodes, position};
use crate::declarations::kinds::Kind;
use crate::templates::Term;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn unsupported(&mut self, symbol: SymbolId, message: &str) {
        let note = self.session.core.note(symbol);
        let mut diagnostic = error("E_NATIVE_REPORT_UNSUPPORTED", message, &note.file);
        diagnostic.line = note.line;
        diagnostic.column = note.column;
        self.diagnostics.record(diagnostic);
    }

    pub(super) fn check(&mut self, symbol: SymbolId, mut environment: EnvironmentId) {
        self.retain_target_scopes_for_environment(environment);
        let error_before = self.diagnostics.attempted_epoch();
        let recorded_before = self.diagnostics.recorded_checkpoint();
        let deferred_before = self.defer_epoch;
        let kind = self.session.core.symbol(symbol).kind();
        let original = (symbol, environment);
        let definition = if matches!(kind, Kind::Module | Kind::World)
            && self
                .session
                .store
                .environment_instance(environment)
                .is_none()
            && self.session.store.environment_owner(environment) != Some(symbol)
        {
            if let Some(cached) = self.definition_views.get(&original) {
                *cached
            } else {
                let context = self.definition_view(symbol, environment);
                self.definition_views.insert(original, context);
                context
            }
        } else {
            None
        };
        if let Some((_, body)) = definition {
            environment = body;
        }
        let key = (symbol, environment);
        if self.check_failures.contains(&key) {
            self.replay_check_failure(key);
            return;
        }
        if self.check_deferred.contains(&key) {
            self.defer_epoch += 1;
            return;
        }
        if !self.checked.insert(key) {
            return;
        }
        self.check_inner(
            symbol,
            environment,
            definition.map(|(receiver, _)| receiver),
        );
        if self.diagnostics.attempted_epoch() != error_before {
            self.check_failures.insert(key);
            self.check_failure_diagnostics
                .insert(key, self.diagnostics.recorded_since(recorded_before));
        }
        if self.defer_epoch != deferred_before {
            self.check_deferred.insert(key);
        }
    }

    pub(super) fn replay_check_failure(&mut self, key: (SymbolId, EnvironmentId)) {
        if let Some(recorded) = self.check_failure_diagnostics.get(&key) {
            self.diagnostics.replay_failures(recorded);
        } else {
            self.diagnostics.note_cached_failure();
        }
    }

    fn check_inner(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
        definition: Option<TermId>,
    ) {
        let view = self.session.core.symbol(symbol);
        let Some(at) = view.origin.node() else {
            return;
        };
        let abstract_definition = view
            .formals
            .iter()
            .any(|formal| self.session.store.binding(environment, *formal).is_none());
        let kind = view.kind();
        let members = view.members();
        let scope = view.scope;
        let declaration_only = view
            .declaration()
            .is_some_and(|declaration| declaration.declaration_only);
        let external_contract = matches!(kind, Kind::Signature | Kind::Context)
            && view.declaration().is_some_and(|declaration| {
                declaration
                    .modifiers
                    .contains(crate::declarations::kinds::Modifier::Extern)
            });
        let grammar = self.session.core.grammar();
        if grammar.rule(at) == "host_requirement" || external_contract {
            let note = self.session.core.note(symbol);
            let binding = json!({"kind":"typed host requirement","name":note.declaration,"contract_kind":kind.as_str(),"file":note.file,"line":note.line});
            if !self.external_bindings.contains(&binding) {
                self.external_bindings.push(binding);
            }
        }
        if abstract_definition {
            self.check_generic_header(symbol, environment);
        }
        if let Some(receiver) = definition {
            self.check_definition_composition(symbol, environment, receiver);
        }
        self.check_definition_requirements(symbol, environment);
        if nodes(at).any(|node| {
            matches!(
                grammar.rule(node),
                "template_requires_clause" | "template_requires_all_clause"
            ) && !self.requirements_validated.contains(&(symbol, environment))
                || grammar.rule(node) == "base_spec"
                    && !self.composition_validated.contains(&(symbol, environment))
                    && !self.definition_attempted.contains(&(symbol, environment))
        }) {
            self.unsupported(symbol, "unselected inheritance and template body requirement checking are not yet supported by native reports");
        }
        if self.analysis_mode {
            self.check_component_inputs(symbol, environment);
        }
        if self.check_naming_declaration(symbol, environment) {
            return;
        }
        if self.check_representation(symbol, environment) {
            return;
        }
        if self.check_resource(symbol, environment) {
            return;
        }
        match kind {
            Kind::Predicate
            | Kind::Policy
            | Kind::Derived
            | Kind::Function
            | Kind::Method
            | Kind::Host
            | Kind::Operation
            | Kind::Query
            | Kind::Question => self.check_callable(symbol, environment),
            Kind::Module | Kind::World => {
                if declaration_only
                    && self
                        .session
                        .store
                        .environment_instance(environment)
                        .is_some()
                {
                    self.unsupported(
                        symbol,
                        "declaration-only component contracts are not checked natively",
                    );
                }
                if let Some(body) = grammar.first(at, "module_body") {
                    let collected = self.member_nodes(members);
                    for clause in nodes(body) {
                        if grammar.rule(clause) == "module_requirement" {
                            self.check_module_requirement(symbol, environment, clause);
                            continue;
                        }
                        // A declaration's semantic checker owns its contracts.
                        // Clauses without collected owners require their own check.
                        if !matches!(grammar.rule(clause), "declaration" | "world_property")
                            && !(grammar.rule(clause) == "shared_inherit"
                                && (self.composition_validated.contains(&(symbol, environment))
                                    || self.composition_deferred.contains(&(symbol, environment))))
                            && grammar.rule(clause) != "specialization_decl"
                            && !collected.contains(&(clause as *const Value as usize))
                        {
                            self.unsupported(
                                symbol,
                                &format!(
                                    "native report does not check module clause {}",
                                    grammar.rule(clause)
                                ),
                            );
                        }
                    }
                }
                self.check_members(members, environment);
            }
            Kind::Build | Kind::Deployment => {
                if abstract_definition {
                    self.check_consumer_body(symbol, environment);
                } else {
                    match crate::application::target_for_check_in(
                        self.session,
                        symbol,
                        kind,
                        environment,
                    ) {
                        Ok(selection) => self.check_library_selection(&selection),
                        Err(diagnostic) => self.diagnostics.record(diagnostic),
                    }
                }
            }
            Kind::Package => {}
            Kind::Signature => {
                let collected = self.member_nodes(members);
                for clause in nodes(at) {
                    if grammar.rule(clause) == "name" {
                        continue;
                    }
                    let field = grammar.first(clause, "field_decl");
                    if !collected.contains(&(clause as *const Value as usize))
                        && !field.is_some_and(|field| {
                            collected.contains(&(field as *const Value as usize))
                        })
                    {
                        self.unsupported(
                            symbol,
                            "native signature declaration has an unsupported member contract",
                        );
                    }
                }
                self.check_members(members, environment);
            }
            Kind::Record => self.check_record(symbol, environment),
            Kind::Field => self.check_field(symbol, environment),
            Kind::Value => self.check_required_value(symbol, environment),
            Kind::Concept => self.check_concept(symbol, environment),
            Kind::ContextAlias => {
                if let Some(name) = grammar.first(at, "name") {
                    if let Some(target) = self.resolve(name, scope, environment) {
                        if self.session.store.contains_dependent(target)
                            && !self.atomic_formal(target)
                        {
                            self.defer_reference(symbol, target, at, "<context alias>");
                        }
                        self.retain_target_scopes_for_term(target);
                        self.context_aliases.insert((symbol, environment), target);
                    }
                } else {
                    self.unsupported(symbol, "context alias has no authored name");
                }
            }
            Kind::Type | Kind::NameAlias | Kind::Instance => {
                if kind == Kind::Type && grammar.rule(at) != "alias_decl" {
                    self.unsupported(
                        symbol,
                        "native report does not yet check this type declaration contract",
                    );
                    return;
                }
                let Some(name) = grammar.first(at, "name") else {
                    self.unsupported(
                        symbol,
                        "native report requires an authored declaration name",
                    );
                    return;
                };
                if let Some(term) = self.resolve(name, scope, environment) {
                    self.retain_target_scopes_for_term(term);
                    if kind == Kind::Type {
                        self.usage_type(symbol, environment, term);
                    }
                    if kind == Kind::Type
                        && !self.session.store.contains_dependent(term)
                        && !self.supported_resource_type_in(term, environment)
                    {
                        self.unsupported(
                            symbol,
                            "native report does not yet check this alias type contract",
                        );
                    }
                    if self.session.store.contains_dependent(term) {
                        self.defer_reference(symbol, term, at, "<resolved declaration>");
                    } else if matches!(
                        self.session.store.term(self.session.store.unalias(term)),
                        Term::Component { .. }
                    ) {
                        if self.context(term).is_some_and(|(selected, _)| {
                            matches!(
                                self.session.core.symbol(selected).kind(),
                                Kind::Build | Kind::Deployment
                            )
                        }) {
                            match crate::application::selection_for_check(
                                self.session,
                                term,
                                symbol,
                            ) {
                                Ok(selection) => self.check_library_selection(&selection),
                                Err(diagnostic) => self.diagnostics.record(diagnostic),
                            }
                        } else {
                            self.check_selected_component(term);
                        }
                    } else if let Some((selected, selected_environment)) = self.context(term) {
                        if selected != symbol {
                            self.check(selected, selected_environment);
                        }
                    }
                }
                if kind == Kind::Type && descendant_tokens(at).any(|token| token.text == "requires")
                {
                    self.unsupported(
                        symbol,
                        "native report does not check alias requirement contracts",
                    );
                }
            }
            _ => self.unsupported(
                symbol,
                &format!(
                    "native report does not yet check {} declaration contracts",
                    kind.as_str()
                ),
            ),
        }
    }

    pub(super) fn member_nodes(
        &self,
        scope: Option<crate::declarations::model::ScopeId>,
    ) -> HashSet<usize> {
        scope
            .into_iter()
            .flat_map(|scope| self.session.core.names(scope).iter())
            .filter_map(|(_, symbol)| self.session.core.symbol(symbol).origin.node())
            .map(|node| node as *const Value as usize)
            .collect()
    }

    pub(super) fn check_members(
        &mut self,
        scope: Option<crate::declarations::model::ScopeId>,
        environment: EnvironmentId,
    ) {
        if let Some(scope) = scope {
            let children: Vec<_> = self
                .session
                .core
                .names(scope)
                .iter()
                .map(|(_, symbol)| symbol)
                .collect();
            for child in children {
                let kind = self.session.core.symbol(child).kind();
                if kind == Kind::Shared
                    && matches!(self.session.core.scope(scope).role, crate::declarations::model::ScopeRole::Owned(owner) if self.composition_validated.contains(&(owner,environment)) || self.composition_deferred.contains(&(owner,environment)))
                {
                    continue;
                }
                if self.analysis_mode && kind == Kind::Module {
                    continue;
                }
                if !matches!(kind, Kind::Parameter | Kind::Package) {
                    self.check(child, environment);
                }
            }
        }
    }

    pub(super) fn canonical_type(&self, mut term: TermId) -> TermId {
        loop {
            term = self.session.store.unalias(term);
            match *self.session.store.term(term) {
                Term::Declared {
                    target,
                    transparent: true,
                    ..
                } => term = target,
                _ => return term,
            }
        }
    }

    pub(super) fn supported_type(&self, term: TermId) -> bool {
        let term = self.canonical_type(term);
        matches!(self.session.store.term(term), Term::Nominal{symbol,..}
            if self.session.core.symbol(*symbol).kind() == Kind::BuiltinType
                && matches!(self.session.core.symbol(*symbol).name.as_str(),"Text"|"Integer"|"Boolean"|"Bytes"|"ExactNumber"))
    }

    pub(super) fn resolve(
        &mut self,
        at: &'a Value,
        scope: crate::declarations::model::ScopeId,
        environment: EnvironmentId,
    ) -> Option<TermId> {
        let result = self.session.resolve_scheduled(at, scope, environment);
        self.observe_resolution(at, scope, result)
    }

    pub(super) fn resolve_type(
        &mut self,
        at: &'a Value,
        scope: crate::declarations::model::ScopeId,
        environment: EnvironmentId,
    ) -> Option<TermId> {
        let result = self.session.resolve_type_scheduled(at, scope, environment);
        self.observe_resolution(at, scope, result)
    }

    pub(super) fn observe_resolution(
        &mut self,
        at: &Value,
        scope: crate::declarations::model::ScopeId,
        result: Result<TermId, Diagnostic>,
    ) -> Option<TermId> {
        match result {
            Ok(term) => {
                self.resolved.insert(term);
                let selection = self.describe(term);
                let (line, column) = position(at);
                self.observations.push(json!({"file":self.session.core.scope_file(scope),"line":line,"column":column,"selection":selection}));
                Some(term)
            }
            Err(diagnostic) => {
                self.diagnostics.record(diagnostic);
                None
            }
        }
    }
}
