//! Report projection of authoritative retained compile-time condition outcomes.
use crate::declarations::kinds::Kind;
use crate::templates::TermId;

#[derive(Clone)]
pub(crate) struct ConceptFact {
    pub condition_root: usize,
    /// Present only when the retained condition producer completed a Boolean value.
    pub constant_value: Option<TermId>,
}

use super::*;
use crate::declarations::model::ScopeRole;

impl<'s, 'a> State<'s, 'a> {
    pub(super) fn check_concept(&mut self, symbol: SymbolId, environment: EnvironmentId) {
        let check = match self
            .session
            .check_concept_condition_scheduled(symbol, environment)
        {
            Ok(check) => check,
            Err(diagnostic) => {
                self.diagnostics.record(diagnostic);
                return;
            }
        };
        let Some(condition_root) = self.observe_condition_check(symbol, &check) else {
            return;
        };
        // Definition checking may establish a truth independently of its inputs.
        // Public constant access still requires every own/enclosing input bound.
        let constant_value = if self.concept_constant_admissible(symbol, environment) {
            check.constant_value
        } else {
            None
        };
        self.concept_facts.insert(
            (symbol, environment),
            ConceptFact {
                condition_root,
                constant_value,
            },
        );
    }

    fn concept_constant_admissible(&self, symbol: SymbolId, environment: EnvironmentId) -> bool {
        let complete = |owner: SymbolId| {
            self.session
                .core
                .symbol(owner)
                .formals
                .iter()
                .all(|formal| {
                    self.session
                        .store
                        .binding(environment, *formal)
                        .is_some_and(|term| !self.session.store.contains_dependent(term))
                })
        };
        if !complete(symbol) {
            return false;
        }
        let mut scope = Some(self.session.core.symbol(symbol).scope);
        while let Some(current) = scope {
            let view = self.session.core.scope(current);
            if let ScopeRole::Owned(owner) = view.role {
                if !complete(owner) {
                    return false;
                }
            }
            scope = view.parent;
        }
        true
    }
}

impl State<'_, '_> {
    /// Retain only the application formed by the existing source binder at this
    /// exact expression occurrence. Its evaluated Boolean is not an application.
    fn matching_concept_application_frames(
        &self,
        at: &Value,
        environment: EnvironmentId,
    ) -> Vec<usize> {
        use crate::declarations::references::{Step, spine};
        use crate::templates::{ReportCompletion, Term};
        let grammar = self.session.core.grammar();
        if !matches!(
            grammar.rule(at),
            "path" | "postfix" | "identifier" | "type_ref" | "callable_path"
        ) {
            return Vec::new();
        }
        let Some(view) = spine(grammar, at).ok().flatten() else {
            return Vec::new();
        };
        let site = match view.steps.last() {
            Some(Step::Bracket { at, .. }) => *at,
            None => view.root,
            _ => return Vec::new(),
        };
        self.session
            .source_application_events()
            .enumerate()
            .filter_map(|(frame, event)| {
                if event.environment != environment
                    || !matches!(
                        event.completion,
                        ReportCompletion::Resolved(_) | ReportCompletion::Pending
                    )
                {
                    return None;
                }
                let (source, _) = self.session.report_source_site(event.site)?;
                if !std::ptr::eq(source, at) && !std::ptr::eq(source, site) {
                    return None;
                }
                let mut receiver = event.receiver;
                for _ in 0..self.session.store.max_depth {
                    receiver = self.session.store.unalias(receiver);
                    match *self.session.store.term(receiver) {
                        Term::Family { symbol, .. } => {
                            return (self.session.core.symbol(symbol).kind() == Kind::Concept)
                                .then_some(frame)
                                .filter(|_| event.application.is_some());
                        }
                        Term::FamilyView { family, .. } => receiver = family,
                        Term::Declared { reference, .. } | Term::Surface(reference) => {
                            receiver = reference
                        }
                        _ => return None,
                    }
                }
                None
            })
            .collect()
    }
    pub(super) fn concept_application_frame(
        &self,
        at: &Value,
        environment: EnvironmentId,
    ) -> Option<usize> {
        let frames = self.matching_concept_application_frames(at, environment);
        match frames.as_slice() {
            [frame] => Some(*frame),
            _ => None,
        }
    }

    pub(super) fn concept_application_frame_for_owner(
        &self,
        at: &Value,
        environment: EnvironmentId,
        owner: SymbolId,
    ) -> Option<usize> {
        use crate::templates::SourceFrameOwner;
        let frames = self.matching_concept_application_frames(at, environment);
        let expected = SourceFrameOwner::Definition {
            symbol: owner,
            environment,
        };
        let owned: Vec<_> = frames
            .iter()
            .copied()
            .filter(|frame| {
                self.session
                    .source_application_frame(*frame)
                    .is_some_and(|frame| frame.parent == Some(expected))
            })
            .collect();
        if !owned.is_empty() {
            return (owned.len() == 1).then_some(owned[0]);
        }
        // Runtime expression requests have no compile-time evaluation owner.
        // Never substitute an actual application's body for a missing definition.
        let mut runtime = frames.into_iter().filter(|frame| {
            self.session
                .source_application_frame(*frame)
                .is_some_and(|frame| frame.parent.is_none())
        });
        let frame = runtime.next()?;
        runtime.next().is_none().then_some(frame)
    }

    pub(super) fn concept_application_witness(
        &self,
        at: &Value,
        environment: EnvironmentId,
    ) -> Option<TermId> {
        let frames = self.matching_concept_application_frames(at, environment);
        let mut applications = frames
            .into_iter()
            .filter_map(|frame| self.session.source_application_frame(frame)?.application);
        let application = applications.next()?;
        applications
            .all(|other| other == application)
            .then_some(application)
    }
}
