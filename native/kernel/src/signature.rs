//! Signature identity and contravariant family admission are shared by
//! the binder and the matcher. Source spelling is distinct from term identity.
use crate::declarations::model::SymbolId;
use crate::intern::map;
use crate::*;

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
                return Err(Failure::new(
                    FaultKind::Duplicate,
                    "duplicate template formal",
                ));
            }
            if formal.slot == Slot::Pack {
                if seen_pack {
                    return Err(Failure::new(
                        FaultKind::PackMultiple,
                        "a primary header declares at most one pack",
                    ));
                }
                seen_pack = true;
            } else if seen_pack {
                return Err(Failure::new(
                    FaultKind::PackPosition,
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

impl Store {
    /// H2's one relation: supplied family A accepts every list completed against S.
    pub fn satisfies(&mut self, supplied: SignatureId, required: SignatureId) -> Result<()> {
        // Resume the parent after a nested check to preserve the first
        // failing formal. Do not reuse a proof at a different depth.
        let mut checked = map();
        let mut pending = vec![(supplied, required, 0, 0)];
        while let Some((a, s, depth, start)) = pending.pop() {
            if start == 0 {
                self.frame(depth)?;
                if checked.insert((a, s, depth), ()).is_some() {
                    continue;
                }
            }
            if let Some((next, nested_a, nested_s)) = self.check_formals(a, s, start)? {
                pending.push((a, s, depth, next));
                pending.push((nested_s, nested_a, depth + 1, 0));
            }
        }
        Ok(())
    }

    fn check_formals(
        &self,
        supplied: SignatureId,
        required: SignatureId,
        start: usize,
    ) -> Result<Option<(usize, SignatureId, SignatureId)>> {
        let a = self.signature_of(supplied);
        let s = self.signature_of(required);
        let (m, n) = (a.fixed_len(), s.fixed_len());
        let fail = |rule, position| {
            Failure::new(
                FaultKind::FamilySignature,
                format!(
                    "family signature {rule} rule fails at position {}",
                    position + 1
                ),
            )
        };
        if start == 0 {
            a.validate()?;
            s.validate()?;
            if (s.has_pack() && (!a.has_pack() || m > n))
                || (!s.has_pack() && !a.has_pack() && m < n)
            {
                return Err(fail("length", m.min(n)));
            }
            for (i, formal) in a.formals.iter().take(m).enumerate().skip(n) {
                if matches!(formal.slot, Slot::Fixed { default: None, .. }) {
                    return Err(fail("length (missing extra default)", i));
                }
            }
        }
        for (i, formal) in s.formals.iter().take(n).enumerate().skip(start) {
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
                        return Ok(Some((i + 1, *af, *sf)));
                    } else if af.is_some() != sf.is_some() {
                        return Err(fail("nested family", i));
                    }
                }
                _ => {
                    return Err(fail("kind", i));
                }
            }
        }
        Ok(None)
    }
}
