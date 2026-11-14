//! Pack-aware positional binding, signature admission, expansion and indexing.

use super::model::*;
use crate::declarations::model::SymbolId;
use crate::intern::{Map, map};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Formal {
    pub symbol: SymbolId,
    pub slot: Slot,
    /// Source constraints carry a proof key even if aliases resolve identically.
    /// Structural callers without syntax fall back to exact term identity.
    pub constraint_spelling: Option<ConstraintId>,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    Fixed {
        domain: Domain,
        constraint: Option<TermId>,
        default: Option<TermId>,
        family: Option<SignatureId>,
    },
    Pack,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Signature {
    pub formals: Vec<Formal>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum ConstraintProof {
    Term(TermId),
    Spelling(ConstraintId),
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum SlotProof {
    Pack,
    Fixed {
        domain: Domain,
        constraint: Option<ConstraintProof>,
        defaulted: bool,
        family: Option<u32>,
    },
}

impl Signature {
    pub fn validate(&self) -> Result<()> {
        let mut seen_pack = false;
        let mut names = map();
        for formal in &self.formals {
            if names.insert(formal.symbol, ()).is_some() {
                return Err(Failure::new("E_DUPLICATE", "duplicate template formal"));
            }
            if formal.slot == Slot::Pack {
                if seen_pack {
                    return Err(Failure::new(
                        "E_PACK_MULTIPLE",
                        "a primary header declares at most one pack",
                    ));
                }
                seen_pack = true;
            } else if seen_pack {
                return Err(Failure::new(
                    "E_PACK_POSITION",
                    "a primary pack must be last",
                ));
            }
        }
        Ok(())
    }

    pub fn fixed_len(&self) -> usize {
        self.formals.len() - usize::from(self.has_pack())
    }

    pub fn has_pack(&self) -> bool {
        self.formals
            .last()
            .is_some_and(|formal| formal.slot == Slot::Pack)
    }
}

/// Pending segments retain their source order; an unknown expansion is never
/// discarded or replaced by an empty pack. Concrete segments are shared slices.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Segment {
    Known(PackId),
    Pending(TermId),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ArgumentList {
    Concrete(PackId),
    Pending(Vec<Segment>),
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Binding {
    Bound {
        arguments: PackId,
        environment: EnvironmentId,
    },
    Pending(ArgumentList),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Expansion {
    Concrete(PackId),
    Pending,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PackIndex {
    Known(usize),
    Invalid,
    Pending,
}

impl Store {
    /// Module parameters capture a selected component's applied definition,
    /// including lexical captures, rather than its owned creation identity.
    /// Component parameters and first-class family parameters retain identity.
    pub(super) fn normalize_argument(&self, slot: &Slot, actual: TermId) -> TermId {
        let actual = self.unalias(actual);
        if let Slot::Fixed {
            domain,
            family: None,
            ..
        } = slot
            && *domain == Domain::only(Category::Module)
            && let Term::Component { definition, .. } = self.term(actual)
        {
            return *definition;
        }
        actual
    }

    /// A single admission owner for fixed actuals, defaults and captured elements.
    /// Higher semantic layers add constraint evaluation through `bind_with`.
    pub fn admit(&mut self, slot: &Slot, actual: TermId) -> Result<()> {
        let actual = self.unalias(actual);
        let Slot::Fixed {
            domain,
            constraint,
            family,
            ..
        } = slot
        else {
            return Ok(());
        };
        if family.is_some()
            && self
                .category(actual)
                .is_some_and(|category| category != Category::Family)
        {
            return Err(Failure::new(
                "E_FAMILY_ARGUMENT_KIND",
                "family formal requires an unapplied family",
            ));
        }
        if let Some(category) = self.category(actual) {
            if !domain.accepts(category) {
                let hint = if category == Category::Family && domain.accepts(Category::Module) {
                    "; use an explicit empty application F[] before capturing the family"
                } else {
                    ""
                };
                return Err(Failure::new(
                    "E_ARGUMENT_KIND",
                    format!("argument has incompatible kind{hint}"),
                ));
            }
        } else {
            match self.term(actual) {
                Term::Variable {
                    domain: supplied, ..
                } if !domain.includes(*supplied) => {
                    return Err(Failure::new(
                        "E_ARGUMENT_KIND",
                        "argument has incompatible declared kind",
                    ));
                }
                Term::Pack(_) | Term::Sequence { .. } | Term::DependentPack(_) => {
                    return Err(Failure::new(
                        "E_PACK_UNEXPANDED",
                        "a pack must be expanded before scalar consumption",
                    ));
                }
                _ => {}
            }
        }
        if let Some(expected) = family {
            match self.term(actual) {
                Term::Family { signature, .. }
                | Term::FamilyView { signature, .. }
                | Term::FamilyVariable { signature, .. } => {
                    self.satisfies(*signature, *expected)?
                }
                Term::Variable { .. }
                | Term::Member { .. }
                | Term::PendingValue { .. }
                | Term::PendingReference { .. }
                | Term::PendingIndex { .. } => {}
                _ => {
                    return Err(Failure::new(
                        "E_FAMILY_ARGUMENT_KIND",
                        "family formal requires an unapplied family",
                    ));
                }
            }
        }
        if let Some(expected) = constraint {
            if matches!(
                self.term(*expected),
                Term::Variable { .. } | Term::Member { .. }
            ) {
                return Ok(());
            }
            match self.term(actual) {
                Term::Constant { ty, .. } if self.equivalent(*ty, *expected) => {}
                Term::Variable { .. }
                | Term::Member { .. }
                | Term::PendingValue { .. }
                | Term::PendingReference { .. }
                | Term::PendingIndex { .. } => {}
                // Rich constraints belong to the evaluator/composition admission
                // service. The default service fails closed until it is provided.
                _ => {
                    return Err(Failure::new(
                        "E_CONSTANT_UNSUPPORTED",
                        "constraint requires semantic admission",
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn bind(&mut self, signature: SignatureId, actuals: ArgumentList) -> Result<Binding> {
        self.bind_with(signature, actuals, |store, slot, actual| {
            store.admit(slot, actual)
        })
    }

    /// Defaults see earlier bindings. Actuals are already formed; even a family
    /// whose parameters all default is never auto-applied here (H1).
    pub fn bind_with(
        &mut self,
        signature: SignatureId,
        actuals: ArgumentList,
        admit: impl FnMut(&mut Store, &Slot, TermId) -> Result<()>,
    ) -> Result<Binding> {
        let signature = self.signature_of(signature).clone();
        signature.validate()?;
        let actuals = match actuals {
            ArgumentList::Concrete(actuals) => actuals,
            ArgumentList::Pending(segments) => {
                let fixed: usize = segments
                    .iter()
                    .map(|segment| match segment {
                        Segment::Known(pack) => self.len(*pack),
                        Segment::Pending(_) => 0,
                    })
                    .sum();
                if !signature.has_pack() && fixed > signature.fixed_len() {
                    return Err(Failure::new(
                        "E_ARITY",
                        "explicit arguments already exceed the fixed arity",
                    ));
                }
                return Ok(Binding::Pending(ArgumentList::Pending(segments)));
            }
        };
        super::binder::bind_concrete(
            &signature,
            &mut super::binder::FormedBinding {
                store: self,
                actuals,
                admit,
            },
        )
    }

    /// H2's one relation: supplied family A accepts every list completed against S.
    pub fn satisfies(&mut self, supplied: SignatureId, required: SignatureId) -> Result<()> {
        self.satisfies_at(supplied, required, 0)
    }

    fn satisfies_at(
        &mut self,
        supplied: SignatureId,
        required: SignatureId,
        depth: usize,
    ) -> Result<()> {
        self.frame(depth)?;
        let a = self.signature_of(supplied).clone();
        let s = self.signature_of(required).clone();
        a.validate()?;
        s.validate()?;
        let (m, n) = (a.fixed_len(), s.fixed_len());
        let fail = |rule, position| {
            Failure::new(
                "E_FAMILY_SIGNATURE",
                format!(
                    "family signature {rule} rule fails at position {}",
                    position + 1
                ),
            )
        };
        if (s.has_pack() && (!a.has_pack() || m > n)) || (!s.has_pack() && !a.has_pack() && m < n) {
            return Err(fail("length", m.min(n)));
        }
        for (i, formal) in a.formals.iter().take(m).enumerate().skip(n) {
            if matches!(formal.slot, Slot::Fixed { default: None, .. }) {
                return Err(fail("length (missing extra default)", i));
            }
        }
        for (i, formal) in s.formals.iter().take(n).enumerate() {
            let Some(other) = a
                .formals
                .get(i)
                .or_else(|| a.formals.last().filter(|f| f.slot == Slot::Pack))
            else {
                return Err(fail("length", i));
            };
            match (&other.slot, &formal.slot) {
                (Slot::Pack, _) => {}
                (
                    Slot::Fixed {
                        domain: ad,
                        constraint: ac,
                        family: af,
                        ..
                    },
                    Slot::Fixed {
                        domain: sd,
                        constraint: sc,
                        family: sf,
                        ..
                    },
                ) => {
                    if !ad.includes(*sd) {
                        return Err(fail("kind", i));
                    }
                    let same_constraint =
                        match (other.constraint_spelling, formal.constraint_spelling) {
                            (Some(a), Some(s)) => a == s,
                            (None, None) => ac == sc,
                            _ => false,
                        };
                    if ac.is_some() && !same_constraint {
                        return Err(fail("constraint", i));
                    }
                    if let (Some(af), Some(sf)) = (af, sf) {
                        // A nested formal is contravariant (H2 rule 4).
                        self.satisfies_at(*sf, *af, depth + 1)?;
                    } else if af.is_some() != sf.is_some() {
                        return Err(fail("nested family", i));
                    }
                }
                _ => {
                    return Err(fail("kind", i));
                }
            }
        }
        Ok(())
    }

    /// Packs referenced by this one expansion, in pattern occurrence order.
    /// A syntax adapter consumes inner expansions before calling this method.
    fn expansion_packs(
        &mut self,
        pattern: TermId,
        bindings: &Map<SymbolId, TermId>,
    ) -> Result<Option<Vec<(SymbolId, PackId)>>> {
        let mut pending = vec![pattern];
        let mut visited = map();
        let mut packs = Vec::new();
        let mut seen = map();
        let mut unknown = false;
        while let Some(term) = pending.pop() {
            if visited.insert(term, ()).is_some() {
                continue;
            }
            match self.term(term) {
                Term::Variable { symbol, .. } | Term::DependentPack(symbol) => {
                    if seen.insert(*symbol, ()).is_some() {
                        continue;
                    }
                    match bindings.get(symbol).copied().map(|id| self.term(id)) {
                        Some(Term::Pack(pack)) => packs.push((*symbol, *pack)),
                        Some(Term::DependentPack(_)) => unknown = true,
                        None if matches!(self.term(term), Term::DependentPack(_)) => unknown = true,
                        _ => {}
                    }
                }
                Term::Application {
                    family, arguments, ..
                } => {
                    pending.extend(self.elements(*arguments).rev());
                    pending.push(*family);
                }
                Term::Member { receiver, .. } => pending.push(*receiver),
                Term::Alias { reference, target }
                | Term::Declared {
                    reference, target, ..
                } => {
                    pending.push(*target);
                    pending.push(*reference);
                }
                Term::Surface(inner) => pending.push(*inner),
                Term::PendingReference { template, .. } => pending.push(*template),
                Term::Sequence { fixed, tail } => {
                    pending.extend(tail.iter().copied());
                    pending.extend(self.elements(*fixed).rev());
                }
                _ => {}
            }
        }
        if unknown {
            return Ok(None);
        }
        let Some((_, first)) = packs.first() else {
            return Err(Failure::new(
                "E_EXPANSION_NOT_PACK",
                "expansion pattern names no unexpanded pack",
            ));
        };
        let length = self.len(*first);
        if packs.iter().any(|&(_, pack)| self.len(pack) != length) {
            return Err(Failure::new(
                "E_PACK_LENGTH_MISMATCH",
                "packs in an expansion have different lengths",
            ));
        }
        Ok(Some(packs))
    }

    pub fn expand(
        &mut self,
        pattern: TermId,
        bindings: &Map<SymbolId, TermId>,
    ) -> Result<Expansion> {
        let Some(packs) = self.expansion_packs(pattern, bindings)? else {
            return Ok(Expansion::Pending);
        };
        // Bare forwarding preserves the slice instead of copying a long tail.
        if matches!(
            self.term(pattern),
            Term::Variable { .. } | Term::DependentPack(_)
        ) {
            return Ok(Expansion::Concrete(packs[0].1));
        }
        let mut result = Vec::with_capacity(self.len(packs[0].1));
        let mut element_bindings = map();
        for index in 0..self.len(packs[0].1) {
            for &(symbol, pack) in &packs {
                element_bindings.insert(
                    symbol,
                    self.element(pack, index).expect("zip lengths checked"),
                );
            }
            self.counters.expansion_elements += 1;
            result.push(self.substitute_overlay(pattern, &element_bindings, bindings)?);
        }
        Ok(Expansion::Concrete(self.pack(result)))
    }

    pub fn pack_element(&self, pack: PackId, index: PackIndex) -> Result<Option<TermId>> {
        match index {
            PackIndex::Pending => Ok(None),
            PackIndex::Known(index) => self
                .element(pack, index)
                .map(Some)
                .ok_or_else(|| Failure::new("E_PACK_INDEX", "pack index is out of range")),
            PackIndex::Invalid => Err(Failure::new(
                "E_PACK_INDEX",
                "pack index must be a nonnegative compile-time Integer",
            )),
        }
    }

    /// Index one expansion element without materializing all preceding elements.
    pub fn index_expansion(
        &mut self,
        pattern: TermId,
        bindings: &Map<SymbolId, TermId>,
        index: PackIndex,
    ) -> Result<Option<TermId>> {
        let Some(packs) = self.expansion_packs(pattern, bindings)? else {
            return Ok(None);
        };
        let Some(_) = self.pack_element(packs[0].1, index)? else {
            return Ok(None);
        };
        let PackIndex::Known(index) = index else {
            unreachable!()
        };
        let mut element_bindings = map();
        for (symbol, pack) in packs {
            element_bindings.insert(
                symbol,
                self.element(pack, index).expect("zip lengths checked"),
            );
        }
        self.counters.expansion_elements += 1;
        self.substitute_overlay(pattern, &element_bindings, bindings)
            .map(Some)
    }
}
