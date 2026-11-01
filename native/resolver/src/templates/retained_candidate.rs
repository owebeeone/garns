//! Scalar candidate execution retains actual results and abstracts their causes
//! once. A suspended frame owns its token; no ambient boundary crosses a yield.
use super::capture_uses::CandidateState;
use super::guard_projection::{ProjectionCaller, ProjectionSeed};
use super::guard_proofs::RecipeId;
use super::matching::MatchRecord;
use super::reference_uses::{UseContext, UseFailure};
use super::resolve::Answer;
use super::uses::{EvidenceId, UseId};
use super::*;
use crate::declarations::model::{Diagnostic, Entity, ScopeId, SymbolId};
use crate::intern::{Map, map};
use garns_syntax::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RetainedOutcome {
    Viable,
    Rejected,
    Pending,
    Hard,
}

#[test]
fn candidate_token_reentry_restores_the_callers_boundary() {
    let mut substitution = uses::Substitution::default();
    let (outer, caller) = substitution.interface();
    let candidate = substitution.fresh_token();
    for _ in 0..3 {
        let leaf = substitution.enter_token(candidate);
        assert_eq!(substitution.current(), Some(candidate));
        let body = substitution.body();
        assert_eq!(substitution.current(), None);
        substitution.leave(body);
        assert_eq!(substitution.current(), Some(candidate));
        substitution.leave(leaf);
        assert_eq!(substitution.current(), Some(caller));
    }
    substitution.leave(outer);
    assert_eq!(substitution.current(), None);
}

#[test]
fn actual_unknown_checks_retain_source_obligations_after_outcome_reduction() {
    crate::stack::run(8192, || {
        for (source, stage, outcome) in [
            (
                "module Outer[value Flag:Boolean] {module Pick[value A:Integer] {public alias R=0} specialize[value K:Integer] module Pick[K] requires evaluate(Flag) {public alias R=1} public alias R=Pick[1].R} module Test {public alias Open=Outer.R}",
                CandidateState::GuardRejected,
                RetainedOutcome::Pending,
            ),
            (
                "module Outer[value Flag:Integer] {module Pick[value A:Integer,value B:Integer] {public alias R=0} specialize[value K:Integer] module Pick[K,K+Flag] requires evaluate(false) {public alias R=1} public alias R=Pick[1,2].R} module Test {public alias Open=Outer.R}",
                CandidateState::ReplayRejected,
                RetainedOutcome::Rejected,
            ),
        ] {
            let parser = garns_syntax::Parser::embedded().unwrap();
            let (root, _) = parser.parse(source).unwrap_or_else(|_| panic!("invalid obligation fixture"));
            let documents = vec![("/p/obligation.garns".to_owned(), root)];
            let mut core = crate::declarations::Core::new(&parser, &documents).unwrap();
            core.link_all();
            assert!(core.diagnostics().is_empty());
            let file = core.file_scopes().next().unwrap().1;
            let test = core.symbol(core.lookup("Test", file).unwrap()).members().unwrap();
            let alias = core.symbol(core.lookup("Open", test).unwrap());
            let rhs = crate::cst::after_token(alias.origin.node().unwrap(), "=").unwrap();
            let scope = alias.members().unwrap();
            let mut session = Session::new(core, 4096).unwrap();
            session.resolve(rhs, scope, session.store.empty_environment()).unwrap();
            let candidate = session.retained_selections.values()
                .flat_map(|selection| selection.candidates.iter())
                .find(|candidate| !candidate.obligations.is_empty()).unwrap().clone();
            assert_eq!(candidate.outcome, outcome);
            assert_eq!(candidate.obligations.len(), 1);
            let obligation = &candidate.obligations[0];
            assert_eq!(obligation.stage, stage);
            assert_ne!(obligation.source, 0);
            let formal = session.core.symbol(candidate.candidate).formals[0];
            assert_eq!(session.store.binding(obligation.environment, formal), candidate.captures.get(&formal).copied());
            if stage == CandidateState::GuardRejected {
                let expression = session.guard_expression(candidate.candidate, false).unwrap().unwrap();
                assert_eq!(obligation.source, expression as *const Value as usize);
                assert_eq!(obligation.scope, session.core.symbol(candidate.candidate).members().unwrap());
            } else {
                let Term::PendingValue { syntax, .. } = *session.store.term(candidate.matching.deferred[0].0) else {
                    panic!("deferred scalar replay must retain its syntax");
                };
                let (node, scope) = session.syntax_nodes[syntax as usize];
                assert_eq!((obligation.source, obligation.scope), (node as *const Value as usize, scope));
            }
        }
    }).unwrap();
}

#[derive(Clone)]
pub(super) struct RetainedBinding {
    pub symbol: SymbolId,
    pub term: TermId,
    /// Facet order is rules::ALL_FACETS: value, kind, type, validity, shape, member.
    pub facets: [RecipeId; 6],
}

/// An actually evaluated check whose result remains unknown. This is source
/// context for an obligation, not a fabricated binding or an input-cause recipe.
#[derive(Clone)]
pub(super) struct RetainedObligation {
    pub stage: CandidateState,
    pub source: usize,
    pub scope: ScopeId,
    pub environment: EnvironmentId,
}

#[derive(Clone)]
pub(super) struct RetainedCandidate {
    pub execution_complete: bool,
    pub candidate: SymbolId,
    pub environment: EnvironmentId,
    pub captures: Captures,
    pub matching: MatchRecord,
    pub state: CandidateState,
    pub outcome: RetainedOutcome,
    pub failure: Option<Diagnostic>,
    pub failure_at_callsite: bool,
    pub contextual_failure: bool,
    pub cause: RecipeId,
    pub defaults: Vec<RetainedBinding>,
    pub obligations: Vec<RetainedObligation>,
    pub supports: Vec<super::retained_support_records::RetainedSupport>,
}

/// One immutable check result. Ready checks share the frame's completed bindings,
/// but their status and proof are merged only in authored order by the caller.
#[derive(Clone)]
pub(super) struct RetainedStage {
    pub execution_complete: bool,
    pub state: CandidateState,
    pub outcome: Option<RetainedOutcome>,
    pub evidence: EvidenceId,
    pub canonical_cause: Option<RecipeId>,
    pub failure: Option<Diagnostic>,
    pub failure_at_callsite: bool,
    pub contextual_failure: bool,
    pub obligations: Vec<RetainedObligation>,
}

pub(super) struct CandidateFrame {
    pub execution_complete: bool,
    pub candidate: SymbolId,
    pub environment: EnvironmentId,
    pub captures: Captures,
    pub matching: MatchRecord,
    pub context: UseContext,
    pub seed: u32,
    pub state: CandidateState,
    pub outcome: Option<RetainedOutcome>,
    pub evidence: EvidenceId,
    pub canonical_cause: Option<RecipeId>,
    pub defaults: Vec<(SymbolId, UseId)>,
    pub failure: Option<Diagnostic>,
    pub failure_at_callsite: bool,
    pub contextual_failure: bool,
    pub obligations: Vec<RetainedObligation>,
    pub supports: Vec<super::retained_support_records::SupportObservation>,
    input_environment: EnvironmentId,
    callsite: usize,
    formals: Map<SymbolId, ()>,
    /// Failed admission does not erase a semantic capture needed by the audit,
    /// but dependent expressions must not evaluate through that invalid binding.
    unavailable: Map<SymbolId, ()>,
}

struct TerminalState {
    outcome: RetainedOutcome,
    state: CandidateState,
    evidence: EvidenceId,
    canonical_cause: Option<RecipeId>,
    failure: Option<Diagnostic>,
    failure_at_callsite: bool,
    contextual_failure: bool,
}

impl CandidateFrame {
    fn take_terminal(&mut self) -> Option<TerminalState> {
        self.outcome.take().map(|outcome| TerminalState {
            outcome,
            state: self.state,
            evidence: self.evidence,
            canonical_cause: self.canonical_cause,
            failure: self.failure.take(),
            failure_at_callsite: self.failure_at_callsite,
            contextual_failure: self.contextual_failure,
        })
    }

    fn restore_terminal(&mut self, previous: Option<TerminalState>) {
        if let Some(mut previous) = previous
            && self.outcome != Some(RetainedOutcome::Hard)
            && !(previous.outcome == RetainedOutcome::Pending
                && self.outcome == Some(RetainedOutcome::Rejected))
        {
            if previous.outcome == RetainedOutcome::Pending {
                previous.evidence = self.evidence;
                previous.canonical_cause = self.canonical_cause;
            }
            self.outcome = Some(previous.outcome);
            self.state = previous.state;
            self.evidence = previous.evidence;
            self.canonical_cause = previous.canonical_cause;
            self.failure = previous.failure;
            self.failure_at_callsite = previous.failure_at_callsite;
            self.contextual_failure = previous.contextual_failure;
        }
    }

    fn set_failure(&mut self, diagnostic: Diagnostic) {
        self.contextual_failure = false;
        self.failure_at_callsite =
            diagnostic.cycle_origin.is_none() && diagnostic.source_node == Some(self.callsite);
        self.failure = Some(diagnostic);
    }
}

impl<'a> Session<'a> {
    fn join_retained_causes(
        &mut self,
        left: Option<RecipeId>,
        right: Option<RecipeId>,
    ) -> Option<RecipeId> {
        match (left, right) {
            (Some(left), Some(right)) => Some(self.guard_proofs.join(left, right)),
            (left, right) => left.or(right),
        }
    }

    /// Evaluates one ready check without publishing a partially aggregated result.
    /// No capture, environment, default list or marker table is copied here.
    pub(super) fn retained_candidate_check(
        &mut self,
        frame: &mut CandidateFrame,
        check: Option<usize>,
        guard: Option<(&'a Value, ScopeId)>,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<RetainedStage> {
        let state = if check.is_some() {
            CandidateState::ReplayRejected
        } else {
            CandidateState::GuardRejected
        };
        let available = if let Some(index) = check {
            match *self.store.term(frame.matching.deferred[index].0) {
                Term::PendingValue { syntax, .. } => {
                    let (node, local) = self.syntax_nodes[syntax as usize];
                    self.retained_expression_available(frame, node, local)
                }
                _ => true,
            }
        } else if let Some((node, local)) = guard {
            self.retained_expression_available(frame, node, local)
        } else {
            false
        };
        if !available {
            return Ok(RetainedStage {
                execution_complete: true,
                state,
                outcome: None,
                evidence: self.uses.closed(),
                canonical_cause: None,
                failure: None,
                failure_at_callsite: false,
                contextual_failure: false,
                obligations: Vec::new(),
            });
        }
        self.retained_isolated_check(frame, |session, frame| {
            if let Some(index) = check {
                session.retained_candidate_replay(frame, index, at, scope, 0)
            } else {
                let (node, local) = guard.expect("available guard has an expression");
                session.retained_candidate_guard(frame, node, local, 0)
            }
        })
    }

    fn retained_isolated_check(
        &mut self,
        frame: &mut CandidateFrame,
        work: impl FnOnce(&mut Self, &mut CandidateFrame) -> Answer<()>,
    ) -> Answer<RetainedStage> {
        let original = RetainedStage {
            execution_complete: frame.execution_complete,
            state: frame.state,
            outcome: frame.outcome.take(),
            evidence: std::mem::replace(&mut frame.evidence, self.uses.closed()),
            canonical_cause: frame.canonical_cause.take(),
            failure: frame.failure.take(),
            failure_at_callsite: std::mem::replace(&mut frame.failure_at_callsite, false),
            contextual_failure: std::mem::replace(&mut frame.contextual_failure, false),
            obligations: std::mem::take(&mut frame.obligations),
        };
        let result = work(self, frame);
        let stage = RetainedStage {
            execution_complete: frame.execution_complete,
            state: frame.state,
            outcome: frame.outcome,
            evidence: frame.evidence,
            canonical_cause: frame.canonical_cause.take(),
            failure: frame.failure.take(),
            failure_at_callsite: frame.failure_at_callsite,
            contextual_failure: frame.contextual_failure,
            obligations: std::mem::take(&mut frame.obligations),
        };
        frame.state = original.state;
        frame.outcome = original.outcome;
        frame.evidence = original.evidence;
        frame.canonical_cause = original.canonical_cause;
        frame.failure = original.failure;
        frame.failure_at_callsite = original.failure_at_callsite;
        frame.contextual_failure = original.contextual_failure;
        frame.obligations = original.obligations;
        result.map(|()| stage)
    }

    /// Source-order reduction: first hard failure wins; a known false check
    /// defeats pending checks, while successful and pending proofs accumulate.
    pub(super) fn retained_candidate_apply(
        &mut self,
        frame: &mut CandidateFrame,
        stage: RetainedStage,
    ) {
        // Every executed unknown remains in the audit, including one later made
        // irrelevant by a rejection or by selection of a more specific candidate.
        frame.obligations.extend(stage.obligations);
        frame.execution_complete &= stage.execution_complete;
        let replaces = match (frame.outcome, stage.outcome) {
            (Some(RetainedOutcome::Hard), _) => false,
            (_, Some(RetainedOutcome::Hard)) => true,
            (Some(RetainedOutcome::Rejected), _) => false,
            (_, Some(RetainedOutcome::Rejected)) => true,
            (None | Some(RetainedOutcome::Viable), Some(RetainedOutcome::Pending)) => true,
            _ => false,
        };
        if replaces {
            let evidence = if stage.outcome == Some(RetainedOutcome::Pending) {
                self.uses.join(frame.evidence, stage.evidence)
            } else {
                stage.evidence
            };
            frame.canonical_cause = if stage.outcome == Some(RetainedOutcome::Pending) {
                self.join_retained_causes(frame.canonical_cause, stage.canonical_cause)
            } else {
                stage.canonical_cause
            };
            frame.state = stage.state;
            frame.outcome = stage.outcome;
            frame.evidence = evidence;
            frame.failure = stage.failure;
            frame.failure_at_callsite = stage.failure_at_callsite;
            frame.contextual_failure = stage.contextual_failure;
        } else if !matches!(
            frame.outcome,
            Some(RetainedOutcome::Hard | RetainedOutcome::Rejected)
        ) {
            frame.evidence = self.uses.join(frame.evidence, stage.evidence);
            frame.canonical_cause =
                self.join_retained_causes(frame.canonical_cause, stage.canonical_cause);
        }
    }

    pub(super) fn retained_candidate_start(
        &mut self,
        candidate: SymbolId,
        parent: EnvironmentId,
        input_environment: EnvironmentId,
        deduction: Option<Deduction>,
        matching: MatchRecord,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<CandidateFrame> {
        let site = self.use_site(at, scope);
        let token = self.substitution.fresh_token();
        let seed = self.guard_proofs.seeds.len() as u32;
        self.guard_proofs
            .seeds
            .push(ProjectionSeed::new(token, site));
        let mut context = UseContext {
            token,
            environment: self.guard_projection_environment(input_environment, None, seed),
        };
        let caller = ProjectionCaller {
            context,
            semantic: input_environment,
            site,
        };
        let mut bindings = Vec::with_capacity(matching.captures.len());
        for &(symbol, path) in &matching.captures {
            let argument = self
                .guard_projected_input(path, caller, 0)
                .map_err(|error| self.diagnostic(error, at, scope))?;
            bindings.push((symbol, argument));
        }
        let mut evidence = self.uses.closed();
        for &(path, facet) in &matching.causes {
            let argument = self
                .guard_projected_input(path, caller, 0)
                .map_err(|error| self.diagnostic(error, at, scope))?;
            evidence = self
                .uses
                .join(evidence, facet.project(&self.uses.get(argument)));
        }
        context.environment = self.uses.extend_environment(context.environment, bindings);
        let outcome = deduction.is_none().then_some(RetainedOutcome::Rejected);
        let captures = deduction
            .map(|deduction| deduction.captures)
            .unwrap_or_else(map);
        let environment = self.store.owned_environment(
            parent,
            candidate,
            captures
                .iter()
                .map(|(&symbol, &term)| (symbol, term))
                .collect(),
        );
        Ok(CandidateFrame {
            execution_complete: true,
            candidate,
            environment,
            captures,
            matching,
            context,
            seed,
            state: CandidateState::PatternRejected,
            outcome,
            evidence,
            canonical_cause: None,
            defaults: Vec::new(),
            failure: None,
            failure_at_callsite: false,
            contextual_failure: false,
            obligations: Vec::new(),
            input_environment,
            supports: Vec::new(),
            callsite: at as *const Value as usize,
            unavailable: map(),
            formals: self
                .core
                .symbol(candidate)
                .formals
                .iter()
                .map(|&symbol| (symbol, ()))
                .collect(),
        })
    }

    /// Forms at most one default, then admits the already formed scalar once.
    /// M3: whether a formal's admission leaf runs (and so needs its slot).
    /// Records the formal as unavailable where the existing rule says so.
    pub(super) fn retained_candidate_formal_needed(
        &mut self,
        frame: &mut CandidateFrame,
        formal: SymbolId,
    ) -> bool {
        if frame.outcome == Some(RetainedOutcome::Hard) {
            return false;
        }
        if frame.outcome.is_some() {
            let Entity::Formal(view) = &self.core.symbol(formal).entity else {
                unreachable!("candidate formal is a formal declaration");
            };
            if !frame.captures.contains_key(&formal) && view.default.is_none() {
                frame.unavailable.insert(formal, ());
                return false;
            }
            let default = (!frame.captures.contains_key(&formal))
                .then_some(view.default)
                .flatten();
            if [view.constraint, default]
                .into_iter()
                .flatten()
                .any(|node| !self.retained_expression_available(frame, node, view.constraint_scope))
            {
                frame.unavailable.insert(formal, ());
                return false;
            }
        }
        true
    }

    /// Admission consumes a graph-formed default when supplied.
    pub(super) fn retained_candidate_formal_formed(
        &mut self,
        frame: &mut CandidateFrame,
        formal: SymbolId,
        slot: Answer<Slot>,
        formed: Option<std::result::Result<UseId, UseFailure>>,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<()> {
        let previous = frame.take_terminal();
        let boundary = self.substitution.enter_token(frame.context.token);
        let result = self.retained_formal_leaf(frame, formal, slot, formed, at, scope, depth);
        self.substitution.leave(boundary);
        frame.restore_terminal(previous);
        result
    }

    fn retained_formal_leaf(
        &mut self,
        frame: &mut CandidateFrame,
        formal: SymbolId,
        slot: Answer<Slot>,
        formed: Option<std::result::Result<UseId, UseFailure>>,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<()> {
        frame.state = CandidateState::AdmissionRejected;
        let slot = match slot {
            Ok(slot) => slot,
            Err(diagnostic) => {
                frame.unavailable.insert(formal, ());
                frame.set_failure(diagnostic);
                frame.evidence = self.uses.closed();
                frame.outcome = Some(RetainedOutcome::Hard);
                return Ok(());
            }
        };
        let captured = frame.captures.contains_key(&formal);
        let argument = if captured {
            self.use_binding(frame.context.environment, formal)
                .ok_or_else(|| {
                    self.diagnostic(
                        Failure::new("E_INTERNAL", "retained capture lost its use"),
                        at,
                        scope,
                    )
                })?
        } else {
            let Entity::Formal(view) = &self.core.symbol(formal).entity else {
                unreachable!("candidate formal is a formal declaration");
            };
            let (Some(default), prefix) = (view.default, view.constraint_scope) else {
                frame.unavailable.insert(formal, ());
                frame.set_failure(self.diagnostic(
                    Failure::new(
                        "E_UNBOUND_SPECIALIZATION_PARAMETER",
                        "specialization parameter was not deduced",
                    ),
                    at,
                    scope,
                ));
                frame.evidence = self.uses.closed();
                frame.outcome = Some(RetainedOutcome::Hard);
                return Ok(());
            };
            self.store.counters.retained_defaults += 1;
            let argument = match formed.unwrap_or_else(|| {
                self.form_actual_use(
                    default,
                    Some(&slot),
                    prefix,
                    frame.environment,
                    frame.context,
                    depth + 1,
                )
            }) {
                Ok(argument) => argument,
                Err(failure) => {
                    frame.unavailable.insert(formal, ());
                    return self.retained_candidate_failure(frame, failure, at, scope);
                }
            };
            let value = self.uses.get(argument);
            frame.captures.insert(formal, value.term);
            frame.environment = self
                .store
                .extend_environment(frame.environment, vec![(formal, value.term)]);
            frame.context.environment = self
                .uses
                .extend_environment(frame.context.environment, vec![(formal, argument)]);
            frame.defaults.push((formal, argument));
            frame.evidence = self.uses.join(frame.evidence, value.validity_evidence);
            argument
        };
        let value = self.uses.get(argument);
        self.store.counters.retained_admissions += 1;
        if let Err(diagnostic) = self.admit_source(&slot, value.term, at, scope) {
            frame.unavailable.insert(formal, ());
            let admission = match slot {
                Slot::Fixed {
                    domain,
                    constraint: Some(_),
                    ..
                } if domain == Domain::only(Category::Value) => rules::AdmissionContext::Value,
                _ => rules::AdmissionContext::General,
            };
            let evidence =
                rules::admission_failure_facet(diagnostic.code, admission).project(&value);
            if captured && rules::captured_admission_rejects(diagnostic.code) {
                frame.set_failure(diagnostic);
                frame.evidence = evidence;
                frame.outcome = Some(RetainedOutcome::Rejected);
                return Ok(());
            }
            return self.retained_candidate_failure(
                frame,
                UseFailure {
                    diagnostic,
                    evidence,
                },
                at,
                scope,
            );
        }
        // Store::admit accepts Slot::Pack without reading an operand facet.
        if slot != Slot::Pack {
            frame.evidence = self.uses.join(frame.evidence, value.kind_evidence);
        }
        if matches!(
            slot,
            Slot::Fixed {
                constraint: Some(_),
                ..
            }
        ) {
            frame.evidence = self.uses.join(frame.evidence, value.type_evidence);
        }
        Ok(())
    }

    pub(super) fn retained_candidate_replay(
        &mut self,
        frame: &mut CandidateFrame,
        index: usize,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<()> {
        if frame.outcome == Some(RetainedOutcome::Hard) {
            return Ok(());
        }
        if frame.outcome.is_some()
            && let Term::PendingValue { syntax, .. } =
                *self.store.term(frame.matching.deferred[index].0)
        {
            let (node, local) = self.syntax_nodes[syntax as usize];
            if !self.retained_expression_available(frame, node, local) {
                return Ok(());
            }
        }
        let previous = frame.take_terminal();
        let boundary = self.substitution.enter_token(frame.context.token);
        let result = self.retained_replay_leaf(frame, index, at, scope, depth);
        self.substitution.leave(boundary);
        frame.restore_terminal(previous);
        result
    }

    /// A failed deduction can leave some candidate parameters unavailable. Validate
    /// later independent siblings without manufacturing errors from those holes.
    pub(super) fn retained_expression_available(
        &self,
        frame: &CandidateFrame,
        expression: &'a Value,
        scope: ScopeId,
    ) -> bool {
        let mut pending = vec![expression];
        while let Some(node) = pending.pop() {
            if matches!(self.core.grammar().rule(node), "name" | "identifier")
                && let Some(name) = crate::cst::first_text(node)
                && let Some(symbol) = self.core.lookup(name, scope)
                && frame.formals.contains_key(&symbol)
                && (frame.unavailable.contains_key(&symbol)
                    || !frame.captures.contains_key(&symbol))
            {
                return false;
            }
            pending.extend(crate::cst::nodes(node));
        }
        true
    }

    fn retained_replay_leaf(
        &mut self,
        frame: &mut CandidateFrame,
        index: usize,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<()> {
        frame.state = CandidateState::ReplayRejected;
        let (pattern, actual, _path) = frame.matching.deferred[index];
        let pattern = self
            .store
            .substitute(pattern, &frame.captures)
            .map_err(|error| self.diagnostic(error, at, scope))?;
        let Term::PendingValue { syntax, .. } = *self.store.term(pattern) else {
            return self.fail(
                "E_INTERNAL",
                "retained scalar replay lost its expression",
                at,
                scope,
            );
        };
        let (node, local) = self.syntax_nodes[syntax as usize];
        let expected_type = self
            .constant_value(actual)
            .map(|value| value.type_identity());
        self.store.counters.retained_replays += 1;
        let expected = match self.constant_use(
            node,
            local,
            frame.environment,
            frame.context,
            expected_type,
            depth + 1,
        ) {
            Ok(argument) => self.uses.get(argument),
            Err(failure) => {
                return self.retained_candidate_failure(frame, failure, at, scope);
            }
        };
        let expected = self.uses.derived(expected);
        self.retained_replay_formed(frame, index, Ok(expected), at, scope, depth)
    }

    pub(super) fn retained_replay_stage(
        &mut self,
        frame: &mut CandidateFrame,
        index: usize,
        result: std::result::Result<UseId, UseFailure>,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<RetainedStage> {
        self.retained_isolated_check(frame, |session, frame| {
            frame.state = CandidateState::ReplayRejected;
            let boundary = session.substitution.enter_token(frame.context.token);
            session.store.counters.retained_replays += 1;
            let result = session.retained_replay_formed(frame, index, result, at, scope, 0);
            session.substitution.leave(boundary);
            result
        })
    }

    pub(super) fn retained_replay_formed(
        &mut self,
        frame: &mut CandidateFrame,
        index: usize,
        result: std::result::Result<UseId, UseFailure>,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<()> {
        let (_, actual, path) = frame.matching.deferred[index];
        let expected = match result {
            Ok(id) => self.uses.get(id),
            Err(e) => return self.retained_candidate_failure(frame, e, at, scope),
        };
        let (node, local) = match self.store.term(frame.matching.deferred[index].0) {
            Term::PendingValue { syntax, .. } | Term::PendingReference { syntax, .. } => {
                self.syntax_nodes[*syntax as usize]
            }
            _ => (at, scope),
        };
        let caller = ProjectionCaller {
            context: frame.context,
            semantic: frame.input_environment,
            site: self.use_site(at, scope),
        };
        let argument = self
            .guard_projected_input(path, caller, depth + 1)
            .map_err(|error| self.diagnostic(error, at, scope))?;
        let evidence = self
            .uses
            .join(expected.evidence, self.uses.get(argument).evidence);
        if self.store.contains_dependent(expected.term) || self.store.contains_dependent(actual) {
            frame.obligations.push(RetainedObligation {
                stage: CandidateState::ReplayRejected,
                source: node as *const Value as usize,
                scope: local,
                environment: frame.environment,
            });
            frame.state = CandidateState::Pending;
            frame.outcome = Some(RetainedOutcome::Pending);
            frame.evidence = evidence;
        } else if !self.store.equivalent(expected.term, actual) {
            frame.outcome = Some(RetainedOutcome::Rejected);
            frame.evidence = evidence;
        } else {
            frame.evidence = self.uses.join(frame.evidence, evidence);
        }
        Ok(())
    }

    pub(super) fn retained_candidate_guard(
        &mut self,
        frame: &mut CandidateFrame,
        expression: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<()> {
        if matches!(
            frame.outcome,
            Some(RetainedOutcome::Rejected | RetainedOutcome::Hard)
        ) {
            return Ok(());
        }
        let previous = frame.take_terminal();
        frame.state = CandidateState::GuardRejected;
        let boundary = self.substitution.enter_token(frame.context.token);
        self.store.counters.retained_guards += 1;
        let result = self.evaluated_condition_use(
            expression,
            scope,
            frame.environment,
            frame.context,
            depth + 1,
        );
        let result = match result {
            Ok((outcome, evidence)) => {
                match outcome {
                    Some(true) => {
                        frame.evidence = self.uses.join(frame.evidence, evidence);
                    }
                    Some(false) => {
                        frame.evidence = evidence;
                        frame.outcome = Some(RetainedOutcome::Rejected);
                    }
                    None => {
                        frame.obligations.push(RetainedObligation {
                            stage: CandidateState::GuardRejected,
                            source: expression as *const Value as usize,
                            scope,
                            environment: frame.environment,
                        });
                        frame.evidence = evidence;
                        frame.state = CandidateState::Pending;
                        frame.outcome = Some(RetainedOutcome::Pending);
                    }
                }
                Ok(())
            }
            Err(failure) => self.retained_candidate_failure(frame, failure, expression, scope),
        };
        self.substitution.leave(boundary);
        frame.restore_terminal(previous);
        result
    }

    fn retained_candidate_failure(
        &mut self,
        frame: &mut CandidateFrame,
        failure: UseFailure,
        at: &'a Value,
        scope: ScopeId,
    ) -> Answer<()> {
        let rejects = rules::permits_rejection(failure.diagnostic.code)
            && self
                .uses
                .contains(failure.evidence, frame.context.token, &mut self.store)
                .map_err(|error| self.diagnostic(error, at, scope))?;
        frame.outcome = Some(if rejects {
            RetainedOutcome::Rejected
        } else {
            RetainedOutcome::Hard
        });
        frame.evidence = failure.evidence;
        frame.set_failure(failure.diagnostic);
        Ok(())
    }

    pub(super) fn retained_candidate_finish(
        &mut self,
        mut frame: CandidateFrame,
        at: &'a Value,
        scope: ScopeId,
        depth: usize,
    ) -> Answer<RetainedCandidate> {
        let outcome = frame.outcome.unwrap_or(RetainedOutcome::Viable);
        if outcome == RetainedOutcome::Viable {
            frame.state = CandidateState::Viable;
        }
        if let Some(failure) = &frame.failure {
            frame.failure_at_callsite =
                failure.cycle_origin.is_none() && failure.source_node == Some(frame.callsite);
        }
        // Body lookup keeps an owned lexical frame, unlike the ownerless prefix
        // layers used while forming defaults. Materialize all captures once here.
        let environment = self.store.owned_environment(
            frame.input_environment,
            frame.candidate,
            frame
                .captures
                .iter()
                .map(|(&symbol, &term)| (symbol, term))
                .collect(),
        );
        let markers = self.guard_proofs.seeds[frame.seed as usize].markers.clone();
        self.store.counters.retained_markers += markers.len() as u64;
        self.store.counters.retained_bindings += frame.defaults.len() as u64;
        let mut visited = map();
        let cause = self
            .abstract_guard_proof(frame.evidence, &markers, &mut visited, depth + 1)
            .map_err(|error| self.diagnostic(error, at, scope))?;
        let cause = self.guard_proofs.join(
            cause,
            frame
                .canonical_cause
                .unwrap_or(self.guard_proofs.closed_recipe()),
        );
        let mut defaults = Vec::with_capacity(frame.defaults.len());
        for (symbol, argument) in frame.defaults {
            let value = self.uses.get(argument);
            let mut facets = [cause; 6];
            for (slot, facet) in facets.iter_mut().zip(rules::ALL_FACETS) {
                *slot = self
                    .abstract_guard_proof(facet.project(&value), &markers, &mut visited, depth + 1)
                    .map_err(|error| self.diagnostic(error, at, scope))?;
            }
            defaults.push(RetainedBinding {
                symbol,
                term: value.term,
                facets,
            });
        }
        if frame.failure_at_callsite {
            if let Some(diagnostic) = &mut frame.failure {
                diagnostic.file.clear();
                diagnostic.line = 0;
                diagnostic.column = 0;
                diagnostic.source_node = None;
            }
        }
        let mut supports = Vec::with_capacity(frame.supports.len());
        for observation in frame.supports {
            let cause = self
                .abstract_guard_proof(observation.evidence, &markers, &mut visited, depth + 1)
                .map_err(|error| self.diagnostic(error, at, scope))?;
            let cause = self.guard_proofs.join(
                cause,
                observation
                    .canonical_cause
                    .unwrap_or(self.guard_proofs.closed_recipe()),
            );
            supports.push(observation.retain(cause));
        }
        self.sync_retained_set_metrics();
        Ok(RetainedCandidate {
            execution_complete: frame.execution_complete,
            candidate: frame.candidate,
            environment,
            captures: frame.captures,
            matching: frame.matching,
            state: frame.state,
            outcome,
            failure: frame.failure,
            failure_at_callsite: frame.failure_at_callsite,
            contextual_failure: frame.contextual_failure,
            cause,
            defaults,
            obligations: frame.obligations,
            supports,
        })
    }
}
