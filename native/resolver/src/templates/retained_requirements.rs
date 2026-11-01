//! A primary requirement has one actual evaluation and one canonical result.
//! Caller-specific rejection permission is applied only when projecting the result.
use super::capture_uses::CandidateState;
use super::guard_projection::ProjectionSeed;
use super::guard_proofs::RecipeId;
use super::reference_uses::UseContext;
use super::resolve::Answer;
use super::retained_candidate::RetainedObligation;
use super::*;
use crate::declarations::model::{Diagnostic, ScopeId, SymbolId};
use crate::intern::map;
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

    pub(super) fn retained_requirement_evaluate(
        &mut self,
        _primary: SymbolId,
        environment: EnvironmentId,
        phase: RequirementPhase,
        expression: &'a Value,
        scope: ScopeId,
        callsite: &'a Value,
        caller_scope: ScopeId,
    ) -> Answer<Rc<RetainedRequirement>> {
        let token = self.substitution.fresh_token();
        let site = self.use_site(callsite, caller_scope);
        let seed = self.guard_proofs.seeds.len() as u32;
        self.guard_proofs
            .seeds
            .push(ProjectionSeed::new(token, site));
        let context = UseContext {
            token,
            environment: self.guard_projection_environment(environment, None, seed),
        };
        match phase {
            RequirementPhase::Entry => self.store.counters.retained_entry_requirements += 1,
            RequirementPhase::Fallback => self.store.counters.retained_fallback_requirements += 1,
        }
        let boundary = self.substitution.enter_token(token);
        let evaluated = self.evaluated_condition_use(expression, scope, environment, context, 0);
        self.substitution.leave(boundary);

        let (outcome, evidence, mut failure) = match evaluated {
            Ok((Some(true), evidence)) => (RequirementOutcome::True, evidence, None),
            Ok((Some(false), evidence)) => (RequirementOutcome::False, evidence, None),
            Ok((None, evidence)) => (RequirementOutcome::Pending, evidence, None),
            Err(failure) => (
                RequirementOutcome::Failure,
                failure.evidence,
                Some(failure.diagnostic),
            ),
        };
        let markers = self.guard_proofs.seeds[seed as usize].markers.clone();
        self.store.counters.retained_markers += markers.len() as u64;
        let cause = self
            .abstract_guard_proof(evidence, &markers, &mut map(), 0)
            .map_err(|error| self.diagnostic(error, callsite, caller_scope))?;
        let source = expression as *const Value as usize;
        let obligations = if outcome == RequirementOutcome::Pending {
            vec![RetainedObligation {
                stage: CandidateState::GuardRejected,
                source,
                scope,
                environment,
            }]
        } else {
            Vec::new()
        };
        let failure_at_callsite = failure.as_ref().is_some_and(|diagnostic| {
            diagnostic.source_node == Some(callsite as *const Value as usize)
        });
        if failure_at_callsite {
            if let Some(diagnostic) = &mut failure {
                diagnostic.file.clear();
                diagnostic.line = 0;
                diagnostic.column = 0;
                diagnostic.source_node = None;
            }
        }
        Ok(Rc::new(RetainedRequirement {
            phase,
            outcome,
            source: Some(source),
            scope,
            environment,
            cause: Some(cause),
            failure,
            failure_at_callsite,
            obligations,
        }))
    }
}

#[test]
fn requirement_leaf_retains_actual_outcomes_and_restores_the_caller_token() {
    crate::stack::run(8192, || {
        for (expression, expected) in [
            ("true", RequirementOutcome::True),
            ("false", RequirementOutcome::False),
            ("Flag", RequirementOutcome::Pending),
            ("MissingLocal", RequirementOutcome::Failure),
        ] {
            let source =
                format!("module Need[value Flag:Boolean] requires all evaluate({expression}) {{}}");
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (root, _) = parser
                .parse(&source)
                .unwrap_or_else(|_| panic!("invalid requirement fixture"));
            let documents = vec![("/p/requirement.garns".to_owned(), root)];
            let mut core = crate::declarations::Core::new(&parser, &documents).unwrap();
            core.link_all();
            assert!(core.diagnostics().is_empty());
            let file = core.file_scopes().next().unwrap().1;
            let primary = core.lookup("Need", file).unwrap();
            let view = core.symbol(primary);
            let scope = view.members().unwrap();
            let callsite = view.origin.node().unwrap();
            let mut session = Session::new(core, 4096).unwrap();
            let expression = session.guard_expression(primary, true).unwrap().unwrap();
            let environment = session.store.empty_environment();
            let absent = session.retained_requirement_unreached(
                primary,
                environment,
                RequirementPhase::Fallback,
                None,
            );
            let unreached = session.retained_requirement_unreached(
                primary,
                environment,
                RequirementPhase::Entry,
                Some(expression),
            );
            assert_eq!(absent.outcome, RequirementOutcome::Absent);
            assert!(absent.source.is_none() && absent.cause.is_none());
            assert_eq!(unreached.outcome, RequirementOutcome::Unreached);
            assert!(unreached.cause.is_none());
            assert_eq!(session.store.counters.retained_entry_requirements, 0);
            let (boundary, caller_token) = session.substitution.interface();
            let retained = session
                .retained_requirement_evaluate(
                    primary,
                    environment,
                    RequirementPhase::Entry,
                    expression,
                    scope,
                    callsite,
                    file,
                )
                .unwrap();
            assert_eq!(session.substitution.current(), Some(caller_token));
            session.substitution.leave(boundary);
            assert_eq!(session.substitution.current(), None);
            assert_eq!(retained.outcome, expected);
            assert_eq!(retained.source, Some(expression as *const Value as usize));
            assert!(retained.cause.is_some());
            assert_eq!(session.store.counters.retained_entry_requirements, 1);
            assert_eq!(session.store.counters.retained_fallback_requirements, 0);
            if expected == RequirementOutcome::Pending {
                assert_eq!(retained.obligations.len(), 1);
                let obligation = &retained.obligations[0];
                assert_eq!(obligation.stage, CandidateState::GuardRejected);
                assert_eq!(
                    (obligation.source, obligation.scope, obligation.environment),
                    (expression as *const Value as usize, scope, environment)
                );
            } else {
                assert!(retained.obligations.is_empty());
            }
            if expected == RequirementOutcome::Failure {
                let failure = retained.failure.as_ref().unwrap();
                assert_eq!(failure.code, "E_NAME");
                assert!(!retained.failure_at_callsite);
                assert_eq!(failure.file, "/p/requirement.garns");
                assert!(failure.line > 0 && failure.column > 0);
            } else {
                assert!(retained.failure.is_none());
            }
        }
    })
    .unwrap();
}

#[test]
fn retained_requirement_route_stays_closed_until_registration_finishes() {
    crate::stack::run(8192, || {
        let source = "module Need[value Flag:Boolean] requires all evaluate(Flag) {} module Test {public alias A=Need[true]}";
        let parser = garns_syntax::Parser::embedded().unwrap();
        let (root, _) = parser.parse(source)
            .unwrap_or_else(|_| panic!("invalid registration fixture"));
        let documents = vec![("/p/registration.garns".to_owned(), root)];
        let mut core = crate::declarations::Core::new(&parser, &documents).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty());
        let file = core.file_scopes().next().unwrap().1;
        let primary = core.lookup("Need", file).unwrap();
        let test = core.symbol(core.lookup("Test", file).unwrap()).members().unwrap();
        let alias = core.symbol(core.lookup("A", test).unwrap());
        let rhs = crate::cst::after_token(alias.origin.node().unwrap(), "=").unwrap();
        let scope = alias.members().unwrap();
        let mut session = Session::new(core, 4096).unwrap();
        assert!(!session.registered);
        // Registration uses this internal resolution path; public resolve starts
        // registration itself and cannot exercise the incomplete-registry boundary.
        let term = session.resolve_at(rhs, scope, session.store.empty_environment(), 0).unwrap();
        let application = session.store.unalias(term);
        let environment = session.application_environments[&application];
        assert!(!session.retained_selection_eligible(primary, application, environment).unwrap());
        assert_eq!(session.store.counters.retained_tasks, 0);
        assert_eq!(session.store.counters.retained_entry_requirements, 0);
        assert!(session.retained_selections.is_empty());
        session.register_specializations().unwrap();
        assert!(session.registered);
        assert!(session.retained_selection_eligible(primary, application, environment).unwrap());
        // Eligibility is metadata only. This test does not re-run a legacy-cached
        // query or require changes to registration's existing cache policy.
        assert_eq!(session.store.counters.retained_tasks, 0);
        assert!(session.retained_selections.is_empty());
    }).unwrap();
}
