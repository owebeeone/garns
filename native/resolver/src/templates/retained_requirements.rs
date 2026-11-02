//! A primary requirement has one actual evaluation and one canonical result.
//! Caller-specific rejection permission is applied only when projecting the result.
use super::guard_proofs::RecipeId;
use super::retained_candidate::RetainedObligation;
use super::*;
use crate::declarations::model::{Diagnostic, ScopeId, SymbolId};
use garns_syntax::Value;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RequirementOutcome {
    Absent,
    Unreached,
    True,
    False,
    Pending,
    Failure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RequirementPhase {
    Entry,
    Fallback,
}

pub(super) struct RetainedRequirement {
    pub phase: RequirementPhase,
    pub outcome: RequirementOutcome,
    pub source: Option<usize>,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
    pub cause: Option<RecipeId>,
    pub failure: Option<Diagnostic>,
    pub failure_at_callsite: bool,
    pub obligations: Vec<RetainedObligation>,
}

impl<'a> Session<'a> {
    /// Presence is metadata, not evidence that a requirement was evaluated.
    pub(super) fn retained_requirement_unreached(
        &self,
        primary: SymbolId,
        environment: EnvironmentId,
        phase: RequirementPhase,
        expression: Option<&'a Value>,
    ) -> Rc<RetainedRequirement> {
        let view = self.core.symbol(primary);
        Rc::new(RetainedRequirement {
            phase,
            outcome: if expression.is_some() {
                RequirementOutcome::Unreached
            } else {
                RequirementOutcome::Absent
            },
            source: expression.map(|node| node as *const Value as usize),
            scope: view.members().unwrap_or(view.scope),
            environment,
            cause: None,
            failure: None,
            failure_at_callsite: false,
            obligations: Vec::new(),
        })
    }
}

#[test]
fn scheduled_requirements_retain_outcomes_and_restore_the_caller_token() {
    crate::stack::run(8192, || {
        for (expression, expected) in [("true", RequirementOutcome::True), ("false", RequirementOutcome::False), ("Flag", RequirementOutcome::Pending), ("MissingLocal", RequirementOutcome::Failure)] {
            let source = format!("module Outer[value Flag:Boolean] {{ public module Need[value Dummy:Boolean] requires all evaluate({expression}) {{}} }} module Test {{ public alias A=Outer.Need[true] }}");
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (root, _) = parser.parse(&source).unwrap_or_else(|_|panic!("invalid requirement fixture"));
            let documents = vec![("/p/requirement.garns".to_owned(), root)];
            let mut core = crate::declarations::Core::new(&parser, &documents).unwrap();
            core.link_all(); assert!(core.diagnostics().is_empty());
            let file = core.file_scopes().next().unwrap().1;
            let test = core.symbol(core.lookup("Test", file).unwrap()).members().unwrap();
            let alias = core.symbol(core.lookup("A", test).unwrap());
            let rhs = crate::cst::after_token(alias.origin.node().unwrap(), "=").unwrap();
            let scope = alias.members().unwrap();
            let mut session = Session::new(core, 4096).unwrap();
            let (boundary, caller) = session.substitution.interface();
            let result = session.resolve(rhs, scope, session.store.empty_environment());
            assert_eq!(session.substitution.current(), Some(caller));
            session.substitution.leave(boundary);
            assert!(session.registered);
            assert_eq!(session.store.counters.retained_entry_requirements, 1);
            let retained = session.retained_selections.values().map(|s|&s.entry).find(|r|r.outcome != RequirementOutcome::Absent).unwrap();
            assert_eq!(retained.outcome, expected);
            assert!(retained.source.is_some() && retained.cause.is_some());
            assert_eq!(retained.obligations.len(), usize::from(expected == RequirementOutcome::Pending));
            if expected == RequirementOutcome::Failure {
                assert_eq!(retained.failure.as_ref().unwrap().code, "E_NAME");
                assert_eq!(retained.failure.as_ref().unwrap().file, "/p/requirement.garns");
            }
            let before = session.store.counters.retained_entry_requirements;
            assert_eq!(session.resolve(rhs, scope, session.store.empty_environment()).map_err(|e| e.code), result.map_err(|e|e.code));
            assert_eq!(session.store.counters.retained_entry_requirements, before);
            assert!(session.route_audit.root.is_empty() && session.route_audit.in_task.is_empty());
        }
    }).unwrap();
}
