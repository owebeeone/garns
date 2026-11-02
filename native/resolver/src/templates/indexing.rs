//! D5: one index policy for explicit pack indexing and the sequence builtin.
//! A pattern index forms only the selected element, never its preceding prefix.
use super::*;
use garns_values::Constant;

pub(super) enum PackResult {
    Length(usize),
    Element { segment: usize, index: usize },
    Pending,
}

impl<'a> Session<'a> {
    pub(super) fn pack_index_value(&self, term: TermId) -> PackIndex {
        let term = self.store.unalias(term);
        match self.constant_value(term) {
            Some(Constant::Integer(integer)) => usize::try_from(integer)
                .map(PackIndex::Known)
                .unwrap_or(PackIndex::Invalid),
            Some(_) => PackIndex::Invalid,
            None => match self.store.term(term) {
                Term::Variable { .. }
                | Term::Member { .. }
                | Term::PendingValue { .. }
                | Term::PendingIndex { .. }
                | Term::PendingPackIndex { .. }
                | Term::PendingApplication { .. }
                | Term::PendingReference { .. } => PackIndex::Pending,
                _ => PackIndex::Invalid,
            },
        }
    }

    pub(super) fn pack_builtin_result(
        &self,
        builtin: PackBuiltin,
        packs: &[Option<PackId>],
    ) -> Result<PackResult> {
        match builtin {
            PackBuiltin::Length => {
                let mut length = 0;
                for &pack in packs {
                    let Some(pack) = pack else {
                        return Ok(PackResult::Pending);
                    };
                    length += self.store.len(pack);
                }
                Ok(PackResult::Length(length))
            }
            PackBuiltin::Element => {
                let mut requested = None;
                for (segment, &pack) in packs.iter().enumerate() {
                    let Some(pack) = pack else {
                        return Ok(PackResult::Pending);
                    };
                    let mut skip = 0;
                    if requested.is_none() {
                        let Some(index) = self.store.element(pack, 0) else {
                            continue;
                        };
                        match self.pack_index_value(index) {
                            PackIndex::Known(index) => {
                                requested = Some(index);
                            }
                            PackIndex::Invalid => {
                                return Err(Failure::new(
                                    "E_PACK_INDEX",
                                    "pack index must be a nonnegative compile-time Integer",
                                ));
                            }
                            PackIndex::Pending => {
                                return Ok(PackResult::Pending);
                            }
                        }
                        skip = 1;
                    }
                    let length = self.store.len(pack) - skip;
                    let index = requested.unwrap();
                    if index < length {
                        return Ok(PackResult::Element {
                            segment,
                            index: skip + index,
                        });
                    }
                    requested = Some(index - length);
                }
                if requested.is_none() {
                    return Err(Failure::new("E_ARITY", "pack_element expects an index"));
                }
                Err(Failure::new("E_PACK_INDEX", "pack index is out of range"))
            }
        }
    }
}
