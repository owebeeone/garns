//! Registration, alpha-normalization and capture substitution.
use super::{Candidate, Captures};
use crate::declarations::model::SymbolId;
use crate::intern::{Interner, Map, map};
use crate::{Category, Domain, NameId, PackId, Result, Store, Term, TermId};
use std::collections::hash_map::Entry;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Shape {
    Atom(TermId),
    Variable(u32, Domain),
    FamilyVariable(u32, u32),
    PackVariable(u32),
    Application(u32, Vec<u32>, Category),
    Member(u32, NameId),
    Surface(u32),
    Reference(u32),
    Pack(Vec<u32>),
    Sequence(Vec<u32>, Option<u32>),
}

/// Position- and formal-name-independent, preserving repeated-variable identity.
/// Nodes refer to earlier nodes by integer ID; hashing never recurses into a DAG.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct PatternKey(Vec<Shape>);

type RegistrationKey = (PatternKey, Vec<(usize, String)>);

#[derive(Default)]
pub struct Registry {
    candidates: Vec<Candidate>,
    patterns: Map<RegistrationKey, u32>,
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

    pub fn register_normalized(
        &mut self,
        candidate: Candidate,
        key: PatternKey,
        guard: Vec<(usize, String)>,
    ) -> Option<u32> {
        match self.patterns.entry((key, guard)) {
            Entry::Occupied(first) => Some(*first.get()),
            Entry::Vacant(slot) => {
                slot.insert(candidate.id);
                self.candidates.push(candidate);
                None
            }
        }
    }

    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }
}

impl Store {
    pub fn substitute(&mut self, term: TermId, bindings: &Captures) -> Result<TermId> {
        self.substitute_overlay(term, bindings, &map())
    }

    pub(crate) fn substitute_overlay(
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

    pub fn pattern_key_with_variables(
        &mut self,
        pattern: TermId,
    ) -> Result<(PatternKey, Map<SymbolId, u32>)> {
        let mut shapes = Interner::default();
        let mut variables = map();
        self.normalize(pattern, &mut variables, &mut map(), &mut shapes, 0)?;
        // First traversal order fixes the alpha numbering. Only canonical
        // nodes appear in the key, even when different authored subtrees
        // become identical after transparent wrappers are stripped.
        let order = (0..shapes.len())
            .map(|i| shapes.get(i as u32).clone())
            .collect();
        Ok((PatternKey(order), variables))
    }

    fn normalize(
        &mut self,
        term: TermId,
        variables: &mut Map<SymbolId, u32>,
        memo: &mut Map<TermId, u32>,
        shapes: &mut Interner<Shape>,
        depth: usize,
    ) -> Result<u32> {
        if let Some(&id) = memo.get(&term) {
            return Ok(id);
        }
        self.frame(depth)?;
        self.db.work().matcher_steps += 1;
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
        let (id, _) = shapes.intern(shape);
        memo.insert(term, id);
        Ok(id)
    }

    fn normalize_elements(
        &mut self,
        elements: PackId,
        variables: &mut Map<SymbolId, u32>,
        memo: &mut Map<TermId, u32>,
        shapes: &mut Interner<Shape>,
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
