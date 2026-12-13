//! Fixed-slot admission shared by written, captured and defaulted arguments.
use crate::*;

impl Store {
    /// Admit an already formed term. A family in a capture is never applied
    /// here. The caller supplies semantic compatibility for richer constraints.
    pub fn admit(&mut self, slot: &Slot, actual: TermId) -> Result<()> {
        let Slot::Fixed {
            domain,
            constraint,
            family,
            ..
        } = slot
        else {
            return Ok(());
        };
        let actual = self.unalias(actual);
        let family_error = || {
            Failure::new(
                FaultKind::FamilyArgumentKind,
                "family formal requires an unapplied family",
            )
        };
        if let Some(category) = self.category(actual) {
            if family.is_some() && category != Category::Family {
                return Err(family_error());
            }
            if !domain.accepts(category) {
                let message = if category == Category::Family && domain.accepts(Category::Module) {
                    "argument has incompatible kind; use an explicit empty application F[] before capturing the family"
                } else {
                    "argument has incompatible kind"
                };
                return Err(Failure::new(FaultKind::ArgumentKind, message));
            }
        } else {
            match self.term(actual) {
                Term::Variable {
                    domain: supplied, ..
                } if !domain.includes(*supplied) => {
                    return Err(Failure::new(
                        FaultKind::ArgumentKind,
                        "argument has incompatible declared kind",
                    ));
                }
                Term::Pack(_) | Term::Sequence { .. } | Term::DependentPack(_) => {
                    return Err(Failure::new(
                        FaultKind::PackUnexpanded,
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
                term if deferred(term) => {}
                _ => return Err(family_error()),
            }
        }
        if let Some(expected) = constraint {
            let expected = self.unalias(*expected);
            if matches!(
                self.term(expected),
                Term::Variable { .. } | Term::Member { .. }
            ) {
                return Ok(());
            }
            match self.term(actual) {
                Term::Constant { ty, .. } if self.equivalent(*ty, expected) => {}
                term if deferred(term) => {}
                _ => {
                    return Err(Failure::new(
                        FaultKind::ConstantUnsupported,
                        "constraint requires semantic admission",
                    ));
                }
            }
        }
        Ok(())
    }
}

fn deferred(term: &Term) -> bool {
    matches!(
        term,
        Term::Variable { .. }
            | Term::Member { .. }
            | Term::PendingValue { .. }
            | Term::PendingReference { .. }
            | Term::PendingIndex { .. }
    )
}
