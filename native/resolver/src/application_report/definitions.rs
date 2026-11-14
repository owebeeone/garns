//! Definition bodies use the same native ownership and composition views as
//! selected components, without allocating hypothetical component instances.
use super::*;
use crate::cst::{nodes, position};
use crate::templates::Term;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_specialization_definitions(&mut self) {
        let sites = self.session.core.specialization_sources();
        let Some(&(at, scope, _)) = sites.first() else {
            return;
        };
        if let Err(diagnostic) = self.session.register_scheduled(at, scope) {
            self.diagnostics.record(diagnostic);
            return;
        }
        let Some(mut candidates) = self.session.registered_specializations().map(|candidates| {
            candidates
                .map(|(_, candidate)| candidate)
                .collect::<Vec<_>>()
        }) else {
            let mut diagnostic = error(
                "E_INTERNAL",
                "native specialization registration did not complete",
                self.session.core.scope_file(scope),
            );
            (diagnostic.line, diagnostic.column) = position(at);
            self.diagnostics.record(diagnostic);
            return;
        };
        candidates.sort();
        candidates.dedup();
        for candidate in candidates {
            let at = self
                .session
                .core
                .symbol(candidate)
                .origin
                .node()
                .expect("registered candidate has authored syntax");
            let scope = self.session.core.symbol(candidate).scope;
            let kind = self.session.core.symbol(candidate).kind();
            let Some(category) = crate::templates::declaration_category(kind) else {
                self.check(candidate, self.session.store.empty_environment());
                continue;
            };
            // This is the registered candidate's abstract declaration frame,
            // never a matching result or invented primary-pattern binding.
            let receiver = self.session.store.intern(Term::Bound {
                symbol: candidate,
                environment: self.session.store.empty_environment(),
                category,
            });
            match self.session.declaration_body_context(receiver, at, scope) {
                Ok(Some((symbol, environment))) => {
                    if matches!(
                        kind,
                        crate::declarations::kinds::Kind::Module
                            | crate::declarations::kinds::Kind::World
                            | crate::declarations::kinds::Kind::Deployment
                    ) {
                        self.check_definition_composition(symbol, environment, receiver);
                    }
                    self.check(symbol, environment);
                }
                Ok(None) => self.unsupported(
                    candidate,
                    "registered specialization has no native declaration body context",
                ),
                Err(diagnostic) => self.diagnostics.record(diagnostic),
            }
        }
    }

    pub(super) fn definition_view(
        &mut self,
        symbol: SymbolId,
        environment: EnvironmentId,
    ) -> Option<(TermId, EnvironmentId)> {
        let view = self.session.core.symbol(symbol);
        let at = view.origin.node()?;
        let scope = view.scope;
        let name = self.session.core.grammar().first(at, "name")?;
        // This is a body-context request, not an extra authored name reference.
        let term = match self.session.resolve_scheduled(name, scope, environment) {
            Ok(term) => term,
            Err(diagnostic) => {
                self.diagnostics.record(diagnostic);
                return None;
            }
        };
        match self.session.declaration_body_context(term, name, scope) {
            Ok(Some((selected, body))) if selected == symbol => Some((term, body)),
            Ok(_) => None,
            Err(diagnostic) => {
                self.diagnostics.record(diagnostic);
                None
            }
        }
    }

    pub(super) fn check_definition_composition(
        &mut self,
        owner: SymbolId,
        environment: EnvironmentId,
        receiver: TermId,
    ) {
        if !self.definition_checks.insert(receiver) {
            return;
        }
        self.definition_attempted.insert((owner, environment));
        let view = self.session.core.symbol(owner);
        let Some(at) = view.origin.node() else {
            return;
        };
        let scope = view.members().unwrap_or(view.scope);
        let grammar = self.session.core.grammar();
        let mut unknown = false;
        let mut invalid_kind = false;
        for base in grammar.named(at, "base_spec") {
            if let Some(typed) = grammar.first(base, "type_ref") {
                if let Some(term) = self.resolve_type(typed, scope, environment) {
                    let term = self.session.store.unalias(term);
                    if let Term::Variable { symbol, domain } = *self.session.store.term(term) {
                        if !domain.accepts(crate::templates::Category::Module) {
                            let note = self.session.core.note(owner);
                            let mut diagnostic =
                                error("E_PARENT_KIND", "inheritance requires a module", &note.file);
                            (diagnostic.line, diagnostic.column) = position(base);
                            diagnostic.related.push(self.session.core.note(symbol));
                            self.diagnostics.record(diagnostic);
                            invalid_kind = true;
                            continue;
                        }
                    }
                    let symbolic = match *self.session.store.term(term) {
                        Term::Variable { .. }
                        | Term::Member { .. }
                        | Term::PendingReference { .. } => true,
                        Term::PendingApplication { family, .. } => {
                            if matches!(
                                self.session.store.term(self.session.store.unalias(family)),
                                Term::FamilyVariable { .. } | Term::Variable { .. }
                            ) {
                                true
                            } else {
                                match self.session.declaration_body_context(term, typed, scope) {
                                    Ok(None) => true,
                                    Ok(Some(_)) => false,
                                    Err(diagnostic) => {
                                        self.diagnostics.record(diagnostic);
                                        invalid_kind = true;
                                        false
                                    }
                                }
                            }
                        }
                        _ => false,
                    };
                    if symbolic {
                        self.defer_operation(owner, term, base, "<base>");
                        unknown = true;
                    }
                }
            }
        }
        if let Some(body) = grammar.first(at, "module_body") {
            for shared in grammar.named(body, "shared_inherit") {
                if let Some(path) = grammar.first(shared, "path") {
                    if let Some(term) = self.resolve(path, scope, environment) {
                        if self.session.store.contains_dependent(term) {
                            self.defer_operation(owner, term, shared, "<shared instance>");
                            unknown = true;
                        }
                    }
                }
            }
        }
        if invalid_kind {
            return;
        }
        if unknown {
            self.composition_deferred.insert((owner, environment));
        }
        if let Err(diagnostic) =
            self.session
                .composition_scheduled(receiver, at, self.session.core.symbol(owner).scope)
        {
            self.diagnostics.record(diagnostic);
            return;
        }
        if self.defer_namespace(receiver) {
            self.composition_deferred.insert((owner, environment));
        } else {
            self.composition_validated.insert((owner, environment));
        }
        let targets = self
            .session
            .completed_composition_edges(receiver)
            .into_iter()
            .flatten()
            .map(|edge| edge.target)
            .collect::<Vec<_>>();
        for target in targets {
            if matches!(
                self.session.store.term(self.session.store.unalias(target)),
                Term::Component { .. }
            ) {
                self.check_selected_component(target);
                continue;
            }
            match self.session.declaration_body_context(target, at, scope) {
                Ok(Some((symbol, body))) => {
                    self.check_definition_composition(symbol, body, target);
                    self.check(symbol, body);
                }
                Ok(None) => {}
                Err(diagnostic) => self.diagnostics.record(diagnostic),
            }
        }
    }

    pub(super) fn check_module_requirement(
        &mut self,
        owner: SymbolId,
        environment: EnvironmentId,
        at: &'a Value,
    ) {
        let view = self.session.core.symbol(owner);
        let scope = view.members().unwrap_or(view.scope);
        let grammar = self.session.core.grammar();
        let paths = grammar.named(at, "path").collect::<Vec<_>>();
        if paths.len() != 2 {
            self.unsupported(owner, "module equality requires two authored paths");
            return;
        }
        let left = self.resolve(paths[0], scope, environment);
        let right = self.resolve(paths[1], scope, environment);
        if let (Some(left), Some(right)) = (left, right) {
            if self.session.store.contains_dependent(left)
                || self.session.store.contains_dependent(right)
            {
                self.defer_operation(
                    owner,
                    if self.session.store.contains_dependent(left) {
                        left
                    } else {
                        right
                    },
                    at,
                    "[module equality]",
                );
            } else if self.session.store.unalias(left) != self.session.store.unalias(right) {
                let note = self.session.core.note(owner);
                let mut diagnostic = error(
                    "E_INSTANCE_IDENTITY",
                    "require module equality is not satisfied",
                    &note.file,
                );
                (diagnostic.line, diagnostic.column) = position(at);
                for term in [left, right] {
                    if let Some((symbol, _)) = self.context(term) {
                        let note = self.session.core.note(symbol);
                        if !diagnostic.related.contains(&note) {
                            diagnostic.related.push(note);
                        }
                    }
                }
                self.diagnostics.record(diagnostic);
            }
        }
    }
}
