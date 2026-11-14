use super::*;
use crate::templates::Term;

impl State<'_, '_> {
    pub(super) fn context(&mut self, term: TermId) -> Option<(SymbolId, EnvironmentId)> {
        let term = self.session.store.unalias(term);
        match *self.session.store.term(term) {
            Term::Component { .. } => {
                let (symbol, environment, instance) = self.session.component_view_context(term)?;
                Some((
                    symbol,
                    self.session
                        .store
                        .component_environment(environment, symbol, instance),
                ))
            }
            Term::ContextualField { referent, .. } => self.context(referent),
            Term::Declared { reference, .. } => self.context(reference),
            Term::Surface(inner) => self.context(inner),
            Term::Nominal { symbol, .. } => Some((symbol, self.session.store.empty_environment())),
            Term::Family {
                symbol,
                environment,
                ..
            } => Some((symbol, environment)),
            Term::Bound {
                symbol,
                environment,
                ..
            } => Some((symbol, environment)),
            Term::Application { family, .. } => {
                if let Some(context) = self.session.published_application(term) {
                    Some(context)
                } else {
                    self.context(family).filter(|(symbol, _)| {
                        self.session.core.symbol(*symbol).kind()
                            == crate::declarations::kinds::Kind::BuiltinType
                    })
                }
            }
            _ => None,
        }
    }

    /// Component environments add an ownership layer above their actual formal
    /// bindings. Report every effective inherited binding exactly once.
    pub(super) fn report_bindings(
        &self,
        mut environment: EnvironmentId,
    ) -> Vec<(SymbolId, TermId)> {
        let mut seen = HashSet::new();
        let mut bindings = Vec::new();
        loop {
            for &(formal, value) in self.session.store.bindings(environment) {
                if seen.insert(formal) {
                    bindings.push((formal, value));
                }
            }
            let Some(parent) = self.session.store.parent_environment(environment) else {
                break;
            };
            environment = parent;
        }
        bindings.sort_by_key(|(formal, _)| *formal);
        bindings
    }

    /// A required method occurrence belongs to an actual context slot. This is
    /// report provenance; it does not change the method's semantic type identity.
    pub(super) fn describe_context_method(&mut self, method: TermId, slot: TermId) -> Json {
        let method = self.session.store.unalias(method);
        let slot = self.session.store.unalias(slot);
        if let Some(id) = self.context_reference_ids.get(&(method, slot)) {
            return self
                .references
                .get(id)
                .cloned()
                .unwrap_or_else(|| json!({"reference_id":id,"recursive":true}));
        }
        let id = format!("native-context-method-{}", self.context_reference_ids.len());
        self.context_reference_ids
            .insert((method, slot), id.clone());
        let mut selected = self.describe(method);
        let owner = self.describe(slot);
        selected["reference_id"] = json!(id);
        selected["role_owner"] = owner["reference_id"].clone();
        selected["instance"] = owner["instance"].clone();
        self.references.insert(id, selected.clone());
        selected
    }

    /// Authored builtin applications retain the binder's observed formal uses.
    /// Computed literal types continue to use the canonical semantic descriptor.
    pub(super) fn describe_authored_type(&mut self, term: TermId) -> Json {
        let term = self.session.store.unalias(term);
        if let Some(id) = self.authored_type_reference_ids.get(&term) {
            return self
                .references
                .get(id)
                .cloned()
                .unwrap_or_else(|| json!({"reference_id":id,"recursive":true}));
        }
        let mut application = term;
        loop {
            match *self.session.store.term(application) {
                Term::Declared { reference, .. } => {
                    application = self.session.store.unalias(reference)
                }
                Term::Surface(inner) => application = self.session.store.unalias(inner),
                _ => break,
            }
        }
        let Term::Application { arguments, .. } = *self.session.store.term(application) else {
            return self.describe(term);
        };
        if !self.context(application).is_some_and(|(symbol, _)| {
            self.session.core.symbol(symbol).kind() == crate::declarations::kinds::Kind::BuiltinType
        }) {
            return self.describe(term);
        }
        let bindings = self
            .session
            .source_application_events()
            .find(|event| {
                event
                    .application
                    .map(|term| self.session.store.unalias(term))
                    == Some(application)
                    && matches!(
                        event.completion,
                        crate::templates::ReportCompletion::Resolved(_)
                    )
                    && !event.bindings.is_empty()
            })
            .map(|event| {
                event
                    .bindings
                    .iter()
                    .map(|(formal, argument)| (*formal, self.session.uses.get(*argument).term))
                    .collect::<Vec<_>>()
            });
        let mut selected = self.describe(term);
        let arguments = self.session.store.elements(arguments).collect::<Vec<_>>();
        let arguments = json!(
            arguments
                .into_iter()
                .map(|argument| self.describe_authored_type(argument)["reference_id"].clone())
                .collect::<Vec<_>>()
        );
        if bindings.is_none() && selected["arguments"] == arguments {
            return selected;
        }
        let id = format!(
            "native-authored-type-{}",
            self.authored_type_reference_ids.len()
        );
        self.authored_type_reference_ids.insert(term, id.clone());
        selected["reference_id"] = json!(id);
        if let Some(bindings) = bindings {
            selected["bindings"] = json!({});
            for (formal, argument) in bindings {
                let note = self.session.core.note(formal);
                let argument = self.describe_authored_type(argument);
                selected["bindings"][format!(
                    "{}:{}:{}:{}",
                    note.file, note.line, note.column, note.declaration
                )] = argument["reference_id"].clone();
            }
        }
        selected["arguments"] = arguments;
        self.references.insert(id, selected.clone());
        selected
    }

    /// A source occurrence retains its actual lexical bindings and component
    /// even when the canonical field term intentionally has no environment.
    pub(super) fn describe_occurrence(
        &mut self,
        term: TermId,
        symbol: SymbolId,
        environment: EnvironmentId,
    ) -> Json {
        if let Some(id) = self.occurrence_reference_ids.get(&(symbol, environment)) {
            return self
                .references
                .get(id)
                .cloned()
                .unwrap_or_else(|| json!({"reference_id":id,"recursive":true}));
        }
        let id = format!("native-occurrence-{}", self.occurrence_reference_ids.len());
        self.occurrence_reference_ids
            .insert((symbol, environment), id.clone());
        let mut selected = self.describe(term);
        selected["reference_id"] = json!(id);
        selected["instance"] = self
            .session
            .store
            .environment_instance(environment)
            .map_or_else(|| json!([]), |instance| json!([format!("{instance:?}")]));
        selected["bindings"] = json!({});
        for (formal, value) in self.report_bindings(environment) {
            let note = self.session.core.note(formal);
            let value = self.describe(value);
            selected["bindings"][format!(
                "{}:{}:{}:{}",
                note.file, note.line, note.column, note.declaration
            )] = value["reference_id"].clone();
        }
        self.references.insert(id, selected.clone());
        selected
    }

    pub(super) fn describe(&mut self, term: TermId) -> Json {
        let term = self.session.store.unalias(term);
        if let Some(id) = self.reference_ids.get(&term) {
            return self
                .references
                .get(id)
                .cloned()
                .unwrap_or_else(|| json!({"reference_id":id,"recursive":true}));
        }
        let id = format!("native-reference-{}", self.reference_ids.len());
        self.reference_ids.insert(term, id.clone());
        if let Some((referent, owner)) = self.session.contextual_field(term) {
            let mut result = self.describe(referent);
            result["reference_id"] = json!(id);
            result["role_owner"] = self.describe(owner)["reference_id"].clone();
            self.references.insert(id, result.clone());
            return result;
        }
        let context = self.context(term);
        let mut result = json!({"reference_id":id,"arguments":[],"bindings":{},"instance":[],"surface":null,"role_owner":null,"provenance":[]});
        if let Some((symbol, environment)) = context {
            let view = self.session.core.symbol(symbol);
            let note = self.session.core.note(symbol);
            result["declaration"] = json!(format!(
                "{}:{}:{}:{}",
                note.file, note.line, note.column, view.name
            ));
            result["name"] = json!(view.name);
            result["kind"] = json!(view.kind().as_str());
            if let Some(instance) = self.session.store.environment_instance(environment) {
                // Session-local instance identity preserves distinct creations.
                result["instance"] = json!([format!("{instance:?}")]);
            }
            let bindings = self.report_bindings(environment);
            for (formal, value) in bindings {
                let key = self.session.core.note(formal);
                let binding = self.describe(value);
                result["bindings"][format!(
                    "{}:{}:{}:{}",
                    key.file, key.line, key.column, key.declaration
                )] = binding["reference_id"].clone();
            }
        } else if self.session.constant_value(term).is_some() {
            result["kind"] = json!("value");
            result["name"] = json!("<constant>");
            result["declaration"] = Json::Null;
        } else {
            result["kind"] = json!("native_term");
            result["name"] = json!(format!("{term:?}"));
            result["declaration"] = Json::Null;
        }
        let mut argument_source = term;
        let arguments = loop {
            match *self.session.store.term(argument_source) {
                Term::Declared { reference, .. } => {
                    argument_source = self.session.store.unalias(reference)
                }
                Term::Surface(inner) => argument_source = self.session.store.unalias(inner),
                Term::Application { arguments, .. } => break Some(arguments),
                _ => break None,
            }
        };
        if let Some(arguments) = arguments {
            for argument in self.session.store.elements(arguments).collect::<Vec<_>>() {
                let description = self.describe(argument);
                result["arguments"]
                    .as_array_mut()
                    .unwrap()
                    .push(description["reference_id"].clone());
            }
        }
        self.references.insert(id, result.clone());
        result
    }
}

impl State<'_, '_> {
    /// Project stored semantic records, not a fabricated history of source uses.
    pub(super) fn completed_applications(&mut self) -> (Vec<Json>, Vec<Json>) {
        use crate::templates::{CandidateState, SelectionOutcome};
        let mut applications = self.session.published_applications().collect::<Vec<_>>();
        applications.sort_by_key(|(term, symbol, _)| {
            (self.session.core.note(*symbol), format!("{term:?}"))
        });
        let mut published = Vec::new();
        for (application, symbol, environment) in applications {
            let selected = self.session.core.note(symbol);
            let mut bindings = Vec::new();
            let pairs = self.report_bindings(environment);
            for (formal, argument) in pairs {
                bindings.push(json!({"formal":self.session.core.symbol(formal).name,
                    "argument":self.describe(argument)}));
            }
            published.push(json!({"application":self.describe(application),
                "selected_declaration":{"file":selected.file,"line":selected.line,"column":selected.column,"name":selected.declaration},
                "bindings":bindings,"source_occurrence":null,
                "dependent":self.session.store.contains_dependent(application),
                "semantic_completion":"not_inferred_from_publication"}));
        }
        // Extract only report metadata while borrowing decisions. In particular,
        // CandidateDecision::matching retains shared proof recipes and must not
        // be cloned merely to serialize candidate states.
        let mut decisions = self.session.application_decisions().map(|(application, decision)| {
            let primary = self.session.core.note(decision.primary);
            let outcome = match &decision.outcome {
                SelectionOutcome::Pending => json!({"state":"pending"}),
                SelectionOutcome::Primary => json!({"state":"primary"}),
                SelectionOutcome::Selected(symbol) => {
                    let note = self.session.core.note(*symbol);
                    json!({"state":"selected","declaration":{"file":note.file,"line":note.line,"column":note.column,"name":note.declaration}})
                }
                SelectionOutcome::NoImplementation => json!({"state":"no_implementation"}),
                SelectionOutcome::Ambiguous(candidates) => json!({"state":"ambiguous","candidate_indices":candidates}),
                SelectionOutcome::HardFailure(code) => json!({"state":"hard_failure","code":code}),
            };
            let candidates = decision.candidates.iter().map(|candidate| {
                let note = self.session.core.note(candidate.candidate);
                let state = match candidate.state {
                    CandidateState::PatternRejected => "pattern_rejected",
                    CandidateState::AdmissionRejected => "admission_rejected",
                    CandidateState::ReplayRejected => "replay_rejected",
                    CandidateState::GuardRejected => "guard_rejected",
                    CandidateState::Pending => "pending",
                    CandidateState::Viable => "viable",
                };
                json!({"declaration":{"file":note.file,"line":note.line,"column":note.column,"name":note.declaration},
                    "state":state,"needed_for_choice":candidate.needed_for_choice,"failure":candidate.failure})
            }).collect::<Vec<_>>();
            let metadata = json!({
                "primary":{"file":primary.file,"line":primary.line,"column":primary.column,"name":primary.declaration},
                "outcome":outcome,"candidates":candidates,"source_occurrence":null});
            (application,primary,metadata)
        }).collect::<Vec<_>>();
        decisions.sort_by_key(|(term, primary, _)| (primary.clone(), format!("{term:?}")));
        let mut outcomes = Vec::new();
        for (application, _, mut metadata) in decisions {
            metadata["application"] = self.describe(application);
            outcomes.push(metadata);
        }
        (published, outcomes)
    }
}
