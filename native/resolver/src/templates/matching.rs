//! First-order deduction and sequence subsumption (D4). Matching is transactional:
//! a failed candidate owns and discards its captures, including repeated pack tails.
//!
//! Ordering is the documented R1 exception: O(m²) subsumption queries for the m
//! candidates which match one application. Registration hashes alpha-normalized
//! patterns instead of comparing every declaration with every prior declaration.

use super::guard_projection::InputPath;
use super::guard_proofs::Facet;
use super::model::*;
use crate::declarations::model::SymbolId;
use crate::intern::{Interner, Map, map};

pub type Captures = Map<SymbolId, TermId>;

pub struct Deduction {
    pub captures: Captures,
    /// Non-deduced member paths, replayed only after captures are complete.
    pub checks: Vec<(TermId, TermId)>,
}

#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub id: u32,
    pub pattern: TermId,
}

#[derive(Debug)]
pub enum Selection {
    None,
    Unique { candidate: u32, captures: Captures },
    Ambiguous(Vec<u32>),
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Shape {
    Atom(TermId),
    Variable(u32, Domain),
    FamilyVariable(u32, u32),
    PackVariable(u32),
    Application(u32, Vec<u32>, Category),
    Member(u32, String),
    Surface(u32),
    Reference(u32),
    Pack(Vec<u32>),
    Sequence(Vec<u32>, Option<u32>),
}

/// Position- and formal-name-independent, preserving repeated-variable identity.
/// Nodes refer to earlier nodes by integer ID; hashing never recurses into a DAG.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct PatternKey(Vec<Shape>);

#[derive(Default)]
pub struct Registry {
    candidates: Vec<Candidate>,
    patterns: Map<(PatternKey, Vec<(usize, String)>), u32>,
}

impl Registry {
    /// A duplicate returns the first candidate's ID for a positioned related note.
    pub fn register(&mut self, store: &mut Store, candidate: Candidate) -> Result<Option<u32>> {
        self.register_guarded(store, candidate, Vec::new())
    }

    pub fn register_guarded(
        &mut self,
        store: &mut Store,
        candidate: Candidate,
        guard: Vec<(usize, String)>,
    ) -> Result<Option<u32>> {
        let key = store.pattern_key(candidate.pattern)?;
        Ok(self.register_normalized(candidate, key, guard))
    }

    pub(super) fn register_normalized(
        &mut self,
        candidate: Candidate,
        key: PatternKey,
        guard: Vec<(usize, String)>,
    ) -> Option<u32> {
        if let Some(&first) = self.patterns.get(&(key.clone(), guard.clone())) {
            return Some(first);
        }
        self.patterns.insert((key, guard), candidate.id);
        self.candidates.push(candidate);
        None
    }

    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Exact,
    Deduction,
    Ordering,
}

/// A caller-independent record produced by the semantic deduction itself.
#[derive(Clone, Debug)]
pub(super) struct MatchRecord {
    pub captures: Vec<(SymbolId, u32)>,
    pub causes: Vec<(u32, Facet)>,
    pub matched: bool,
    pub replay: bool,
    pub reason: Option<MatchReason>,
    /// Deferred checks retain their input sites for the later replay slice.
    pub deferred: Vec<(TermId, TermId, u32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MatchReason {
    Kind,
    Shape,
    Value,
    FamilySignature,
    RepeatedCapture,
}

struct MatchRecorder<'a> {
    paths: &'a mut Interner<InputPath>,
    roots: &'a [SymbolId],
    captures: Map<SymbolId, u32>,
    record: MatchRecord,
}

struct MatchState<'a> {
    captures: Captures,
    checks: Vec<(TermId, TermId)>,
    mode: Mode,
    matched: Map<(TermId, TermId), Option<u32>>,
    recorder: Option<MatchRecorder<'a>>,
}

impl<'a> MatchState<'a> {
    fn new(mode: Mode) -> Self {
        Self {
            captures: map(),
            checks: Vec::new(),
            mode,
            matched: map(),
            recorder: None,
        }
    }

    fn path(&mut self, parent: Option<u32>, step: impl FnOnce(u32) -> InputPath) -> Option<u32> {
        let recorder = self.recorder.as_mut()?;
        Some(recorder.paths.intern(step(parent?)).0)
    }

    fn element_path(
        &mut self,
        parent: Option<u32>,
        index: usize,
        application: bool,
    ) -> Option<u32> {
        let recorder = self.recorder.as_mut()?;
        let step = match parent {
            Some(parent) if application => InputPath::Argument(parent, index),
            Some(parent) => InputPath::Element(parent, index),
            None => InputPath::Root(*recorder.roots.get(index)?),
        };
        Some(recorder.paths.intern(step).0)
    }

    fn proof(
        &mut self,
        success: bool,
        reason: MatchReason,
        causes: &[(Option<u32>, Facet)],
    ) -> bool {
        if let Some(recorder) = &mut self.recorder {
            if !success {
                recorder.record.causes.clear();
                recorder.record.reason = Some(reason);
            }
            recorder.record.causes.extend(
                causes
                    .iter()
                    .filter_map(|&(path, facet)| path.map(|path| (path, facet))),
            );
        }
        success
    }
}

impl Store {
    pub fn match_pattern(&mut self, pattern: TermId, actual: TermId) -> Result<Option<Captures>> {
        let mut state = MatchState::new(Mode::Exact);
        if self.match_at(pattern, actual, &mut state, None, 0)? {
            Ok(Some(state.captures))
        } else {
            Ok(None)
        }
    }

    pub fn deduce(&mut self, pattern: TermId, actual: TermId) -> Result<Option<Deduction>> {
        let mut state = MatchState::new(Mode::Deduction);
        if self.match_at(pattern, actual, &mut state, None, 0)? {
            Ok(Some(Deduction {
                captures: state.captures,
                checks: state.checks,
            }))
        } else {
            Ok(None)
        }
    }

    /// The root pack is the primary signature's fixed list of formal slots. A pack
    /// formal occupies one slot, whose shape is addressed through its Root path.
    pub(super) fn deduce_recorded(
        &mut self,
        pattern: TermId,
        actual: TermId,
        roots: &[SymbolId],
        paths: &mut Interner<InputPath>,
    ) -> std::result::Result<(Option<Deduction>, MatchRecord), (Failure, MatchRecord)> {
        let mut state = MatchState::new(Mode::Deduction);
        state.recorder = Some(MatchRecorder {
            paths,
            roots,
            captures: map(),
            record: MatchRecord {
                captures: Vec::new(),
                causes: Vec::new(),
                matched: false,
                replay: false,
                reason: None,
                deferred: Vec::new(),
            },
        });
        let matched = self.match_at(pattern, actual, &mut state, None, 0);
        let recorder = state
            .recorder
            .take()
            .expect("recorded deduction owns its recorder");
        let mut record = recorder.record;
        let matched = match matched {
            Ok(matched) => matched,
            Err(failure) => {
                // A resource or unsupported failure is hard, not a pattern rejection.
                // Earlier successful checks cannot supply a dependence for that failure.
                record.causes.clear();
                record.reason = None;
                return Err((failure, record));
            }
        };
        record.matched = matched;
        record.captures = recorder.captures.into_iter().collect();
        record.captures.sort_unstable_by_key(|&(symbol, _)| symbol);
        let deduction = if matched {
            Some(Deduction {
                captures: state.captures,
                checks: state.checks,
            })
        } else {
            // Failed captures cannot become selected bindings. The decisive cause
            // may still refer to a prior capture site (repeated-variable equality).
            record.captures.clear();
            None
        };
        Ok((deduction, record))
    }

    pub fn subsumes(&mut self, general: TermId, specific: TermId) -> Result<bool> {
        self.match_at(
            general,
            specific,
            &mut MatchState::new(Mode::Ordering),
            None,
            0,
        )
    }

    fn capture(
        &self,
        state: &mut MatchState<'_>,
        symbol: SymbolId,
        value: TermId,
        path: Option<u32>,
    ) -> bool {
        if let Some(&previous) = state.captures.get(&symbol) {
            let prior = state
                .recorder
                .as_ref()
                .and_then(|r| r.captures.get(&symbol))
                .copied();
            return state.proof(
                self.equivalent(previous, value),
                MatchReason::RepeatedCapture,
                &[(prior, Facet::Value), (path, Facet::Value)],
            );
        }
        state.captures.insert(symbol, value);
        if let (Some(recorder), Some(path)) = (&mut state.recorder, path) {
            recorder.captures.insert(symbol, path);
        }
        true
    }

    fn match_at(
        &mut self,
        pattern: TermId,
        actual: TermId,
        state: &mut MatchState<'_>,
        path: Option<u32>,
        depth: usize,
    ) -> Result<bool> {
        self.frame(depth)?;
        self.counters.pattern_steps += 1;
        if let Some(&prior) = state.matched.get(&(pattern, actual)) {
            // The first traversal's captures still exist. Repeating its semantic
            // pair requires equal actuals, rather than another walk of the DAG.
            return Ok(state.proof(
                true,
                MatchReason::Value,
                &[(prior, Facet::Value), (path, Facet::Value)],
            ));
        }
        let p = self.term(pattern).clone();
        let a = self.term(actual).clone();
        let result = match (p, a) {
            (Term::Surface(left), Term::Surface(right)) => {
                let child = state.path(path, InputPath::Surface);
                self.match_at(left, right, state, child, depth + 1)
            }
            (
                Term::Member { .. }
                | Term::PendingValue { .. }
                | Term::PendingPackIndex { .. }
                | Term::PendingReference { .. },
                _,
            ) if matches!(state.mode, Mode::Deduction) => {
                state.checks.push((pattern, actual));
                if let Some(recorder) = &mut state.recorder {
                    recorder.record.replay = true;
                    if let Some(path) = path {
                        recorder.record.deferred.push((pattern, actual, path));
                    }
                }
                Ok(true)
            }
            (Term::Variable { symbol, domain }, _) => {
                let accepts = match self.category(actual) {
                    Some(category) => domain.accepts(category),
                    None => match self.term(actual) {
                        Term::Variable { domain: other, .. } => domain.includes(*other),
                        Term::Member { .. } => matches!(state.mode, Mode::Ordering),
                        _ => false,
                    },
                };
                if !accepts || domain != Domain::ANY {
                    state.proof(accepts, MatchReason::Kind, &[(path, Facet::Kind)]);
                }
                Ok(accepts && self.capture(state, symbol, actual, path))
            }
            (Term::FamilyVariable { symbol, signature }, _) => {
                let other = match self.term(actual) {
                    Term::Family { signature, .. }
                    | Term::FamilyView { signature, .. }
                    | Term::FamilyVariable { signature, .. } => Some(*signature),
                    _ => None,
                };
                let Some(other) = other else {
                    return Ok(state.proof(false, MatchReason::Kind, &[(path, Facet::Kind)]));
                };
                match self.satisfies(other, signature) {
                    Ok(()) => {
                        state.proof(
                            true,
                            MatchReason::FamilySignature,
                            &[(path, Facet::Kind), (path, Facet::Type)],
                        );
                        Ok(self.capture(state, symbol, actual, path))
                    }
                    Err(error) if super::rules::family_signature_non_match(error.code) => Ok(
                        state.proof(false, MatchReason::FamilySignature, &[(path, Facet::Type)])
                    ),
                    Err(error) => Err(error),
                }
            }
            (
                Term::DependentPack(symbol),
                Term::Pack(_) | Term::Sequence { .. } | Term::DependentPack(_),
            ) => Ok(self.capture(state, symbol, actual, path)),
            (Term::Alias { .. }, _) => {
                self.match_at(self.unalias(pattern), actual, state, path, depth + 1)
            }
            (_, Term::Alias { .. }) => {
                self.match_at(pattern, self.unalias(actual), state, path, depth + 1)
            }
            (
                Term::PendingReference { template: left, .. },
                Term::PendingReference {
                    template: right, ..
                },
            ) => self.match_at(left, right, state, path, depth + 1),
            (
                Term::Declared {
                    reference,
                    target,
                    transparent,
                },
                _,
            ) => self.match_at(
                if transparent { target } else { reference },
                actual,
                state,
                path,
                depth + 1,
            ),
            (
                _,
                Term::Declared {
                    reference,
                    target,
                    transparent,
                },
            ) => {
                let child = state.path(
                    path,
                    if transparent {
                        InputPath::Target
                    } else {
                        InputPath::Reference
                    },
                );
                self.match_at(
                    pattern,
                    if transparent { target } else { reference },
                    state,
                    child,
                    depth + 1,
                )
            }
            (Term::Sequence { fixed, tail }, Term::Pack(elements)) => {
                self.match_sequence(fixed, tail, elements, None, state, path, depth + 1)
            }
            (
                Term::Sequence { fixed, tail },
                Term::Sequence {
                    fixed: elements,
                    tail: other_tail,
                },
            ) => self.match_sequence(fixed, tail, elements, other_tail, state, path, depth + 1),
            (Term::Pack(left), Term::Pack(right)) => {
                self.match_elements(left, right, state, path, false, depth + 1)
            }
            (
                Term::Application {
                    family: pf,
                    arguments: pa,
                    category: pc,
                },
                Term::Application {
                    family: af,
                    arguments: aa,
                    category: ac,
                },
            ) => {
                if pc != ac {
                    return Ok(state.proof(false, MatchReason::Kind, &[(path, Facet::Kind)]));
                }
                let family = state.path(path, InputPath::Family);
                if !self.match_at(pf, af, state, family, depth + 1)? {
                    return Ok(false);
                }
                if self.len(pa) != self.len(aa) {
                    return Ok(state.proof(false, MatchReason::Shape, &[(family, Facet::Type)]));
                }
                self.match_elements(pa, aa, state, path, true, depth + 1)
            }
            (
                Term::Member {
                    receiver: pr,
                    name: pn,
                },
                Term::Member {
                    receiver: ar,
                    name: an,
                },
            ) => {
                // P0-1 rule 2: X.Item and Y.Item are equal under alpha unification.
                if pn != an {
                    return Ok(state.proof(false, MatchReason::Value, &[(path, Facet::Value)]));
                }
                self.match_at(pr, ar, state, path, depth + 1)
            }
            _ => {
                let facet = if state.recorder.is_some()
                    && self.category(pattern) != self.category(actual)
                {
                    Facet::Kind
                } else {
                    Facet::Value
                };
                let reason = if facet == Facet::Kind {
                    MatchReason::Kind
                } else {
                    MatchReason::Value
                };
                Ok(state.proof(pattern == actual, reason, &[(path, facet)]))
            }
        }?;
        if result {
            state.matched.insert((pattern, actual), path);
        }
        Ok(result)
    }

    fn match_elements(
        &mut self,
        left: PackId,
        right: PackId,
        state: &mut MatchState<'_>,
        path: Option<u32>,
        application: bool,
        depth: usize,
    ) -> Result<bool> {
        let same_length = self.len(left) == self.len(right);
        if !application {
            state.proof(same_length, MatchReason::Shape, &[(path, Facet::Shape)]);
        }
        if !same_length {
            return Ok(false);
        }
        for i in 0..self.len(left) {
            let child = state.element_path(path, i, application);
            if !self.match_at(
                self.element(left, i).unwrap(),
                self.element(right, i).unwrap(),
                state,
                child,
                depth,
            )? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn match_sequence(
        &mut self,
        fixed: PackId,
        tail: Option<TermId>,
        elements: PackId,
        other_tail: Option<TermId>,
        state: &mut MatchState<'_>,
        path: Option<u32>,
        depth: usize,
    ) -> Result<bool> {
        self.frame(depth)?;
        let (k, n) = (self.len(fixed), self.len(elements));
        let accepts = k <= n && (tail.is_some() || (k == n && other_tail.is_none()));
        if k != 0 || tail.is_none() {
            state.proof(accepts, MatchReason::Shape, &[(path, Facet::Shape)]);
        }
        if !accepts {
            return Ok(false);
        }
        for i in 0..k {
            let child = state.element_path(path, i, false);
            if !self.match_at(
                self.element(fixed, i).unwrap(),
                self.element(elements, i).unwrap(),
                state,
                child,
                depth,
            )? {
                return Ok(false);
            }
        }
        if let Some(tail) = tail {
            let rest = self.slice(elements, k, n);
            let remaining = if other_tail.is_some() {
                self.intern(Term::Sequence {
                    fixed: rest,
                    tail: other_tail,
                })
            } else {
                self.intern(Term::Pack(rest))
            };
            let child = state.path(path, |path| InputPath::Slice(path, k, n));
            return self.match_at(tail, remaining, state, child, depth);
        }
        Ok(true)
    }

    pub fn select(&mut self, candidates: &[Candidate], actual: TermId) -> Result<Selection> {
        let mut matched = Vec::new();
        for candidate in candidates {
            if let Some(captures) = self.match_pattern(candidate.pattern, actual)? {
                matched.push((*candidate, captures));
            }
        }
        self.rank(matched)
    }

    /// Rank only candidates whose deduction, non-deduced replay and admission have
    /// already succeeded. Candidate checking must not be rerun during ordering.
    pub fn rank(&mut self, matched: Vec<(Candidate, Captures)>) -> Result<Selection> {
        // Both directions are evaluated once per unordered matching pair. Compute
        // the complete dominance relation: declaration order cannot affect it.
        let mut dominated = vec![false; matched.len()];
        for i in 0..matched.len() {
            for j in i + 1..matched.len() {
                self.counters.ordering_pairs += 1;
                let left = self.subsumes(matched[i].0.pattern, matched[j].0.pattern)?;
                let right = self.subsumes(matched[j].0.pattern, matched[i].0.pattern)?;
                if left && !right {
                    dominated[i] = true;
                }
                if right && !left {
                    dominated[j] = true;
                }
            }
        }
        let mut winners = matched
            .into_iter()
            .enumerate()
            .filter_map(|(i, item)| if dominated[i] { None } else { Some(item) });
        let Some((first, captures)) = winners.next() else {
            return Ok(Selection::None);
        };
        let Some((second, _)) = winners.next() else {
            return Ok(Selection::Unique {
                candidate: first.id,
                captures,
            });
        };
        let mut ids = vec![first.id, second.id];
        ids.extend(winners.map(|(candidate, _)| candidate.id));
        Ok(Selection::Ambiguous(ids))
    }

    pub fn substitute(&mut self, term: TermId, bindings: &Captures) -> Result<TermId> {
        self.substitute_overlay(term, bindings, &map())
    }

    pub(super) fn substitute_overlay(
        &mut self,
        term: TermId,
        overlay: &Captures,
        base: &Captures,
    ) -> Result<TermId> {
        self.substitute_at(term, overlay, base, &mut map(), 0)
    }

    fn substitute_at(
        &mut self,
        term: TermId,
        overlay: &Captures,
        base: &Captures,
        memo: &mut Map<TermId, TermId>,
        depth: usize,
    ) -> Result<TermId> {
        if let Some(&result) = memo.get(&term) {
            return Ok(result);
        }
        self.frame(depth)?;
        let result = match self.term(term).clone() {
            Term::PendingReference {
                syntax,
                steps,
                template,
            } => {
                let template = self.substitute_at(template, overlay, base, memo, depth + 1)?;
                self.intern(Term::PendingReference {
                    syntax,
                    steps,
                    template,
                })
            }
            Term::Alias { reference, target } => {
                let reference = self.substitute_at(reference, overlay, base, memo, depth + 1)?;
                let target = self.substitute_at(target, overlay, base, memo, depth + 1)?;
                self.intern(Term::Alias { reference, target })
            }
            Term::Declared {
                reference,
                target,
                transparent,
            } => {
                let reference = self.substitute_at(reference, overlay, base, memo, depth + 1)?;
                let target = self.substitute_at(target, overlay, base, memo, depth + 1)?;
                self.intern(Term::Declared {
                    reference,
                    target,
                    transparent,
                })
            }
            Term::ContextualField { referent, owner } => {
                let referent = self.substitute_at(referent, overlay, base, memo, depth + 1)?;
                let owner = self.substitute_at(owner, overlay, base, memo, depth + 1)?;
                self.intern(Term::ContextualField { referent, owner })
            }
            Term::IdentityRole { owner } => {
                let owner = self.substitute_at(owner, overlay, base, memo, depth + 1)?;
                self.intern(Term::IdentityRole { owner })
            }
            Term::Surface(inner) => {
                let inner = self.substitute_at(inner, overlay, base, memo, depth + 1)?;
                self.intern(Term::Surface(inner))
            }
            Term::Variable { symbol, .. }
            | Term::FamilyVariable { symbol, .. }
            | Term::DependentPack(symbol) => overlay
                .get(&symbol)
                .or_else(|| base.get(&symbol))
                .copied()
                .unwrap_or(term),
            Term::Member { receiver, name } => {
                let receiver = self.substitute_at(receiver, overlay, base, memo, depth + 1)?;
                self.intern(Term::Member { receiver, name })
            }
            Term::Application {
                family,
                arguments,
                category,
            } => {
                let family = self.substitute_at(family, overlay, base, memo, depth + 1)?;
                let arguments =
                    self.substitute_elements(arguments, overlay, base, memo, depth + 1)?;
                self.intern(Term::Application {
                    family,
                    arguments,
                    category,
                })
            }
            Term::Sequence { fixed, tail } => {
                let fixed = self.substitute_elements(fixed, overlay, base, memo, depth + 1)?;
                if let Some(tail) = tail {
                    let tail = self.substitute_at(tail, overlay, base, memo, depth + 1)?;
                    match self.term(tail).clone() {
                        Term::Pack(rest) => {
                            if self.len(fixed) == 0 {
                                let result = self.intern(Term::Pack(rest));
                                memo.insert(term, result);
                                return Ok(result);
                            }
                            let all = self
                                .elements(fixed)
                                .chain(self.elements(rest))
                                .collect::<Vec<_>>();
                            let pack = self.pack(all);
                            self.intern(Term::Pack(pack))
                        }
                        _ => self.intern(Term::Sequence {
                            fixed,
                            tail: Some(tail),
                        }),
                    }
                } else {
                    self.intern(Term::Pack(fixed))
                }
            }
            Term::Pack(elements) => {
                let elements =
                    self.substitute_elements(elements, overlay, base, memo, depth + 1)?;
                self.intern(Term::Pack(elements))
            }
            _ => term,
        };
        memo.insert(term, result);
        Ok(result)
    }

    fn substitute_elements(
        &mut self,
        elements: PackId,
        overlay: &Captures,
        base: &Captures,
        memo: &mut Map<TermId, TermId>,
        depth: usize,
    ) -> Result<PackId> {
        let mut result = Vec::with_capacity(self.len(elements));
        for i in 0..self.len(elements) {
            result.push(self.substitute_at(
                self.element(elements, i).unwrap(),
                overlay,
                base,
                memo,
                depth,
            )?);
        }
        Ok(self.pack(result))
    }

    pub fn pattern_key(&mut self, pattern: TermId) -> Result<PatternKey> {
        Ok(self.pattern_key_with_variables(pattern)?.0)
    }

    pub(super) fn pattern_key_with_variables(
        &mut self,
        pattern: TermId,
    ) -> Result<(PatternKey, Map<SymbolId, u32>)> {
        let mut shapes = Vec::new();
        let mut variables = map();
        self.normalize(pattern, &mut variables, &mut map(), &mut shapes, 0)?;
        Ok((PatternKey(shapes), variables))
    }

    fn normalize(
        &mut self,
        term: TermId,
        variables: &mut Map<SymbolId, u32>,
        memo: &mut Map<TermId, u32>,
        shapes: &mut Vec<Shape>,
        depth: usize,
    ) -> Result<u32> {
        if let Some(&id) = memo.get(&term) {
            return Ok(id);
        }
        self.frame(depth)?;
        self.counters.normalization_steps += 1;
        if matches!(self.term(term), Term::Alias { .. }) {
            let id = self.normalize(self.unalias(term), variables, memo, shapes, depth + 1)?;
            memo.insert(term, id);
            return Ok(id);
        }
        if let Term::Declared {
            reference,
            target,
            transparent,
        } = *self.term(term)
        {
            let id = self.normalize(
                if transparent { target } else { reference },
                variables,
                memo,
                shapes,
                depth + 1,
            )?;
            memo.insert(term, id);
            return Ok(id);
        }
        let shape = match self.term(term).clone() {
            Term::PendingReference { template, .. } => {
                Shape::Reference(self.normalize(template, variables, memo, shapes, depth + 1)?)
            }
            Term::Surface(inner) => {
                Shape::Surface(self.normalize(inner, variables, memo, shapes, depth + 1)?)
            }
            Term::Variable { symbol, domain } => {
                let next = variables.len() as u32;
                Shape::Variable(*variables.entry(symbol).or_insert(next), domain)
            }
            Term::FamilyVariable { symbol, signature } => {
                let next = variables.len() as u32;
                Shape::FamilyVariable(
                    *variables.entry(symbol).or_insert(next),
                    self.signature_shapes[signature.0 as usize],
                )
            }
            Term::DependentPack(symbol) => {
                let next = variables.len() as u32;
                Shape::PackVariable(*variables.entry(symbol).or_insert(next))
            }
            Term::Application {
                family,
                arguments,
                category,
            } => {
                let family = self.normalize(family, variables, memo, shapes, depth + 1)?;
                let arguments =
                    self.normalize_elements(arguments, variables, memo, shapes, depth + 1)?;
                Shape::Application(family, arguments, category)
            }
            Term::Member { receiver, name } => Shape::Member(
                self.normalize(receiver, variables, memo, shapes, depth + 1)?,
                name,
            ),
            Term::Pack(elements) => Shape::Pack(self.normalize_elements(
                elements,
                variables,
                memo,
                shapes,
                depth + 1,
            )?),
            Term::Sequence { fixed, tail } => {
                let fixed = self.normalize_elements(fixed, variables, memo, shapes, depth + 1)?;
                let tail = tail
                    .map(|tail| self.normalize(tail, variables, memo, shapes, depth + 1))
                    .transpose()?;
                Shape::Sequence(fixed, tail)
            }
            _ => Shape::Atom(term),
        };
        let id = shapes.len() as u32;
        shapes.push(shape);
        memo.insert(term, id);
        Ok(id)
    }

    fn normalize_elements(
        &mut self,
        elements: PackId,
        variables: &mut Map<SymbolId, u32>,
        memo: &mut Map<TermId, u32>,
        shapes: &mut Vec<Shape>,
        depth: usize,
    ) -> Result<Vec<u32>> {
        let mut result = Vec::with_capacity(self.len(elements));
        for i in 0..self.len(elements) {
            result.push(self.normalize(
                self.element(elements, i).unwrap(),
                variables,
                memo,
                shapes,
                depth,
            )?);
        }
        Ok(result)
    }
}

#[test]
fn recorded_failure_keeps_only_the_decisive_input_property() {
    use crate::declarations::model::Id;
    let mut store = Store::new(128).unwrap();
    let root_a = SymbolId::from_index(10);
    let root_b = SymbolId::from_index(11);
    let a = store.intern(Term::Variable {
        symbol: SymbolId::from_index(0),
        domain: Domain::only(Category::Type),
    });
    let b = store.intern(Term::Variable {
        symbol: SymbolId::from_index(1),
        domain: Domain::only(Category::Module),
    });
    let integer = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(100),
        category: Category::Type,
    });
    let pattern_pack = store.pack([a, b]);
    let actual_pack = store.pack([integer, integer]);
    let pattern = store.intern(Term::Pack(pattern_pack));
    let actual = store.intern(Term::Pack(actual_pack));
    let mut paths = Interner::default();
    let before = store.counters.pattern_steps;
    assert!(store.deduce(pattern, actual).unwrap().is_none());
    let ordinary_steps = store.counters.pattern_steps - before;
    let before = store.counters.pattern_steps;
    let (deduction, record) = store
        .deduce_recorded(pattern, actual, &[root_a, root_b], &mut paths)
        .unwrap();
    assert!(deduction.is_none());
    assert!(!record.matched);
    assert!(record.captures.is_empty());
    assert_eq!(record.reason, Some(MatchReason::Kind));
    assert_eq!(record.causes.len(), 1);
    let (path, facet) = record.causes[0];
    assert_eq!(facet, Facet::Kind);
    assert!(matches!(paths.get(path), InputPath::Root(symbol) if *symbol == root_b));
    assert_eq!(store.counters.pattern_steps - before, ordinary_steps);
}

#[test]
fn recorded_repeated_capture_failure_retains_both_occurrence_sites() {
    use crate::declarations::model::Id;
    let mut store = Store::new(128).unwrap();
    let roots = [SymbolId::from_index(10), SymbolId::from_index(11)];
    let variable = store.intern(Term::Variable {
        symbol: SymbolId::from_index(0),
        domain: Domain::ANY,
    });
    let integer = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(100),
        category: Category::Type,
    });
    let text = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(101),
        category: Category::Type,
    });
    let pattern_pack = store.pack([variable, variable]);
    let actual_pack = store.pack([integer, text]);
    let pattern = store.intern(Term::Pack(pattern_pack));
    let actual = store.intern(Term::Pack(actual_pack));
    let mut paths = Interner::default();
    let (deduction, record) = store
        .deduce_recorded(pattern, actual, &roots, &mut paths)
        .unwrap();
    assert!(deduction.is_none());
    assert_eq!(record.reason, Some(MatchReason::RepeatedCapture));
    assert_eq!(record.causes.len(), 2);
    for (index, &(path, facet)) in record.causes.iter().enumerate() {
        assert_eq!(facet, Facet::Value);
        assert!(matches!(paths.get(path), InputPath::Root(symbol) if *symbol == roots[index]));
    }
}

#[test]
fn recorded_sequence_tail_is_shared_and_deferred_checks_keep_their_site() {
    use crate::declarations::model::Id;
    let mut store = Store::new(128).unwrap();
    let root = SymbolId::from_index(10);
    let head_symbol = SymbolId::from_index(0);
    let tail_symbol = SymbolId::from_index(1);
    let head = store.intern(Term::Variable {
        symbol: head_symbol,
        domain: Domain::ANY,
    });
    let tail = store.intern(Term::DependentPack(tail_symbol));
    let integer = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(100),
        category: Category::Type,
    });
    let fixed = store.pack([head]);
    let sequence = store.intern(Term::Sequence {
        fixed,
        tail: Some(tail),
    });
    let values = store.pack([integer, integer, integer]);
    let value_pack = store.intern(Term::Pack(values));
    let pattern_pack = store.pack([sequence]);
    let actual_pack = store.pack([value_pack]);
    let pattern = store.intern(Term::Pack(pattern_pack));
    let actual = store.intern(Term::Pack(actual_pack));
    let mut paths = Interner::default();
    let (deduction, record) = store
        .deduce_recorded(pattern, actual, &[root], &mut paths)
        .unwrap();
    let deduction = deduction.unwrap();
    let expected_tail = store.slice(values, 1, 3);
    assert!(
        matches!(store.term(deduction.captures[&tail_symbol]), Term::Pack(pack) if *pack == expected_tail)
    );
    let tail_path = record
        .captures
        .iter()
        .find(|(symbol, _)| *symbol == tail_symbol)
        .unwrap()
        .1;
    assert!(matches!(paths.get(tail_path), InputPath::Slice(_, 1, 3)));
    let member = store.intern(Term::Member {
        receiver: head,
        name: "Item".into(),
    });
    let deferred_pack = store.pack([member]);
    let deferred = store.intern(Term::Pack(deferred_pack));
    let (deduction, record) = store
        .deduce_recorded(deferred, actual, &[root], &mut paths)
        .unwrap();
    assert_eq!(deduction.unwrap().checks, [(member, value_pack)]);
    assert!(record.replay);
    assert_eq!(record.deferred.len(), 1);
    assert!(matches!(paths.get(record.deferred[0].2), InputPath::Root(symbol) if *symbol == root));
}

#[test]
fn recorded_shared_pairs_keep_one_semantic_walk_and_linear_record_growth() {
    use crate::declarations::model::Id;
    fn measured(n: usize) -> (u64, usize, usize) {
        let mut store = Store::new(128).unwrap();
        let variable = store.intern(Term::Variable {
            symbol: SymbolId::from_index(0),
            domain: Domain::ANY,
        });
        let integer = store.intern(Term::Nominal {
            symbol: SymbolId::from_index(1),
            category: Category::Type,
        });
        let patterns = store.pack(vec![variable; n]);
        let actuals = store.pack(vec![integer; n]);
        let pattern = store.intern(Term::Pack(patterns));
        let actual = store.intern(Term::Pack(actuals));
        let roots = (0..n)
            .map(|i| SymbolId::from_index(100 + i))
            .collect::<Vec<_>>();
        let before = store.counters.pattern_steps;
        let plain = store.deduce(pattern, actual).unwrap().unwrap();
        let plain_steps = store.counters.pattern_steps - before;
        let before = store.counters.pattern_steps;
        let mut paths = Interner::default();
        let (deduction, record) = store
            .deduce_recorded(pattern, actual, &roots, &mut paths)
            .unwrap();
        assert_eq!(deduction.unwrap().captures, plain.captures);
        let steps = store.counters.pattern_steps - before;
        assert_eq!(
            steps, plain_steps,
            "recording must not repeat semantic matching"
        );
        assert_eq!(record.captures.len(), 1);
        assert_eq!(record.causes.len(), 2 * (n - 1));
        (steps, paths.len(), record.causes.len())
    }
    let small = measured(64);
    let large = measured(256);
    assert!(large.0 as f64 <= 4.5 * small.0 as f64);
    assert!(large.1 as f64 <= 4.5 * small.1 as f64);
    assert!(large.2 as f64 <= 4.5 * small.2 as f64);
}

#[test]
fn recorded_hard_failure_is_retained_without_a_rejection_cause() {
    use crate::declarations::model::Id;
    let mut store = Store::new(1).unwrap();
    let value = store.intern(Term::Nominal {
        symbol: SymbolId::from_index(0),
        category: Category::Type,
    });
    let elements = store.pack([value]);
    let packed = store.intern(Term::Pack(elements));
    let mut paths = Interner::default();
    let Err((failure, record)) =
        store.deduce_recorded(packed, packed, &[SymbolId::from_index(1)], &mut paths)
    else {
        panic!("depth limit must remain a hard failure");
    };
    assert_eq!(failure.code, "E_ALIAS_LIMIT");
    assert!(!record.matched);
    assert!(record.causes.is_empty());
    assert!(record.captures.is_empty());
    assert_eq!(record.reason, None);
}
