//! Canonical pack inputs are virtual views over the semantic pack. Selecting an
//! element or forwarding a tail never creates an array of per-element markers.
use super::guard_projection::InputPath;
use super::uses::{EvidenceId, SiteId, UseId, UsePackId};
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct ProjectionPack {
    sequence: ProjectionSequence,
    origin: ProjectionOrigin,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ProjectionOrigin {
    Input { parent: u32, seed: u32 },
    Uniform(UseId),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ProjectionSequence {
    Pack(PackId),
    List(TermId),
}

impl<'a> Session<'a> {
    pub(super) fn projected_argument_pack(
        &mut self,
        term: TermId,
        parent: u32,
        seed: u32,
    ) -> Option<UsePackId> {
        self.argument_pack_view(term, ProjectionOrigin::Input { parent, seed })
    }

    pub(super) fn fallback_argument(
        &mut self,
        term: TermId,
        site: SiteId,
        evidence: EvidenceId,
    ) -> UseId {
        let key = (term, site, evidence);
        if let Some(&argument) = self.guard_proofs.fallback_arguments.get(&key) {
            return argument;
        }
        let argument = self.uses.argument(term, site, evidence);
        let pack = self.argument_pack_view(term, ProjectionOrigin::Uniform(argument));
        let value = self.uses.get(argument);
        let environment = self.uses.fallback_environment(value.environment, evidence);
        let argument = self.uses.derived(super::uses::ArgumentUse {
            pack,
            environment,
            ..value
        });
        if evidence == self.uses.closed() {
            self.uses.certify_closed_projector(argument);
            if let Some(pack) = pack {
                self.uses.certify_closed_pack_projector(pack);
            }
        }
        self.guard_proofs.fallback_arguments.insert(key, argument);
        argument
    }

    fn argument_pack_view(&mut self, term: TermId, origin: ProjectionOrigin) -> Option<UsePackId> {
        let (sequence, length) = match *self.store.term(self.store.unalias(term)) {
            Term::Pack(terms) => (ProjectionSequence::Pack(terms), self.store.len(terms)),
            Term::Constant { .. } => {
                let garns_values::Constant::List(list) = self.constant_value(term)? else {
                    return None;
                };
                (ProjectionSequence::List(term), list.items().len())
            }
            _ => return None,
        };
        let source = self
            .guard_proofs
            .projected_packs
            .intern(ProjectionPack { sequence, origin })
            .0;
        Some(self.uses.projected_pack(source, length))
    }

    /// Exact direct-element map, restricted to this parent abstraction seed.
    pub(super) fn pack_element_origin(
        &self,
        pack: UsePackId,
        seed: u32,
    ) -> Option<(u32, usize, EvidenceId)> {
        let (source, start, _, decoration) = self.uses.pack_projection(pack)?;
        let source = self.guard_proofs.projected_packs.get(source);
        if !matches!(source.sequence, ProjectionSequence::Pack(_)) {
            return None;
        }
        match source.origin {
            ProjectionOrigin::Input {
                parent,
                seed: found,
            } if found == seed => Some((parent, start, decoration)),
            _ => None,
        }
    }

    pub(super) fn projected_pack_anchor(&self, pack: UsePackId, seed: u32) -> Option<u32> {
        let (source, _, _, _) = self.uses.pack_projection(pack)?;
        match self.guard_proofs.projected_packs.get(source).origin {
            ProjectionOrigin::Input { parent, seed: s } if s == seed => Some(parent),
            _ => None,
        }
    }
    pub(super) fn reanchor_projected_slice(&mut self, pack: UsePackId, term: TermId) -> UsePackId {
        let Some((source, start, end, decoration)) = self.uses.pack_projection(pack) else {
            return pack;
        };
        let source = *self.guard_proofs.projected_packs.get(source);
        let ProjectionOrigin::Input { parent, seed } = source.origin else {
            return pack;
        };
        let ProjectionSequence::Pack(source_terms) = source.sequence else {
            return pack;
        };
        if start == 0 && end == self.store.len(source_terms) {
            return pack;
        }
        let parent = self
            .guard_proofs
            .intern_path(InputPath::Slice(parent, start, end))
            .0;
        let result = self
            .projected_argument_pack(term, parent, seed)
            .expect("slice is a semantic pack");
        self.uses.decorate_pack(result, decoration)
    }
    pub(super) fn use_element(&mut self, pack: UsePackId, index: usize) -> Option<UseId> {
        if index >= self.uses.len(pack) {
            return None;
        }
        if let Some((left, right)) = self.uses.pack_parts(pack) {
            let split = self.uses.len(left);
            return if index < split {
                self.use_element(left, index)
            } else {
                self.use_element(right, index - split)
            };
        }

        if let Some(argument) = self.uses.element(pack, index) {
            return Some(argument);
        }
        let (source, start, end, decoration) = self.uses.pack_projection(pack)?;
        if index >= end - start {
            return None;
        }
        let source = *self.guard_proofs.projected_packs.get(source);
        let term = match source.sequence {
            ProjectionSequence::Pack(terms) => self.store.element(terms, start + index)?,
            ProjectionSequence::List(term) => *self
                .guard_proofs
                .element_terms
                .get(&(term, start + index))?,
        };
        let argument = match source.origin {
            ProjectionOrigin::Input { parent, seed } => {
                let path = self
                    .guard_proofs
                    .intern_path(InputPath::Element(parent, start + index))
                    .0;
                self.projected_argument(term, path, seed)
            }
            ProjectionOrigin::Uniform(argument) => {
                let parent = self.uses.get(argument);
                self.fallback_argument(term, parent.site, parent.evidence)
            }
        };
        Some(self.uses.decorate_argument(argument, decoration))
    }

    /// A completed projected view consumes the source pack's formation validity
    /// interface. Payload facets remain independent. Empty construction folds
    /// no element interfaces; shape and expansion formation are separate causes.
    pub(super) fn use_pack_validity(&mut self, pack: UsePackId) -> Result<EvidenceId> {
        if self.uses.is_empty(pack) {
            return Ok(self.uses.closed());
        }
        if let Some(&proof) = self.guard_proofs.pack_validity.get(&pack) {
            return Ok(proof);
        }
        let proof = if let Some((a, b)) = self.uses.pack_parts(pack) {
            let a = self.use_pack_validity(a)?;
            let b = self.use_pack_validity(b)?;
            self.uses.join(a, b)
        } else if let Some((source, _, _, decoration)) = self.uses.pack_projection(pack) {
            let source = *self.guard_proofs.projected_packs.get(source);
            let argument = match source.origin {
                ProjectionOrigin::Uniform(argument) => argument,
                ProjectionOrigin::Input { parent, seed } => {
                    let ProjectionSequence::Pack(terms) = source.sequence else {
                        return Err(Failure::new(
                            "E_INTERNAL",
                            "list metadata cannot form a variadic pack",
                        ));
                    };
                    let term = self.store.intern(Term::Pack(terms));
                    self.projected_argument(term, parent, seed)
                }
            };
            self.uses
                .join(self.uses.get(argument).validity_evidence, decoration)
        } else {
            self.uses.raw_pack_validity(pack)?
        };
        self.guard_proofs.pack_validity.insert(pack, proof);
        Ok(proof)
    }

    pub(super) fn use_pack_evidence(&mut self, pack: UsePackId) -> Result<EvidenceId> {
        if let Some((left, right)) = self.uses.pack_parts(pack) {
            let a = self.use_pack_evidence(left)?;
            let b = self.use_pack_evidence(right)?;
            return Ok(self.uses.join(a, b));
        }

        let Some((source, start, end, decoration)) = self.uses.pack_projection(pack) else {
            return self.uses.raw_pack_evidence(pack);
        };
        if start == end {
            return Ok(self.uses.closed());
        }
        let source = *self.guard_proofs.projected_packs.get(source);
        if let ProjectionOrigin::Uniform(argument) = source.origin {
            return Ok(self.uses.join(self.uses.get(argument).evidence, decoration));
        }
        let ProjectionOrigin::Input { parent, seed } = source.origin else {
            unreachable!();
        };
        let ProjectionSequence::Pack(source_terms) = source.sequence else {
            return Err(Failure::new(
                "E_INTERNAL",
                "list metadata cannot be forwarded as a pack",
            ));
        };
        let terms = self.store.slice(source_terms, start, end);
        let term = self.store.intern(Term::Pack(terms));
        let path = if start == 0 && end == self.store.len(source_terms) {
            parent
        } else {
            self.guard_proofs
                .intern_path(InputPath::Slice(parent, start, end))
                .0
        };
        let argument = self.projected_argument(term, path, seed);
        let evidence = self.uses.get(argument).evidence;
        Ok(self.uses.join(evidence, decoration))
    }

    pub(super) fn guard_projection_pack_eligible(&mut self, pack: PackId, depth: usize) -> bool {
        if let Some((a, b)) = self.store.pack_parts(pack) {
            return self.guard_projection_pack_eligible(a, depth + 1)
                && self.guard_projection_pack_eligible(b, depth + 1);
        }
        let (array, start, end) = self.store.pack_layout(pack);
        if !self.guard_proofs.eligible_arrays.contains_key(&array) {
            let mut prefix = vec![0];
            for index in 0..self.store.pack_array_len(array) {
                let term = self.store.pack_array_element(array, index);
                let invalid = !self.guard_projection_term_eligible(term, depth + 1);
                prefix.push(prefix.last().unwrap() + usize::from(invalid));
            }
            self.guard_proofs.eligible_arrays.insert(array, prefix);
        }
        let prefix = &self.guard_proofs.eligible_arrays[&array];
        prefix[start] == prefix[end]
    }
}
