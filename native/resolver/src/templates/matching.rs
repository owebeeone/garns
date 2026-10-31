//! First-order deduction and sequence subsumption (D4). Matching is transactional:
//! a failed candidate owns and discards its captures, including repeated pack tails.
//!
//! Ordering is the documented R1 exception: O(m²) subsumption queries for the m
//! candidates which match one application. Registration hashes alpha-normalized
//! patterns instead of comparing every declaration with every prior declaration.

use super::model::*;
use crate::declarations::model::SymbolId;
use crate::intern::{Map, map};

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

struct MatchState {
    captures: Captures,
    checks: Vec<(TermId, TermId)>,
    mode: Mode,
    matched: Map<(TermId, TermId), ()>,
}

impl MatchState {
    fn new(mode: Mode) -> Self {
        Self {
            captures: map(),
            checks: Vec::new(),
            mode,
            matched: map(),
        }
    }
}

impl Store {
    pub fn match_pattern(&mut self, pattern: TermId, actual: TermId) -> Result<Option<Captures>> {
        let mut state = MatchState::new(Mode::Exact);
        if self.match_at(pattern, actual, &mut state, 0)? {
            Ok(Some(state.captures))
        } else {
            Ok(None)
        }
    }

    pub fn deduce(&mut self, pattern: TermId, actual: TermId) -> Result<Option<Deduction>> {
        let mut state = MatchState::new(Mode::Deduction);
        if self.match_at(pattern, actual, &mut state, 0)? {
            Ok(Some(Deduction {
                captures: state.captures,
                checks: state.checks,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn subsumes(&mut self, general: TermId, specific: TermId) -> Result<bool> {
        self.match_at(general, specific, &mut MatchState::new(Mode::Ordering), 0)
    }

    fn capture(&self, captures: &mut Captures, symbol: SymbolId, value: TermId) -> bool {
        if let Some(&previous) = captures.get(&symbol) {
            return self.equivalent(previous, value);
        }
        captures.insert(symbol, value);
        true
    }

    fn match_at(
        &mut self,
        pattern: TermId,
        actual: TermId,
        state: &mut MatchState,
        depth: usize,
    ) -> Result<bool> {
        self.frame(depth)?;
        self.counters.pattern_steps += 1;
        if state.matched.contains_key(&(pattern, actual)) {
            return Ok(true);
        }
        let p = self.term(pattern).clone();
        let a = self.term(actual).clone();
        let result = match (p, a) {
            (Term::Surface(left), Term::Surface(right)) => {
                self.match_at(left, right, state, depth + 1)
            }
            (
                Term::Member { .. }
                | Term::PendingValue { .. }
                | Term::PendingPackIndex { .. }
                | Term::PendingReference { .. },
                _,
            ) if matches!(state.mode, Mode::Deduction) => {
                state.checks.push((pattern, actual));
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
                Ok(accepts && self.capture(&mut state.captures, symbol, actual))
            }
            (Term::FamilyVariable { symbol, signature }, _) => {
                let other = match self.term(actual) {
                    Term::Family { signature, .. }
                    | Term::FamilyView { signature, .. }
                    | Term::FamilyVariable { signature, .. } => Some(*signature),
                    _ => None,
                };
                let Some(other) = other else {
                    return Ok(false);
                };
                match self.satisfies(other, signature) {
                    Ok(()) => Ok(self.capture(&mut state.captures, symbol, actual)),
                    Err(error) if super::rules::family_signature_non_match(error.code) => Ok(false),
                    Err(error) => Err(error),
                }
            }
            (
                Term::DependentPack(symbol),
                Term::Pack(_) | Term::Sequence { .. } | Term::DependentPack(_),
            ) => Ok(self.capture(&mut state.captures, symbol, actual)),
            (Term::Alias { .. }, _) => {
                self.match_at(self.unalias(pattern), actual, state, depth + 1)
            }
            (_, Term::Alias { .. }) => {
                self.match_at(pattern, self.unalias(actual), state, depth + 1)
            }
            (
                Term::PendingReference { template: left, .. },
                Term::PendingReference {
                    template: right, ..
                },
            ) => self.match_at(left, right, state, depth + 1),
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
                depth + 1,
            ),
            (
                _,
                Term::Declared {
                    reference,
                    target,
                    transparent,
                },
            ) => self.match_at(
                pattern,
                if transparent { target } else { reference },
                state,
                depth + 1,
            ),
            (Term::Sequence { fixed, tail }, Term::Pack(elements)) => {
                self.match_sequence(fixed, tail, elements, None, state, depth + 1)
            }
            (
                Term::Sequence { fixed, tail },
                Term::Sequence {
                    fixed: elements,
                    tail: other_tail,
                },
            ) => self.match_sequence(fixed, tail, elements, other_tail, state, depth + 1),
            (Term::Pack(left), Term::Pack(right)) => {
                self.match_elements(left, right, state, depth + 1)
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
                if pc != ac || !self.match_at(pf, af, state, depth + 1)? {
                    return Ok(false);
                }
                self.match_elements(pa, aa, state, depth + 1)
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
                    return Ok(false);
                }
                self.match_at(pr, ar, state, depth + 1)
            }
            _ => Ok(pattern == actual),
        }?;
        // Captures only grow during a match; a successful pair's captures remain
        // installed. Repeating a shared DAG node needs no recursive second walk.
        if result {
            state.matched.insert((pattern, actual), ());
        }
        Ok(result)
    }

    fn match_elements(
        &mut self,
        left: PackId,
        right: PackId,
        state: &mut MatchState,
        depth: usize,
    ) -> Result<bool> {
        if self.len(left) != self.len(right) {
            return Ok(false);
        }
        for i in 0..self.len(left) {
            if !self.match_at(
                self.element(left, i).unwrap(),
                self.element(right, i).unwrap(),
                state,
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
        state: &mut MatchState,
        depth: usize,
    ) -> Result<bool> {
        self.frame(depth)?;
        let (k, n) = (self.len(fixed), self.len(elements));
        if k > n || (tail.is_none() && (k != n || other_tail.is_some())) {
            return Ok(false);
        }
        for i in 0..k {
            if !self.match_at(
                self.element(fixed, i).unwrap(),
                self.element(elements, i).unwrap(),
                state,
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
            return self.match_at(tail, remaining, state, depth);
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
