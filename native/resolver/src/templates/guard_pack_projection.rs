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

    /// The seed a pack view projects its elements and slices from, when it is
    /// a view over a projected input rather than a formed or uniform pack.
    pub(super) fn projected_pack_seed(&self, pack: UsePackId) -> Option<u32> {
        let (source, _, _, _) = self.uses.pack_projection(pack)?;
        match self.guard_proofs.projected_packs.get(source).origin {
            ProjectionOrigin::Input { seed, .. } => Some(seed),
            ProjectionOrigin::Uniform(_) => None,
        }
    }

    pub(super) fn use_element(&mut self, pack: UsePackId, index: usize) -> Option<UseId> {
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
                    .paths
                    .intern(InputPath::Element(parent, start + index))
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

    pub(super) fn use_pack_evidence(&mut self, pack: UsePackId) -> Result<EvidenceId> {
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
                .paths
                .intern(InputPath::Slice(parent, start, end))
                .0
        };
        let argument = self.projected_argument(term, path, seed);
        let evidence = self.uses.get(argument).evidence;
        Ok(self.uses.join(evidence, decoration))
    }

    pub(super) fn guard_projection_pack_eligible(&mut self, pack: PackId, depth: usize) -> bool {
        let (array, start, end) = self.store.pack_layout(pack);
        if !self.guard_proofs.eligible_arrays.contains_key(&array) {
            let mut prefix = vec![0];
            for term in self.store.pack_array(array) {
                let invalid = !self.guard_projection_term_eligible(term, depth + 1);
                prefix.push(prefix.last().unwrap() + usize::from(invalid));
            }
            self.guard_proofs.eligible_arrays.insert(array, prefix);
        }
        let prefix = &self.guard_proofs.eligible_arrays[&array];
        prefix[start] == prefix[end]
    }
}
