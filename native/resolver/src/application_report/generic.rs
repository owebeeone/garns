//! Abstract definition checking observes the scheduler's actual formal terms.
//! Default expressions are reviewed here; their admission remains binder work.
use super::*;
use crate::cst::{nodes, position};
use crate::declarations::kinds::{Kind, ParameterKind};
use crate::declarations::model::{Entity, FormalRole};
use crate::declarations::references::{Step, spine};
use crate::templates::Term;

#[derive(Clone)]
pub(crate) struct RequirementFact<'a> {
    pub owner: SymbolId,
    pub environment: EnvironmentId,
    pub family: bool,
    pub root: usize,
    pub syntax: &'a Value,
}

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_definition_requirements(
        &mut self,
        owner: SymbolId,
        environment: EnvironmentId,
    ) {
        if !self.requirements_observed.insert((owner, environment)) {
            return;
        }
        let mut ancestors = HashSet::new();
        let mut ancestor = Some(environment);
        while let Some(env) = ancestor {
            ancestors.insert(env);
            ancestor = self.session.store.parent_environment(env);
        }
        let selected = self
            .session
            .published_applications()
            .find(|(application, symbol, env)| {
                *symbol == owner
                    && ancestors.contains(env)
                    && self.session.application_requirements_complete(*application)
            })
            .map(|(application, _, env)| (application, env));
        let primary = selected.and_then(|(application, env)| {
            self.session
                .application_decisions()
                .find(|(term, _)| *term == application)
                .map(|(_, decision)| (decision.primary, env))
        });
        let mut requests = Vec::new();
        if let Some((primary, selected_env)) = primary.filter(|(primary, _)| *primary != owner) {
            requests.push((primary, selected_env, true));
        } else {
            requests.push((owner, environment, true));
        }
        requests.push((owner, environment, false));
        let mut facts = Vec::new();
        for (declaration, actual_environment, all) in requests {
            match self.session.check_requirement_condition_scheduled(
                declaration,
                actual_environment,
                all,
            ) {
                Ok(Some(check)) => {
                    let clause_kind = if all {
                        "template_requires_all_clause"
                    } else {
                        "template_requires_clause"
                    };
                    let syntax = self
                        .session
                        .core
                        .symbol(declaration)
                        .origin
                        .node()
                        .and_then(|at| self.session.core.grammar().first(at, clause_kind));
                    if let Some(root) = self.observe_condition_check(declaration, &check) {
                        if let Some(syntax) = syntax {
                            facts.push(RequirementFact {
                                owner: declaration,
                                environment: actual_environment,
                                family: all,
                                root,
                                syntax,
                            });
                        } else {
                            self.unsupported(
                                declaration,
                                "completed template requirement has no authored clause",
                            );
                        }
                    }
                    let view = self.session.core.symbol(declaration);
                    let standalone = view.formals.is_empty()
                        && view.origin.node().is_none_or(|at| {
                            self.session.core.grammar().rule(at) != "specialization_decl"
                        });
                    if standalone
                        && check.constant_value.is_some_and(|term| {
                            matches!(
                                self.session.constant_value(term),
                                Some(garns_values::Constant::Boolean(false))
                            )
                        })
                    {
                        let note = self.session.core.note(declaration);
                        let mut diagnostic = error(
                            "E_TEMPLATE_REQUIREMENT",
                            &format!(
                                "{} requirement is false for {}",
                                if all { "family" } else { "template" },
                                view.name
                            ),
                            &note.file,
                        );
                        if let Some(syntax) = syntax {
                            (diagnostic.line, diagnostic.column) = position(syntax);
                        }
                        diagnostic.related.push(note);
                        self.diagnostics.record(diagnostic);
                    }
                    if check.pending {
                        self.defer_epoch += 1;
                        let note = self.session.core.note(declaration);
                        let member = if all { "requires all" } else { "requires" };
                        let key = (
                            note.file.clone(),
                            note.line,
                            note.declaration.clone(),
                            member.to_owned(),
                        );
                        if self.obligation_keys.insert(key) {
                            let view = self.session.core.symbol(declaration);
                            let offset = match view.origin.node() {
                                Some(Value::Tree(node)) => {
                                    node.span.map_or(0, |span| span.start.offset)
                                }
                                Some(Value::Token(token)) => token.span.start.offset,
                                None => 0,
                            };
                            let uid = format!(
                                "{}:{offset}:{}:{}",
                                note.file,
                                view.kind().as_str(),
                                view.name
                            );
                            self.obligations.push(json!({"file":note.file,"line":note.line,"parameter":view.name,"member":member,"reason":"pending template requirement","declaration":uid,"family":all}));
                        }
                    }
                }
                Ok(None) => {}
                Err(diagnostic) => self.diagnostics.record(diagnostic),
            }
        }
        self.requirement_facts.insert((owner, environment), facts);
        self.requirements_validated.insert((owner, environment));
    }

    pub(super) fn check_generic_header(&mut self, owner: SymbolId, environment: EnvironmentId) {
        let view = self.session.core.symbol(owner);
        let Some(at) = view.origin.node() else {
            return;
        };
        let scope = view.scope;
        let formals = view.formals.clone();
        if self.session.core.symbol(owner).kind() != Kind::Concept
            && let Some(name) = self.session.core.grammar().first(at, "name")
        {
            // This forms the real retained signature, without applying a family
            // or replacing its abstract slots with arbitrary concrete types.
            self.resolve(name, scope, environment);
        }
        for formal in formals {
            let Entity::Formal(view) = &self.session.core.symbol(formal).entity else {
                continue;
            };
            let constraint = view.constraint;
            let default = view.default;
            let scope = view.constraint_scope;
            if let Some(constraint) = constraint {
                if let Some(term) = self.resolve_type(constraint, scope, environment) {
                    if self.session.store.contains_dependent(term)
                        && !self.abstract_schema_type(term)
                        && !self.atomic_formal(term)
                    {
                        self.defer_reference(owner, term, constraint, "<formal constraint>");
                    }
                }
            }
            if self.session.store.binding(environment, formal).is_none() {
                if let Some(default) = default {
                    if let Some(term) = self.resolve(default, scope, environment) {
                        if self.session.store.contains_dependent(term)
                            && !self.abstract_schema_type(term)
                            && !self.atomic_formal(term)
                        {
                            self.defer_reference(owner, term, default, "<formal default>");
                        }
                    }
                }
            }
        }
    }

    pub(super) fn atomic_formal(&self, term: TermId) -> bool {
        matches!(
            self.session.store.term(self.canonical_type(term)),
            Term::Variable { .. } | Term::FamilyVariable { .. } | Term::DependentPack(_)
        )
    }

    /// These are existing abstract schema categories, not synthesized types.
    pub(super) fn abstract_schema_type(&self, term: TermId) -> bool {
        let term = self.canonical_type(term);
        match *self.session.store.term(term) {
            Term::Variable { symbol, .. } => matches!(&self.session.core.symbol(symbol).entity,
                Entity::Formal(formal) if matches!(formal.role,FormalRole::Tagged(ParameterKind::Type|ParameterKind::Record|ParameterKind::Intent))),
            Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } => {
                let view = self.session.core.symbol(symbol);
                view.kind() == Kind::Record
                    || view.kind() == Kind::BuiltinType
                        && matches!(
                            view.name.as_str(),
                            "Text"
                                | "Integer"
                                | "Boolean"
                                | "Bytes"
                                | "Float64"
                                | "Unit"
                                | "ExactNumber"
                        )
            }
            Term::Application {
                family, arguments, ..
            } => self.abstract_schema_arguments(
                family,
                &self.session.store.elements(arguments).collect::<Vec<_>>(),
            ),
            Term::PendingApplication {
                family,
                ref segments,
            } => {
                let mut arguments = Vec::new();
                for segment in segments {
                    match segment {
                        crate::templates::Segment::Known(pack) => {
                            arguments.extend(self.session.store.elements(*pack))
                        }
                        crate::templates::Segment::Pending(_) => return false,
                    }
                }
                self.abstract_schema_arguments(family, &arguments)
            }
            _ => false,
        }
    }

    fn abstract_schema_arguments(&self, family: TermId, args: &[TermId]) -> bool {
        let family = self.session.store.unalias(family);
        let symbol = match *self.session.store.term(family) {
            Term::Nominal { symbol, .. }
            | Term::Bound { symbol, .. }
            | Term::Family { symbol, .. } => symbol,
            _ => return false,
        };
        let view = self.session.core.symbol(symbol);
        if view.kind() != Kind::BuiltinType {
            return false;
        }
        match view.name.as_str() {
            "list" | "set" | "optional" => args.len() == 1 && self.abstract_schema_type(args[0]),
            "identity" => {
                args.len() == 1
                    && match *self.session.store.term(self.canonical_type(args[0])) {
                        Term::Variable { symbol, .. } => {
                            matches!(&self.session.core.symbol(symbol).entity,Entity::Formal(formal) if formal.role==FormalRole::Tagged(ParameterKind::Target))
                        }
                        Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } => {
                            self.session.core.symbol(symbol).kind() == Kind::Target
                        }
                        _ => false,
                    }
            }
            _ => false,
        }
    }

    // A native PendingApplication can return before candidate selection runs.
    // For example, C[N-1].T in an abstract specialization has a pending value
    // and member, but no observed selection decision. Keep the actual pending
    // dependency here; do not reproduce the older evaluator's synthetic
    // "<selected specialization>" phase obligations or selection events.
    fn dependent_parameter(&self, term: TermId) -> Option<String> {
        let mut pending = vec![term];
        let mut seen = HashSet::new();
        let mut parameter = None;
        while let Some(term) = pending.pop() {
            let term = self.session.store.unalias(term);
            if !seen.insert(term) {
                continue;
            }
            match self.session.store.term(term) {
                Term::Variable { symbol, .. }
                | Term::FamilyVariable { symbol, .. }
                | Term::DependentPack(symbol) => {
                    parameter = Some(self.session.core.symbol(*symbol).name.clone());
                    break;
                }
                Term::Declared { target, .. } => pending.push(*target),
                Term::Member { receiver, .. } | Term::Surface(receiver) => pending.push(*receiver),
                Term::PendingReference { template, .. }
                | Term::FamilyView {
                    family: template, ..
                } => pending.push(*template),
                Term::PendingApplication { family, segments } => {
                    for segment in segments {
                        match segment {
                            crate::templates::Segment::Known(pack) => {
                                pending.extend(self.session.store.elements(*pack))
                            }
                            crate::templates::Segment::Pending(term) => pending.push(*term),
                        }
                    }
                    pending.push(*family);
                }
                Term::Application {
                    family, arguments, ..
                } => {
                    pending.extend(self.session.store.elements(*arguments));
                    pending.push(*family);
                }
                _ => {}
            }
        }
        parameter
    }

    /// Retain only dependencies actually reported by the composition producer.
    pub(super) fn defer_namespace(&mut self, receiver: TermId) -> bool {
        let dependencies = match self.session.namespace_status(receiver) {
            Some(crate::templates::NamespaceStatus::Pending(dependencies)) => dependencies
                .iter()
                .map(|dependency| (dependency.target, dependency.site, dependency.kind))
                .collect::<Vec<_>>(),
            _ => return false,
        };
        for (target, site, kind) in dependencies {
            let Some((syntax, scope)) = self.session.report_source_site(site) else {
                continue;
            };
            let file = self.session.core.scope_file(scope).to_owned();
            let line = position(syntax).0;
            let parameter = self
                .dependent_parameter(target)
                .unwrap_or_else(|| "<dependent expression>".into());
            let operation = match kind {
                crate::templates::NamespaceDependencyKind::SharedTarget => "<shared instance>",
                crate::templates::NamespaceDependencyKind::InheritedTarget => "<base>",
                crate::templates::NamespaceDependencyKind::ReceiverShape => "<namespace>",
            }
            .to_owned();
            self.defer_epoch += 1;
            if self.obligation_keys.insert((
                file.clone(),
                line,
                parameter.clone(),
                operation.clone(),
            )) {
                self.obligations.push(json!({"file":file,"line":line,"parameter":parameter,"member":operation,"reason":"dependent namespace must be checked with actual template bindings"}));
            }
        }
        true
    }

    pub(super) fn defer_operation(
        &mut self,
        owner: SymbolId,
        term: TermId,
        at: &Value,
        operation: &str,
    ) {
        self.defer_epoch += 1;
        let note = self.session.core.note(owner);
        let key = (
            note.file,
            position(at).0,
            self.dependent_parameter(term)
                .unwrap_or_else(|| "<dependent expression>".into()),
            operation.to_owned(),
        );
        if self.obligation_keys.insert(key.clone()) {
            self.obligations.push(json!({"file":key.0,"line":key.1,"parameter":key.2,"member":key.3,"reason":"dependent member must be checked with actual template bindings"}));
        }
    }

    pub(super) fn defer_reference(
        &mut self,
        owner: SymbolId,
        term: TermId,
        at: &Value,
        fallback: &str,
    ) {
        self.defer_epoch += 1;
        let parameter = self.dependent_parameter(term);
        let grammar = self.session.core.grammar();
        let mut sources = vec![at];
        let mut member = None;
        while let Some(source) = sources.pop() {
            if let Ok(Some(reference)) = spine(grammar, source) {
                member = reference.steps.iter().find_map(|step| match step {
                    Step::Member { name, .. } => Some((*name).to_owned()),
                    _ => None,
                });
                if member.is_some() {
                    break;
                }
            }
            sources.extend(nodes(source));
        }
        let note = self.session.core.note(owner);
        let key = (
            note.file,
            position(at).0,
            parameter.unwrap_or_else(|| "<dependent expression>".into()),
            member.unwrap_or_else(|| fallback.into()),
        );
        if self.obligation_keys.insert(key.clone()) {
            self.obligations.push(json!({"file":key.0,"line":key.1,"parameter":key.2,"member":key.3,"reason":"dependent member must be checked with actual template bindings"}));
        }
    }
}
