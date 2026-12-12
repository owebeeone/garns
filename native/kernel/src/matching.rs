//! First-order deduction and sequence subsumption (D4). Matching is transactional:
//! a failed candidate owns and discards its captures, including repeated pack tails.
//!
//! Ordering is the documented R1 exception: O(m²) subsumption queries for the m
//! candidates which match one application. Registration hashes alpha-normalized
//! patterns instead of comparing every declaration with every prior declaration.

use crate::declarations::model::{Id, SymbolId};
use crate::dependence::Db;
use crate::intern::{Map, map};
use crate::{
    Domain, Facet, Failure, InputPath, PackId, Path, Result, SignatureId, Store, Term, TermId,
};

mod inputs;
pub use inputs::MatchInput;
mod patterns;
pub use patterns::{PatternKey, Registry};

pub type Captures = Map<SymbolId, TermId>;

#[derive(Debug)]
pub struct Deduction {
    pub captures: Captures,
    /// Distinct semantic checks, evaluated after deduction. For every replay
    /// occurrence and its input position, follow MatchRecord::inputs().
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

#[derive(Clone, Copy)]
enum Mode {
    Exact,
    Deduction,
    Ordering,
}

/// A caller-independent record produced by the semantic deduction itself.
#[derive(Clone, Debug)]
pub struct MatchRecord {
    pub captures: Vec<(SymbolId, Path)>,
    /// Direct facts from the first walks. Use inputs() for the complete proof.
    pub first_walk_causes: Vec<(Path, Facet)>,
    inputs: Box<inputs::Inputs>,
    pub matched: bool,
    pub replay: bool,
    pub reason: Option<MatchReason>,
    /// Direct replay sites. Enclosing shared structures are followed by inputs().
    pub first_walk_deferred: Vec<(TermId, TermId, Path)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchReason {
    Kind,
    Shape,
    Value,
    FamilySignature,
    RepeatedCapture,
}

struct MatchRecorder<'a> {
    roots: &'a [SymbolId],
    captures: Map<SymbolId, Path>,
    record: MatchRecord,
}

impl MatchRecorder<'_> {
    // A successful domain check depends on each occurrence, even when the
    // semantic pair is shared. A rejection replaces these with its own proof.
    fn domain_inputs(&mut self, pattern: &Term, path: Path) {
        match pattern {
            Term::Variable { domain, .. } if *domain != Domain::ANY => {
                self.record.first_walk_causes.push((path, Facet::Kind));
            }
            Term::FamilyVariable { .. } => {
                self.record
                    .first_walk_causes
                    .extend([(path, Facet::Kind), (path, Facet::Type)]);
            }
            _ => {}
        }
    }
}

struct MatchState<'a> {
    captures: Captures,
    checks: Vec<(TermId, TermId)>,
    mode: Mode,
    matched: Map<(TermId, TermId), Option<Path>>,
    recorder: Option<MatchRecorder<'a>>,
}

impl MatchState<'_> {
    fn new(mode: Mode) -> Self {
        Self {
            captures: map(),
            checks: Vec::new(),
            mode,
            matched: map(),
            recorder: None,
        }
    }

    fn path(&mut self, db: &mut Db, step: InputPath) -> Path {
        let path = db.path(step);
        if let Some(recorder) = &mut self.recorder {
            recorder.record.inputs.add(step, path);
        }
        path
    }

    fn element_path(
        &mut self,
        db: &mut Db,
        parent: Option<Path>,
        index: usize,
        application: bool,
    ) -> Option<Path> {
        let recorder = self.recorder.as_ref()?;
        let step = match parent {
            Some(parent) if application => InputPath::Argument(parent, index),
            Some(parent) => InputPath::Element(parent, index),
            None => {
                let symbol = recorder.roots.get(index)?;
                InputPath::Root(u32::try_from(symbol.index()).expect("symbol IDs fit in u32"))
            }
        };
        Some(self.path(db, step))
    }

    fn defer(&mut self, pattern: TermId, actual: TermId, path: Option<Path>) {
        // Evaluate each semantic pair once, retaining every use for replay.
        if self.matched.insert((pattern, actual), path).is_none() {
            self.checks.push((pattern, actual));
        }
        if let Some(recorder) = &mut self.recorder {
            recorder.record.replay = true;
            if let Some(path) = path {
                recorder
                    .record
                    .first_walk_deferred
                    .push((pattern, actual, path));
            }
        }
    }

    fn repeated(&mut self, pattern: &Term, prior: Option<Path>, path: Option<Path>) -> bool {
        if !matches!(
            pattern,
            Term::Variable { .. } | Term::FamilyVariable { .. } | Term::DependentPack(_)
        ) {
            if let (Some(recorder), Some(here), Some(first)) = (&mut self.recorder, path, prior) {
                recorder.record.inputs.reuse(here, first);
            }
            return true;
        }
        self.proof(
            true,
            MatchReason::RepeatedCapture,
            &[(prior, Facet::Value), (path, Facet::Value)],
        )
    }

    fn proof(
        &mut self,
        success: bool,
        reason: MatchReason,
        causes: &[(Option<Path>, Facet)],
    ) -> bool {
        if let Some(recorder) = &mut self.recorder {
            if !success {
                recorder.record.first_walk_causes.clear();
                recorder.record.reason = Some(reason);
            }
            recorder.record.first_walk_causes.extend(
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
    pub fn deduce_recorded(
        &mut self,
        pattern: TermId,
        actual: TermId,
        roots: &[SymbolId],
    ) -> std::result::Result<(Option<Deduction>, MatchRecord), (Failure, MatchRecord)> {
        let mut state = MatchState::new(Mode::Deduction);
        state.recorder = Some(MatchRecorder {
            roots,
            captures: map(),
            record: MatchRecord {
                captures: Vec::new(),
                first_walk_causes: Vec::new(),
                inputs: Box::default(),
                matched: false,
                replay: false,
                reason: None,
                first_walk_deferred: Vec::new(),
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
                // A resource or unsupported failure propagates as a hard error.
                // Earlier successful checks cannot supply a dependence for that failure.
                record.first_walk_causes.clear();
                record.reason = None;
                record.finish_inputs();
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
        record.finish_inputs();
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
        path: Option<Path>,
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
        path: Option<Path>,
        depth: usize,
    ) -> Result<bool> {
        self.frame(depth)?;
        self.db.work().matcher_steps += 1;
        if matches!(state.mode, Mode::Deduction)
            && matches!(
                self.term(pattern),
                Term::Member { .. }
                    | Term::PendingValue { .. }
                    | Term::PendingPackIndex { .. }
                    | Term::PendingReference { .. }
            )
        {
            state.defer(pattern, actual, path);
            return Ok(true);
        }
        if let (Some(recorder), Some(site)) = (&mut state.recorder, path) {
            recorder.domain_inputs(self.term(pattern), site);
        }
        // Family signatures belong to the target. Keep the supplied handle for
        // capture and the occurrence path for evidence, including through aliases.
        let inspected = if matches!(self.term(pattern), Term::FamilyVariable { .. }) {
            self.unalias(actual)
        } else {
            actual
        };
        if let Some(&prior) = state.matched.get(&(pattern, inspected)) {
            return Ok(state.repeated(self.term(pattern), prior, path));
        }
        // Test variable domains before descending through declared terms.
        // A capture records the whole supplied term and its original site.
        let result = match (self.term(pattern), self.term(actual)) {
            (&Term::Surface(left), &Term::Surface(right)) => {
                let child = path.map(|p| state.path(&mut self.db, InputPath::Surface(p)));
                self.match_at(left, right, state, child, depth + 1)
            }
            (&Term::Variable { symbol, domain }, _) => {
                let accepts = match self.category(actual) {
                    Some(category) => domain.accepts(category),
                    None => match self.term(self.unalias(actual)) {
                        Term::Variable { domain: other, .. } => domain.includes(*other),
                        Term::Member { .. } => matches!(state.mode, Mode::Ordering),
                        _ => false,
                    },
                };
                if !accepts {
                    return Ok(state.proof(false, MatchReason::Kind, &[(path, Facet::Kind)]));
                }
                Ok(self.capture(state, symbol, actual, path))
            }
            (&Term::FamilyVariable { symbol, signature }, _) => {
                self.match_family(symbol, signature, actual, state, path)
            }
            (
                &Term::DependentPack(symbol),
                Term::Pack(_) | Term::Sequence { .. } | Term::DependentPack(_),
            ) => Ok(self.capture(state, symbol, actual, path)),
            (Term::Alias { .. }, _) => {
                return self.match_at(self.unalias(pattern), actual, state, path, depth + 1);
            }
            (_, Term::Alias { .. }) => {
                return self.match_at(pattern, self.unalias(actual), state, path, depth + 1);
            }
            (
                &Term::PendingReference { template: left, .. },
                &Term::PendingReference {
                    template: right, ..
                },
            ) => self.match_at(left, right, state, path, depth + 1),
            (
                &Term::Declared {
                    reference,
                    target,
                    transparent,
                },
                _,
            ) => {
                let inner = if transparent { target } else { reference };
                self.match_at(inner, actual, state, path, depth + 1)
            }
            (
                _,
                &Term::Declared {
                    reference,
                    target,
                    transparent,
                },
            ) => {
                let (inner, child) = if transparent {
                    (
                        target,
                        path.map(|p| state.path(&mut self.db, InputPath::Target(p))),
                    )
                } else {
                    (
                        reference,
                        path.map(|p| state.path(&mut self.db, InputPath::Reference(p))),
                    )
                };
                self.match_at(pattern, inner, state, child, depth + 1)
            }
            _ => self.match_structure(pattern, actual, state, path, depth + 1),
        }?;
        if result {
            state.matched.insert((pattern, inspected), path);
        }
        Ok(result)
    }

    fn match_family(
        &mut self,
        symbol: SymbolId,
        signature: SignatureId,
        actual: TermId,
        state: &mut MatchState<'_>,
        path: Option<Path>,
    ) -> Result<bool> {
        let other = match self.term(self.unalias(actual)) {
            Term::Family { signature, .. }
            | Term::FamilyView { signature, .. }
            | Term::FamilyVariable { signature, .. } => *signature,
            _ => return Ok(state.proof(false, MatchReason::Kind, &[(path, Facet::Kind)])),
        };
        match self.satisfies(other, signature) {
            Ok(()) => Ok(self.capture(state, symbol, actual, path)),
            Err(error) if error.kind.family_signature_non_match() => {
                Ok(state.proof(false, MatchReason::FamilySignature, &[(path, Facet::Type)]))
            }
            Err(error) => Err(error),
        }
    }

    fn match_structure(
        &mut self,
        pattern: TermId,
        actual: TermId,
        state: &mut MatchState<'_>,
        path: Option<Path>,
        depth: usize,
    ) -> Result<bool> {
        match (self.term(pattern), self.term(actual)) {
            (&Term::Sequence { fixed, tail }, &Term::Pack(elements)) => {
                self.match_sequence((fixed, tail), (elements, None), state, path, depth)
            }
            (
                &Term::Sequence { fixed, tail },
                &Term::Sequence {
                    fixed: elements,
                    tail: other_tail,
                },
            ) => self.match_sequence((fixed, tail), (elements, other_tail), state, path, depth),
            (&Term::Pack(left), &Term::Pack(right)) => {
                self.match_elements(left, right, state, path, false, depth)
            }
            (
                &Term::Application {
                    family: pf,
                    arguments: pa,
                    category: pc,
                },
                &Term::Application {
                    family: af,
                    arguments: aa,
                    category: ac,
                },
            ) => {
                if pc != ac {
                    return Ok(state.proof(false, MatchReason::Kind, &[(path, Facet::Kind)]));
                }
                let family = path.map(|p| state.path(&mut self.db, InputPath::Family(p)));
                if !self.match_at(pf, af, state, family, depth)? {
                    return Ok(false);
                }
                if self.len(pa) != self.len(aa) {
                    return Ok(state.proof(false, MatchReason::Shape, &[(family, Facet::Type)]));
                }
                self.match_elements(pa, aa, state, path, true, depth)
            }
            (
                &Term::Member {
                    receiver: pr,
                    name: pn,
                },
                &Term::Member {
                    receiver: ar,
                    name: an,
                },
            ) => {
                // P0-1 rule 2: X.Item and Y.Item are equal under alpha unification.
                if pn != an {
                    return Ok(state.proof(false, MatchReason::Value, &[(path, Facet::Value)]));
                }
                self.match_at(pr, ar, state, path, depth)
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
        }
    }

    fn match_elements(
        &mut self,
        left: PackId,
        right: PackId,
        state: &mut MatchState<'_>,
        path: Option<Path>,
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
            let child = state.element_path(&mut self.db, path, i, application);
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
        (fixed, tail): (PackId, Option<TermId>),
        (elements, other_tail): (PackId, Option<TermId>),
        state: &mut MatchState<'_>,
        path: Option<Path>,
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
            let child = state.element_path(&mut self.db, path, i, false);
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
            let child = path.map(|p| state.path(&mut self.db, InputPath::Slice(p, k, n)));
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
                self.db.work().ordering_pairs += 1;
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
}
