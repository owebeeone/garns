//! Checking selected consumer bodies and their actual component closure.
use super::*;
use crate::cst::{descendant_tokens, nodes};
use crate::templates::Term;

impl<'s, 'a> State<'s, 'a> {
    /// Conventional selection validates world roots separately. This pass owns
    /// every selected consumer body contract, including non-world members.
    pub(super) fn check_selected_consumer(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        let checkpoint = self.diagnostics.related_context_checkpoint();
        if let Some(instance) = self.session.store.environment_instance(environment) {
            let creation = self.session.store.instance_key(instance).creation;
            let notes = self
                .session
                .store
                .creation_sites(creation)
                .map(|site| self.session.core.note(site))
                .collect::<Vec<_>>();
            for note in notes.into_iter().rev() {
                self.diagnostics.push_related_context(note);
            }
        }
        self.checked.insert((symbol, environment));
        self.check_consumer_body(symbol, environment);
        self.diagnostics.truncate_related_context(checkpoint);
    }

    pub(super) fn check_consumer_body(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        if !self.consumer_bodies.insert((symbol, environment)) {
            if self.check_failures.contains(&(symbol, environment)) {
                self.replay_check_failure((symbol, environment));
            }
            if self.check_deferred.contains(&(symbol, environment)) {
                self.defer_epoch += 1;
            }
            return;
        }
        let error_before = self.diagnostics.attempted_epoch();
        let recorded_before = self.diagnostics.recorded_checkpoint();
        let defer_before = self.defer_epoch;
        let view = self.session.core.symbol(symbol);
        let Some(at) = view.origin.node() else {
            return;
        };
        let kind = view.kind();
        let scope = view.members().unwrap_or(view.scope);
        let members = view.members();
        let grammar = self.session.core.grammar();
        let body = grammar.first(at, "module_body").unwrap_or(at);
        let collected = self.member_nodes(members);
        self.check_component_inputs(symbol, environment);
        for clause in nodes(body) {
            let rule = grammar.rule(clause);
            if matches!(
                rule,
                "name"
                    | "template_parameters"
                    | "declaration"
                    | "import_decl"
                    | "specialization_decl"
            ) || collected.contains(&(clause as *const Value as usize))
            {
                continue;
            }
            if matches!(
                rule,
                "template_requires_clause" | "template_requires_all_clause"
            ) && self.requirements_validated.contains(&(symbol, environment))
            {
                continue;
            }
            if rule == "path"
                && kind == crate::declarations::kinds::Kind::Deployment
                && self.composition_validated.contains(&(symbol, environment))
            {
                continue;
            }
            let first = descendant_tokens(clause)
                .next()
                .map(|token| token.text.as_str());
            if matches!(rule, "build_property" | "deployment_property") && first == Some("world") {
                continue;
            }
            if rule == "build_property" && matches!(first, Some("language" | "api" | "contract")) {
                continue;
            }
            if self.check_representation_configuration(symbol, environment, clause) {
                continue;
            }
            self.unsupported(
                symbol,
                &format!("native selected consumer does not yet check {rule} configuration"),
            );
            for path in
                nodes(clause).filter(|part| matches!(grammar.rule(part), "path" | "type_ref"))
            {
                self.resolve(path, scope, environment);
            }
        }
        self.check_members(members, environment);
        if self.diagnostics.attempted_epoch() != error_before {
            self.check_failures.insert((symbol, environment));
            self.check_failure_diagnostics.insert(
                (symbol, environment),
                self.diagnostics.recorded_since(recorded_before),
            );
        }
        if self.defer_epoch != defer_before {
            self.check_deferred.insert((symbol, environment));
        }
    }

    pub(super) fn check_library_selection(&mut self, selection: &crate::application::Selection) {
        for &(term, consumer, environment) in &selection.consumers {
            if self.session.application_requirements_complete(term)
                || self.session.component_requirements_complete(term)
            {
                self.requirements_validated.insert((consumer, environment));
            }
            self.composition_validated.insert((consumer, environment));
            self.check_selected_consumer(consumer, environment);
        }
        for &world in &selection.worlds {
            self.check_selected_component(world);
        }
        let name = self.session.core.symbol(selection.symbol).name.clone();
        self.naming_selection(&name, selection);
    }

    pub(super) fn check_selected_component(&mut self, root: TermId) {
        let mut pending = vec![root];
        while let Some(term) = pending.pop() {
            let term = self.session.store.unalias(term);
            self.retain_target_scopes_for_term(term);
            let checkpoint = self.diagnostics.related_context_checkpoint();
            if let Some((_, _, instance)) = self.session.component_view_context(term) {
                let creation = self.session.store.instance_key(instance).creation;
                let notes = self
                    .session
                    .store
                    .creation_sites(creation)
                    .map(|site| self.session.core.note(site))
                    .collect::<Vec<_>>();
                for note in notes.into_iter().rev() {
                    self.diagnostics.push_related_context(note);
                }
            }
            if !self.component_checks.insert(term) {
                if let Some((symbol, environment)) = self.context(term) {
                    if self.check_failures.contains(&(symbol, environment)) {
                        self.replay_check_failure((symbol, environment));
                    }
                    if self.check_deferred.contains(&(symbol, environment)) {
                        self.defer_epoch += 1;
                    }
                }
                self.diagnostics.truncate_related_context(checkpoint);
                continue;
            }
            let Some((symbol, environment)) = self.context(term) else {
                self.diagnostics.truncate_related_context(checkpoint);
                continue;
            };
            let view = self.session.core.symbol(symbol);
            let Some(at) = view.origin.node() else {
                self.diagnostics.truncate_related_context(checkpoint);
                continue;
            };
            let scope = view.scope;
            let error_before = self.diagnostics.attempted_epoch();
            let recorded_before = self.diagnostics.recorded_checkpoint();
            let composed = match self.session.composition_scheduled(term, at, scope) {
                Ok(()) => {
                    if self.defer_namespace(term) {
                        self.composition_deferred.insert((symbol, environment));
                        self.unsupported(
                            symbol,
                            "selected component has an unresolved native namespace",
                        );
                        false
                    } else {
                        self.composition_validated.insert((symbol, environment));
                        if self.session.component_requirements_complete(term) {
                            self.requirements_validated.insert((symbol, environment));
                        }
                        true
                    }
                }
                Err(diagnostic) => {
                    self.diagnostics.record(diagnostic);
                    false
                }
            };
            self.check(symbol, environment);
            if self.diagnostics.attempted_epoch() != error_before {
                self.check_failures.insert((symbol, environment));
                self.check_failure_diagnostics.insert(
                    (symbol, environment),
                    self.diagnostics.recorded_since(recorded_before),
                );
            }
            if composed {
                if let Some(edges) = self.session.completed_composition_edges(term) {
                    pending.extend(edges.iter().map(|edge| edge.target));
                }
            }
            self.diagnostics.truncate_related_context(checkpoint);
        }
    }

    pub(super) fn check_component_inputs(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        use crate::declarations::kinds::ParameterKind;
        use crate::declarations::model::{Entity, FormalRole};
        let inputs = self
            .session
            .core
            .symbol(symbol)
            .formals
            .iter()
            .filter(|formal| {
                matches!(
                    self.session.core.symbol(**formal).entity,
                    Entity::Formal(crate::declarations::model::Formal {
                        role: FormalRole::Tagged(ParameterKind::Component),
                        ..
                    })
                )
            })
            .filter_map(|formal| {
                self.session
                    .store
                    .binding(environment, *formal)
                    .map(|input| (*formal, input))
            })
            .collect::<Vec<_>>();
        for (formal, input) in inputs {
            if self.session.store.contains_dependent(input) {
                if let Some(at) = self.session.core.symbol(formal).origin.node() {
                    self.defer_reference(symbol, input, at, "<supplied component>");
                }
            } else if matches!(
                self.session.store.term(self.session.store.unalias(input)),
                Term::Component { .. }
            ) {
                self.check_selected_component(input);
            } else if let Some((selected, selected_environment)) = self.context(input) {
                self.check(selected, selected_environment);
            } else {
                self.unsupported(
                    symbol,
                    "native checking requires a concrete supplied component",
                );
            }
        }
    }
}
