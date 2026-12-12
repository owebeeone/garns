//! Interned terms, canonical comparisons, shared packs and lexical environments.
use crate::declarations::model::SymbolId;
use crate::intern::{Interner, Map, map};
use crate::layers::LayerIndex;
use crate::packs::{PackWork, Packs};
use crate::*;
use std::cell::RefCell;

pub struct StoreMetrics {
    pub work: Work,
    pub sets: dependence::SetMetrics,
    pub packs: PackWork,
    pub semantic_packs: PackWork,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Environment {
    instance: Option<InstanceId>,
    parent: Option<EnvironmentId>,
    owner: Option<SymbolId>,
    bindings: Vec<(SymbolId, TermId)>,
}

pub struct Store {
    terms: Interner<Term>,
    dependent: Vec<bool>,
    replay_required: Vec<bool>,
    alias_roots: Vec<TermId>,
    semantic: super::semantic::Semantics,
    packs: Packs,
    /// Prefix counts of dependent elements, aligned with Packs' backing arrays.
    /// Slice dependence is O(1), including every tail in recursive peeling.
    pack_dependence: Vec<Vec<usize>>,
    pack_replay: Vec<Vec<usize>>,
    pack_flags: Vec<[bool; 2]>,
    environments: Interner<Environment>,
    layers: LayerIndex<TermId>,
    binding_cache: RefCell<Map<(EnvironmentId, SymbolId), Option<TermId>>>,
    instances: Interner<InstanceKey>,
    creations: Interner<Option<(CreationId, SymbolId)>>,
    signatures: Interner<super::Signature>,
    constraint_spellings: Interner<Vec<(usize, String)>>,
    signature_proofs: Interner<Vec<crate::signature::SlotProof>>,
    pub(super) signature_shapes: Vec<u32>,
    pub db: dependence::Db,
    names: Interner<String>,
    pub max_depth: usize,
    empty_environment: EnvironmentId,
    root_creation: CreationId,
    /// Matching results carry captures, so only substitution-free metadata is cached.
    categories: Vec<Option<Category>>,
}

impl Store {
    pub fn new(max_depth: usize) -> Result<Self> {
        if max_depth == 0 {
            return Err(Failure::new(
                FaultKind::Usage,
                "max-template-depth must be a positive integer",
            ));
        }
        let mut environments = Interner::default();
        let empty_environment = EnvironmentId(
            environments
                .intern(Environment {
                    instance: None,
                    parent: None,
                    owner: None,
                    bindings: Vec::new(),
                })
                .0,
        );
        let mut layers = LayerIndex::new();
        layers.add(empty_environment.0, None, false, |_| &[]);
        let mut creations = Interner::default();
        let root_creation = CreationId(creations.intern(None).0);
        Ok(Self {
            terms: Interner::default(),
            dependent: Vec::new(),
            replay_required: Vec::new(),
            alias_roots: Vec::new(),
            semantic: super::semantic::Semantics::default(),
            packs: Packs::new(),
            pack_dependence: Vec::new(),
            pack_replay: Vec::new(),
            pack_flags: Vec::new(),
            environments,
            layers,
            instances: Interner::default(),
            creations,
            signatures: Interner::default(),
            constraint_spellings: Interner::default(),
            signature_proofs: Interner::default(),
            signature_shapes: Vec::new(),
            db: dependence::Db::default(),
            names: Interner::default(),
            max_depth,
            empty_environment,
            root_creation,
            categories: Vec::new(),
            binding_cache: RefCell::new(map()),
        })
    }

    pub fn metrics(&self) -> StoreMetrics {
        StoreMetrics {
            work: self.db.metrics(),
            sets: self.db.set_metrics(),
            packs: self.pack_work(),
            semantic_packs: self.semantic_pack_work(),
        }
    }

    pub fn instance_count(&self) -> usize {
        self.instances.len()
    }

    pub fn name(&mut self, text: &str) -> NameId {
        NameId(self.names.intern(text.to_owned()).0)
    }

    pub fn name_text(&self, id: NameId) -> &str {
        self.names.get(id.0)
    }

    pub fn intern(&mut self, term: Term) -> TermId {
        let (id, fresh) = self.terms.intern(term);
        if fresh {
            let dependent = match self.terms.get(id) {
                Term::Variable { .. }
                | Term::FamilyVariable { .. }
                | Term::PendingReference { .. }
                | Term::Member { .. }
                | Term::DependentPack(_)
                | Term::PendingExpansion { .. }
                | Term::PendingApplication { .. }
                | Term::PendingValue { .. }
                | Term::PendingIndex { .. }
                | Term::PendingPackIndex { .. } => true,
                Term::Application {
                    family, arguments, ..
                } => self.contains_dependent(*family) || self.pack_is_dependent(*arguments),
                Term::Pack(pack) => self.pack_is_dependent(*pack),
                Term::Sequence { fixed, tail } => {
                    self.pack_is_dependent(*fixed)
                        || tail.is_some_and(|term| self.contains_dependent(term))
                }
                Term::FamilyView { family, .. } => self.contains_dependent(*family),
                Term::Surface(inner)
                | Term::Component {
                    definition: inner, ..
                } => self.contains_dependent(*inner),
                Term::Alias { reference, target }
                | Term::Declared {
                    reference, target, ..
                } => self.contains_dependent(*reference) || self.contains_dependent(*target),
                _ => false,
            };
            self.dependent.push(dependent);
            // Every child already has an identity. Resolve deeply nested surfaces
            // once, without an uncharged walk down the host stack.
            let category = match self.terms.get(id) {
                Term::Alias { target, .. } | Term::Surface(target) => self.category(*target),
                Term::Declared { .. } => Some(Category::Type),
                Term::Component { .. } => Some(Category::Component),
                Term::Nominal { category, .. }
                | Term::Bound { category, .. }
                | Term::Application { category, .. } => Some(*category),
                Term::Constant { .. } | Term::PendingValue { .. } | Term::PendingIndex { .. } => {
                    Some(Category::Value)
                }
                Term::Family { .. }
                | Term::FamilyView { .. }
                | Term::FamilyVariable { .. }
                | Term::PackBuiltin(_) => Some(Category::Family),
                _ => None,
            };
            self.categories.push(category);
            let replay = match self.terms.get(id) {
                Term::PendingReference { .. }
                | Term::PendingApplication { .. }
                | Term::PendingValue { .. }
                | Term::PendingIndex { .. }
                | Term::PendingPackIndex { .. }
                | Term::PendingExpansion { .. } => true,
                Term::Alias { reference, target }
                | Term::Declared {
                    reference, target, ..
                } => self.requires_replay(*reference) || self.requires_replay(*target),
                Term::Application {
                    family, arguments, ..
                } => self.requires_replay(*family) || self.pack_requires_replay(*arguments),
                Term::Pack(pack) => self.pack_requires_replay(*pack),
                Term::Sequence { fixed, tail } => {
                    self.pack_requires_replay(*fixed)
                        || tail.is_some_and(|tail| self.requires_replay(tail))
                }
                Term::Member { receiver, .. } => self.requires_replay(*receiver),
                Term::Surface(inner)
                | Term::FamilyView { family: inner, .. }
                | Term::Component {
                    definition: inner, ..
                } => self.requires_replay(*inner),
                _ => false,
            };
            self.replay_required.push(replay);
            self.alias_roots.push(match self.terms.get(id) {
                Term::Alias { target, .. } => self.unalias(*target),
                _ => TermId(id),
            });
            self.semantic
                .record(self.terms.get(id), TermId(id), &self.packs);
        }
        TermId(id)
    }

    pub fn contains_dependent(&self, term: TermId) -> bool {
        self.dependent[term.0 as usize]
    }

    /// Alias transparency is a cached ID lookup, even for a deep alias chain.
    pub fn unalias(&self, term: TermId) -> TermId {
        self.alias_roots[term.0 as usize]
    }
    pub fn requires_replay(&self, term: TermId) -> bool {
        self.replay_required[term.0 as usize]
    }

    pub fn equivalent(&self, left: TermId, right: TermId) -> bool {
        self.semantic.equal(left, right)
    }

    pub fn term(&self, id: TermId) -> &Term {
        self.terms.get(id.0)
    }

    pub fn pack(&mut self, elements: impl IntoIterator<Item = TermId>) -> PackId {
        let elements: Vec<_> = elements.into_iter().map(|id| id.0).collect();
        let mut prefix = Vec::with_capacity(elements.len() + 1);
        let mut replay = Vec::with_capacity(elements.len() + 1);
        prefix.push(0);
        replay.push(0);
        for &term in &elements {
            prefix
                .push(prefix.last().unwrap() + usize::from(self.contains_dependent(TermId(term))));
            replay.push(replay.last().unwrap() + usize::from(self.requires_replay(TermId(term))));
        }
        self.pack_dependence.push(prefix);
        self.pack_replay.push(replay);
        self.semantic.add_array(&elements);
        self.db.work().pack_elements += elements.len() as u64;
        let id = PackId(self.packs.pack(elements));
        self.sync_pack_flags();
        id
    }

    fn sync_pack_flags(&mut self) {
        use crate::packs::PackNode::*;
        while self.pack_flags.len() < self.packs.count() {
            let id = self.pack_flags.len() as u32;
            let flags = match self.packs.node(id) {
                Leaf { array, start, end } => {
                    let a = &self.pack_dependence[array as usize];
                    let b = &self.pack_replay[array as usize];
                    [
                        a[start as usize] != a[end as usize],
                        b[start as usize] != b[end as usize],
                    ]
                }
                Concat { left, right } => {
                    let a = self.pack_flags[left as usize];
                    let b = self.pack_flags[right as usize];
                    [a[0] || b[0], a[1] || b[1]]
                }
            };
            self.pack_flags.push(flags);
        }
    }
    fn pack_is_dependent(&self, pack: PackId) -> bool {
        self.pack_flags[pack.0 as usize][0]
    }
    fn pack_requires_replay(&self, pack: PackId) -> bool {
        self.pack_flags[pack.0 as usize][1]
    }
    pub fn concat(&mut self, left: PackId, right: PackId) -> PackId {
        let id = PackId(self.packs.concat(left.0, right.0));
        self.sync_pack_flags();
        id
    }
    pub fn pack_parts(&self, pack: PackId) -> Option<(PackId, PackId)> {
        match self.packs.node(pack.0) {
            crate::packs::PackNode::Concat { left, right } => Some((PackId(left), PackId(right))),
            _ => None,
        }
    }
    pub fn len(&self, pack: PackId) -> usize {
        self.packs.len(pack.0) as usize
    }
    pub fn pack_layout(&self, pack: PackId) -> (u32, usize, usize) {
        let (array, start, end) = self.packs.layout(pack.0);
        (array, start as usize, end as usize)
    }
    pub fn pack_array_len(&self, array: u32) -> usize {
        self.packs.array_len(array)
    }
    pub fn pack_array_element(&self, array: u32, index: usize) -> TermId {
        TermId(self.packs.array_element(array, index))
    }

    pub fn elements(
        &self,
        pack: PackId,
    ) -> impl ExactSizeIterator<Item = TermId> + DoubleEndedIterator + '_ {
        self.packs.iter(pack.0).map(TermId)
    }
    pub fn element(&self, pack: PackId, index: usize) -> Option<TermId> {
        self.packs.element(pack.0, index).map(TermId)
    }
    pub fn slice(&mut self, pack: PackId, start: usize, end: usize) -> PackId {
        assert!(start <= end && end <= self.len(pack));
        let id = PackId(self.packs.sub(
            pack.0,
            u32::try_from(start).expect("checked pack bound"),
            u32::try_from(end).expect("checked pack bound"),
        ));
        self.sync_pack_flags();
        id
    }

    pub fn pack_work(&self) -> crate::packs::PackWork {
        self.packs.work()
    }
    pub fn semantic_pack_work(&self) -> crate::packs::PackWork {
        self.semantic.pack_work()
    }

    pub fn pack_comparisons(&self) -> u64 {
        self.packs.comparisons
    }

    pub fn empty_environment(&self) -> EnvironmentId {
        self.empty_environment
    }

    /// Bind once, after collecting a header's bindings. Sorting costs O(n log n);
    /// defaults use the binder's hash map rather than copying a growing environment.
    pub fn environment(&mut self, bindings: Vec<(SymbolId, TermId)>) -> EnvironmentId {
        self.intern_environment(None, None, bindings)
    }

    pub fn extend_environment(
        &mut self,
        parent: EnvironmentId,
        bindings: Vec<(SymbolId, TermId)>,
    ) -> EnvironmentId {
        if bindings.is_empty() {
            return parent;
        }
        self.intern_environment(Some(parent), None, bindings)
    }

    pub fn owned_environment(
        &mut self,
        parent: EnvironmentId,
        owner: SymbolId,
        bindings: Vec<(SymbolId, TermId)>,
    ) -> EnvironmentId {
        self.intern_environment(Some(parent), Some(owner), bindings)
    }

    pub fn environment_owner(&self, environment: EnvironmentId) -> Option<SymbolId> {
        self.environments.get(environment.0).owner
    }

    fn intern_environment(
        &mut self,
        parent: Option<EnvironmentId>,
        owner: Option<SymbolId>,
        bindings: Vec<(SymbolId, TermId)>,
    ) -> EnvironmentId {
        let instance = parent.and_then(|parent| self.environment_instance(parent));
        self.intern_component_environment(parent, owner, bindings, instance)
    }

    /// Bind the selected definition's members to their actual owning component.
    pub fn component_environment(
        &mut self,
        parent: EnvironmentId,
        owner: SymbolId,
        instance: InstanceId,
    ) -> EnvironmentId {
        self.intern_component_environment(Some(parent), Some(owner), Vec::new(), Some(instance))
    }

    pub fn environment_instance(&self, environment: EnvironmentId) -> Option<InstanceId> {
        self.environments.get(environment.0).instance
    }

    fn intern_component_environment(
        &mut self,
        parent: Option<EnvironmentId>,
        owner: Option<SymbolId>,
        mut bindings: Vec<(SymbolId, TermId)>,
        instance: Option<InstanceId>,
    ) -> EnvironmentId {
        bindings.sort_unstable_by_key(|&(symbol, _)| symbol);
        assert!(bindings.windows(2).all(|pair| pair[0].0 != pair[1].0));
        let (id, fresh) = self.environments.intern(Environment {
            instance,
            parent,
            owner,
            bindings,
        });
        if fresh {
            let environments = &self.environments;
            let entry = environments.get(id);
            let work = self.layers.add(
                id,
                entry.parent.map(|parent| parent.0),
                !entry.bindings.is_empty(),
                |layer| &environments.get(layer).bindings,
            );
            self.db.work().environment_steps += work;
        }
        EnvironmentId(id)
    }

    /// The nearest binding of `symbol` visible from `environment`, as a walk over parent
    /// layers finds it. A first lookup searches at most one leaf layer and one trie map,
    /// whatever the shape of the environment tree; the answer is cached for the queried
    /// environment.
    pub fn binding(&self, environment: EnvironmentId, symbol: SymbolId) -> Option<TermId> {
        if let Some(&cached) = self.binding_cache.borrow().get(&(environment, symbol)) {
            return cached;
        }
        let (found, work) = self.layers.find(environment.0, symbol, |layer| {
            &self.environments.get(layer).bindings
        });
        let result = found.map(|(term, _)| term);
        self.binding_cache
            .borrow_mut()
            .insert((environment, symbol), result);
        self.db.work().environment_steps += work + 1;
        result
    }

    /// Live environment lookup state: index nodes and entries, and cached answers.
    pub fn environment_lookup_state(&self) -> u64 {
        self.layers.storage() + self.binding_cache.borrow().len() as u64
    }

    pub fn bindings(&self, environment: EnvironmentId) -> &[(SymbolId, TermId)] {
        &self.environments.get(environment.0).bindings
    }

    pub fn parent_environment(&self, environment: EnvironmentId) -> Option<EnvironmentId> {
        self.environments.get(environment.0).parent
    }

    pub fn instance(&mut self, key: InstanceKey) -> InstanceId {
        let (id, fresh) = self.instances.intern(key);
        self.db.work().instances += u64::from(fresh);
        InstanceId(id)
    }

    pub fn instance_key(&self, id: InstanceId) -> InstanceKey {
        *self.instances.get(id.0)
    }

    pub fn root_creation(&self) -> CreationId {
        self.root_creation
    }

    /// Persistent creation paths: extending a path never copies its ancestors.
    pub fn creation_sites(&self, creation: CreationId) -> impl Iterator<Item = SymbolId> + '_ {
        std::iter::successors(Some(creation), |id| {
            self.creations.get(id.0).map(|(parent, _)| parent)
        })
        .filter_map(|id| self.creations.get(id.0).map(|(_, site)| site))
    }

    pub fn creation(&mut self, parent: CreationId, site: SymbolId) -> CreationId {
        CreationId(self.creations.intern(Some((parent, site))).0)
    }

    pub fn signature(&mut self, signature: super::Signature) -> SignatureId {
        let (id, fresh) = self.signatures.intern(signature);
        if fresh {
            let proof = self
                .signatures
                .get(id)
                .formals
                .iter()
                .map(|formal| match formal.slot {
                    super::Slot::Pack => crate::signature::SlotProof::Pack,
                    super::Slot::Fixed {
                        domain,
                        constraint,
                        default,
                        family,
                    } => crate::signature::SlotProof::Fixed {
                        domain,
                        constraint: constraint.map(|term| {
                            formal.constraint_spelling.map_or(
                                crate::signature::ConstraintProof::Term(term),
                                crate::signature::ConstraintProof::Spelling,
                            )
                        }),
                        defaulted: default.is_some(),
                        family: family.map(|signature| self.signature_shapes[signature.0 as usize]),
                    },
                })
                .collect();
            self.signature_shapes
                .push(self.signature_proofs.intern(proof).0);
        }
        SignatureId(id)
    }

    pub fn signature_of(&self, id: SignatureId) -> &super::Signature {
        self.signatures.get(id.0)
    }

    /// H2 uses exact token spelling rather than semantic constraint equality.
    pub fn constraint_spelling(&mut self, tokens: Vec<(usize, String)>) -> ConstraintId {
        ConstraintId(self.constraint_spellings.intern(tokens).0)
    }

    pub fn category(&self, id: TermId) -> Option<Category> {
        self.categories[id.0 as usize]
    }

    pub fn frame(&mut self, depth: usize) -> Result<()> {
        self.db.work().frames += 1;
        if depth >= self.max_depth {
            return Err(Failure::new(
                FaultKind::Limit,
                format!(
                    "template resolution exceeds limit {}; use --max-template-depth to increase it",
                    self.max_depth
                ),
            ));
        }
        Ok(())
    }
}
