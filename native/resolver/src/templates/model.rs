//! Interned semantic identities. Child terms and pack slices are IDs, so neither
//! equality nor hashing recursively walks an instance's arguments (R1).

use crate::declarations::model::{Id, SymbolId};
use crate::intern::{Interner, Map, map};
use crate::packs::Packs;
use std::cell::{Cell, RefCell};

macro_rules! ids {
    ($($name:ident;)*) => {$(
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
        pub struct $name(pub(super) u32);
    )*};
}

ids! { TermId; PackId; EnvironmentId; InstanceId; CreationId; SignatureId; ConstraintId; }

/// The category of an already-formed argument. A family and an applied module have
/// different categories even when an empty application can complete its defaults.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Category {
    Type,
    Intent,
    Target,
    Policy,
    Component,
    Value,
    Record,
    Role,
    Projection,
    Order,
    Fields,
    Assignments,
    Module,
    Family,
    Concept,
}

/// A scalar formal's admission domain. Constraints and nested family signatures
/// are checked by the same admission service for explicit and captured elements.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Domain(u32);

impl Domain {
    pub const ANY: Self = Self((1 << 15) - 1);

    pub const fn only(category: Category) -> Self {
        Self(1 << category as u32)
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn accepts(self, category: Category) -> bool {
        self.0 & (1 << category as u32) != 0
    }

    pub fn includes(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

/// Constants are supplied by the constant evaluator as interned value IDs. No
/// machine-sized integer or source spelling is used as their semantic identity.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ConstantId(pub u32);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PackBuiltin {
    Length,
    Element,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Term {
    /// A selected component has its own identity; its applied definition is not
    /// interchangeable with that component or another creation of it.
    Component {
        instance: InstanceId,
        definition: TermId,
    },
    Alias {
        reference: TermId,
        target: TermId,
    },
    Declared {
        reference: TermId,
        target: TermId,
        transparent: bool,
    },
    Surface(TermId),
    /// A selected field keeps its canonical declaration and exact role owner.
    ContextualField {
        referent: TermId,
        owner: TermId,
    },
    /// The identity-role constraint is contextual to its actual target input.
    IdentityRole {
        owner: TermId,
    },
    PackBuiltin(PackBuiltin),
    Nominal {
        symbol: SymbolId,
        category: Category,
    },
    Bound {
        symbol: SymbolId,
        environment: EnvironmentId,
        category: Category,
    },
    Constant {
        value: ConstantId,
        ty: TermId,
    },
    Variable {
        symbol: SymbolId,
        domain: Domain,
    },
    FamilyVariable {
        symbol: SymbolId,
        signature: SignatureId,
    },
    Family {
        symbol: SymbolId,
        environment: EnvironmentId,
        signature: SignatureId,
    },
    FamilyView {
        family: TermId,
        formal: SymbolId,
        signature: SignatureId,
        environment: EnvironmentId,
    },
    Application {
        family: TermId,
        arguments: PackId,
        category: Category,
    },
    Member {
        receiver: TermId,
        name: String,
    },
    Pack(PackId),
    /// Pattern sequence: fixed elements and at most one trailing pack variable.
    Sequence {
        fixed: PackId,
        tail: Option<TermId>,
    },
    /// An unapplied pack formal. It has unknown length, never length zero.
    DependentPack(SymbolId),
    PendingApplication {
        family: TermId,
        segments: Vec<super::Segment>,
    },
    PendingReference {
        syntax: u32,
        steps: u32,
        template: TermId,
    },
    PendingExpansion {
        syntax: u32,
        environment: EnvironmentId,
    },
    PendingValue {
        syntax: u32,
        environment: EnvironmentId,
    },
    PendingIndex {
        receiver: TermId,
        index: TermId,
    },
    PendingPackIndex {
        syntax: u32,
        environment: EnvironmentId,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InstanceKey {
    pub declaration: SymbolId,
    pub environment: EnvironmentId,
    pub creation: CreationId,
    pub surface: bool,
    pub role_owner: Option<InstanceId>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Environment {
    instance: Option<InstanceId>,
    parent: Option<EnvironmentId>,
    owner: Option<SymbolId>,
    bindings: Vec<(SymbolId, TermId)>,
}

/// Indexed lookup over interned environment layers (convergence review F2), shared by
/// semantic and use environments: a persistent lookup map per layer, as that review's
/// second approach proposes.
///
/// A layer with bindings starts as a leaf whose own bindings are searched directly.
/// When a binding layer first extends it, directly or through layers without bindings,
/// the leaf is mapped: its map is its base's map with its own bindings added by path
/// copying in a radix trie of fixed depth over symbol IDs. A leaf's base is always
/// mapped or absent, so a lookup searches at most one leaf and one map, whatever the
/// shape of the environment tree. Side branches of any length, under the newest layer
/// or behind it, never lengthen another layer's lookup, and nothing is ever moved.
///
/// Each binding of a mapped layer costs one entry and `LEVELS` node copies, so
/// construction and retained state are linear. A map never changes once made, so an
/// environment ID keeps its meaning, and every answer is the parent walk's: the
/// nearest binding of the symbol on the layer's ancestor path. No layer copies an
/// earlier layer's bindings; maps share every node they do not change.
pub(super) struct LayerIndex<V> {
    places: Vec<Place>,
    /// Trie nodes, `FANOUT` slots each: node indices, or entry indices at the last level.
    nodes: Vec<[u32; FANOUT]>,
    /// The bindings of mapped layers: the bound value and the binding layer.
    entries: Vec<(V, u32)>,
}

#[derive(Clone, Copy)]
enum Place {
    /// A layer without bindings sees what its nearest binding ancestor sees.
    Through(Option<u32>),
    /// A binding layer that no binding layer extends yet, and its nearest binding ancestor.
    Leaf(Option<u32>),
    /// A binding layer and the root of its map.
    Mapped(u32),
}

const FANOUT: usize = 16;
const DIGIT_BITS: u32 = 4;
/// Enough four-bit digits for every 32-bit symbol ID, so no map ever grows deeper.
const LEVELS: usize = 8;
const EMPTY: u32 = u32::MAX;

/// Comparisons made by a binary search over `length` sorted items.
fn probes(length: usize) -> u64 {
    u64::from(usize::BITS - length.leading_zeros())
}

/// The trie slot of `symbol` at `level`, most significant digit first.
fn digit(symbol: SymbolId, level: usize) -> usize {
    let key = u32::try_from(symbol.index()).expect("symbol IDs fit in u32");
    ((key >> (DIGIT_BITS * (LEVELS - 1 - level) as u32)) & (FANOUT as u32 - 1)) as usize
}

impl<V: Copy> LayerIndex<V> {
    pub(super) fn new() -> Self {
        Self {
            places: Vec::new(),
            nodes: Vec::new(),
            entries: Vec::new(),
        }
    }

    /// Trie nodes and entries held: the retained index state.
    pub(super) fn retained(&self) -> u64 {
        (self.nodes.len() + self.entries.len()) as u64
    }

    /// Indexes the layer just interned as `layer`; `local` gives an earlier layer's own
    /// bindings. Returns the work done, including mapping a leaf it extends.
    pub(super) fn add<'a>(
        &mut self,
        layer: u32,
        parent: Option<u32>,
        binds: bool,
        local: impl Fn(u32) -> &'a [(SymbolId, V)],
    ) -> u64
    where
        V: 'a,
    {
        assert_eq!(
            layer as usize,
            self.places.len(),
            "layers are indexed in interning order"
        );
        let base = parent.and_then(|parent| self.nearest(parent));
        if !binds {
            self.places.push(Place::Through(base));
            return 1;
        }
        let mut work = 1;
        if let Some(base) = base
            && let Place::Leaf(_) = self.places[base as usize]
        {
            work += self.map(base, local(base));
        }
        self.places.push(Place::Leaf(base));
        work
    }

    fn nearest(&self, layer: u32) -> Option<u32> {
        match self.places[layer as usize] {
            Place::Through(nearest) => nearest,
            Place::Leaf(_) | Place::Mapped(_) => Some(layer),
        }
    }

    /// Maps a leaf: its base's map with its own bindings added.
    fn map(&mut self, layer: u32, bindings: &[(SymbolId, V)]) -> u64 {
        let Place::Leaf(base) = self.places[layer as usize] else {
            unreachable!("only a leaf is mapped");
        };
        let mut root = match base.map(|base| self.places[base as usize]) {
            None => EMPTY,
            Some(Place::Mapped(root)) => root,
            Some(_) => unreachable!("a leaf's base is mapped when the leaf is made"),
        };
        for &(symbol, value) in bindings {
            let entry = u32::try_from(self.entries.len()).expect("index entries fit in u32");
            self.entries.push((value, layer));
            root = self.insert(root, symbol, entry);
        }
        self.places[layer as usize] = Place::Mapped(root);
        1 + bindings.len() as u64 * (1 + 2 * LEVELS as u64)
    }

    /// The map `root` with `symbol` bound to `entry`, copying only the nodes on its path.
    fn insert(&mut self, root: u32, symbol: SymbolId, entry: u32) -> u32 {
        let mut path = [EMPTY; LEVELS];
        let mut node = root;
        for (level, step) in path.iter_mut().enumerate() {
            *step = node;
            if node != EMPTY {
                node = self.nodes[node as usize][digit(symbol, level)];
            }
        }
        let mut child = entry;
        for level in (0..LEVELS).rev() {
            let mut copy = if path[level] == EMPTY {
                [EMPTY; FANOUT]
            } else {
                self.nodes[path[level] as usize]
            };
            copy[digit(symbol, level)] = child;
            child = u32::try_from(self.nodes.len()).expect("index nodes fit in u32");
            self.nodes.push(copy);
        }
        child
    }

    /// The nearest binding of `symbol` visible from `layer`, with the layer that binds
    /// it, and the work done: layers searched, comparisons and trie nodes visited.
    pub(super) fn find<'a>(
        &self,
        layer: u32,
        symbol: SymbolId,
        local: impl Fn(u32) -> &'a [(SymbolId, V)],
    ) -> (Option<(V, u32)>, u64)
    where
        V: 'a,
    {
        let mut current = self.nearest(layer);
        let mut steps = 0;
        while let Some(at) = current {
            steps += 1;
            match self.places[at as usize] {
                Place::Leaf(base) => {
                    let bindings = local(at);
                    steps += probes(bindings.len());
                    if let Ok(index) = bindings.binary_search_by_key(&symbol, |&(key, _)| key) {
                        return (Some((bindings[index].1, at)), steps);
                    }
                    current = base;
                }
                Place::Mapped(root) => {
                    let mut node = root;
                    for level in 0..LEVELS {
                        if node == EMPTY {
                            break;
                        }
                        steps += 1;
                        node = self.nodes[node as usize][digit(symbol, level)];
                    }
                    if node == EMPTY {
                        return (None, steps);
                    }
                    return (Some(self.entries[node as usize]), steps);
                }
                Place::Through(_) => {
                    unreachable!("lookups visit binding layers only");
                }
            }
        }
        (None, steps)
    }
}

#[derive(Default, Clone, Debug)]
pub struct Counters {
    pub constraint_pairs: u64,
    pub constraint_members: u64,
    pub validity_nodes: u64,
    pub causal_value_nodes: u64,
    pub terms: u64,
    pub environments: u64,
    pub instances: u64,
    pub bindings: u64,
    pub expansion_elements: u64,
    pub pack_elements: u64,
    pub source_cache_entries: u64,
    pub source_alias_bodies: u64,
    pub source_alias_projections: u64,
    pub source_alias_projection_nodes: u64,
    pub source_syntax_entries: u64,
    pub source_peak_dependency_keys: u64,
    pub pattern_steps: u64,
    /// Authoritative selection work, separate from ordinary matching and ordering.
    pub selection_records: u64,
    pub selection_candidates: u64,
    pub selection_causes: u64,
    pub selection_paths: u64,
    /// Requests to project an input path or an interned canonical recipe.
    pub selection_projections: u64,
    pub retained_tasks: u64,
    pub retained_runs: u64,
    pub retained_concept_bodies: u64,
    pub retained_concept_requests: u64,
    pub retained_expression_tasks: u64,
    pub retained_scalar_operators: u64,
    pub retained_scalar_source_visits: u64,
    pub retained_boolean_operands: u64,
    pub retained_operator_nodes: u64,
    pub retained_operator_lookups: u64,
    pub retained_plan_entries: u64,
    pub retained_plan_lookups: u64,
    pub retained_preflight_requests: u64,
    pub retained_preflight_headers: u64,
    pub retained_preflight_edges: u64,
    pub retained_preflight_propagations: u64,
    pub retained_failure_recipe_visits: u64,
    pub retained_preflight_nodes: Cell<u64>,
    pub retained_child_requests: u64,
    pub retained_context_limits: u64,
    pub retained_set_node_visits: u64,
    pub retained_set_nodes: u64,
    pub retained_set_unions: u64,
    pub retained_set_lookups: u64,
    pub retained_set_iterations: u64,
    pub retained_set_conversions: u64,
    pub retained_max_depth: u64,
    pub retained_supports: u64,
    pub support_formation_slots: u64,
    pub support_rebase_slots: u64,
    /// I6b: child atoms with structural paths rebased into a composing parent.
    pub support_structural_atoms: u64,
    /// Deferred compositions created (one O(1) node per composing probe).
    pub composition_deferred: u64,
    /// M1: member-of-application calls evaluated inside a retained graph.
    pub retained_member_calls: u64,
    /// M1: root member reads run as one retained graph.
    pub retained_member_roots: u64,
    /// M1b: member reads on captured module formals (`Head.Key`) in a graph.
    pub retained_formal_member_reads: u64,
    /// M1b: root application selections deferred into their member graph.
    pub retained_deferred_selections: u64,
    /// M3: slot and signature dependencies computed as graph nodes.
    pub retained_slot_nodes: u64,
    pub retained_signature_nodes: u64,
    /// M4: argument and default values formed by graph requests.
    pub retained_argument_values: u64,
    pub retained_default_values: u64,
    /// M4b: written constructor arguments bound by graph requests.
    pub retained_constructor_values: u64,
    /// Root-summary nodes visited; each recipe and set node is summarized once.
    pub composition_root_visits: u64,
    /// Deferred compositions materialized by a consumer that needs atoms.
    pub composition_materializations: u64,
    pub projection_path_steps: u64,
    pub composition_summary_steps: u64,
    pub pack_summary_nodes: u64,
    pub reporting_roots: u64,
    pub reporting_nodes: std::cell::Cell<u64>,
    pub reporting_path_steps: std::cell::Cell<u64>,
    /// Child atoms enumerated while materializing deferred compositions.
    pub composition_materialized_atoms: u64,
    pub composition_map_steps: u64,
    pub composition_map_hashing: u64,
    pub composition_map_comparisons: u64,
    pub composition_map_descriptors: u64,
    pub composition_map_segments: u64,
    pub composition_map_hits: u64,
    pub composition_map_entries: u64,
    pub support_interface_visits: u64,
    pub retained_publication_rows: u64,
    pub retained_polls: u64,
    pub retained_requests: u64,
    pub retained_join_slots: u64,
    pub retained_notifications: u64,
    pub retained_stall_passes: u64,
    pub retained_stall_graph_visits: u64,
    pub retained_peak_live_tasks: u64,
    pub retained_defaults: u64,
    pub retained_admissions: u64,
    pub retained_replays: u64,
    pub retained_guards: u64,
    pub retained_entry_requirements: u64,
    pub retained_fallback_requirements: u64,
    pub retained_markers: u64,
    pub retained_bindings: u64,
    pub recipe_abstractions: u64,
    pub recipe_instantiations: u64,
    pub ordering_pairs: u64,
    pub normalization_steps: u64,
    pub frames: u64,
    /// Semantic environment lookup work, the counterpart of `Uses::environment_steps`:
    /// per interned layer its index update, including the entries and trie node copies
    /// of a leaf it maps; per uncached lookup the layers searched, comparisons and trie
    /// nodes visited, and the cached answer.
    pub environment_steps: Cell<u64>,
}

/// A semantic failure. The syntax adapter supplies the source position and notes.
/// Resource failures must propagate through substitution, never reject a candidate.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
}

impl Failure {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

pub type Result<T> = std::result::Result<T, Failure>;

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
    pub(super) signatures: Interner<super::Signature>,
    constraint_spellings: Interner<Vec<(usize, String)>>,
    pub(super) signature_proofs: Interner<Vec<super::binding::SlotProof>>,
    pub(super) signature_shapes: Vec<u32>,
    pub counters: Counters,
    pub max_depth: usize,
    empty_environment: EnvironmentId,
    root_creation: CreationId,
    /// Matching results carry captures, so only substitution-free metadata is cached.
    pub(super) categories: Map<TermId, Option<Category>>,
}

impl Store {
    pub fn new(max_depth: usize) -> Result<Self> {
        if max_depth == 0 {
            return Err(Failure::new(
                "E_USAGE",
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
            counters: Counters::default(),
            max_depth,
            empty_environment,
            root_creation,
            categories: map(),
            binding_cache: RefCell::new(map()),
        })
    }

    pub fn intern(&mut self, term: Term) -> TermId {
        let (id, fresh) = self.terms.intern(term);
        self.counters.terms += u64::from(fresh);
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
                Term::ContextualField { referent, owner } => {
                    self.contains_dependent(*referent) || self.contains_dependent(*owner)
                }
                Term::IdentityRole { owner } => self.contains_dependent(*owner),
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
                Term::ContextualField { referent, owner } => {
                    self.requires_replay(*referent) || self.requires_replay(*owner)
                }
                Term::IdentityRole { owner } => self.requires_replay(*owner),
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
        self.counters.pack_elements += elements.len() as u64;
        let id = PackId(self.packs.pack(elements));
        self.sync_pack_flags();
        id
    }

    fn sync_pack_flags(&mut self) {
        use crate::packs::PackNode::*;
        while self.pack_flags.len() < self.packs.count() {
            self.counters.pack_summary_nodes += 1;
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
    pub(super) fn pack_parts(&self, pack: PackId) -> Option<(PackId, PackId)> {
        match self.packs.node(pack.0) {
            crate::packs::PackNode::Concat { left, right } => Some((PackId(left), PackId(right))),
            _ => None,
        }
    }
    pub fn len(&self, pack: PackId) -> usize {
        self.packs.len(pack.0) as usize
    }
    pub(super) fn pack_layout(&self, pack: PackId) -> (u32, usize, usize) {
        let (array, start, end) = self.packs.layout(pack.0);
        (array, start as usize, end as usize)
    }
    pub(super) fn pack_array_len(&self, array: u32) -> usize {
        self.packs.array_len(array)
    }
    pub(super) fn pack_array_element(&self, array: u32, index: usize) -> TermId {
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
        self.counters.environments += u64::from(fresh);
        if fresh {
            let environments = &self.environments;
            let entry = environments.get(id);
            let work = self.layers.add(
                id,
                entry.parent.map(|parent| parent.0),
                !entry.bindings.is_empty(),
                |layer| &environments.get(layer).bindings,
            );
            let steps = &self.counters.environment_steps;
            steps.set(steps.get() + work);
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
        let steps = &self.counters.environment_steps;
        steps.set(steps.get() + work + 1);
        result
    }

    /// Retained environment lookup state: index nodes and entries, and cached answers.
    pub fn environment_lookup_state(&self) -> u64 {
        self.layers.retained() + self.binding_cache.borrow().len() as u64
    }

    pub fn bindings(&self, environment: EnvironmentId) -> &[(SymbolId, TermId)] {
        &self.environments.get(environment.0).bindings
    }

    pub fn parent_environment(&self, environment: EnvironmentId) -> Option<EnvironmentId> {
        self.environments.get(environment.0).parent
    }

    pub fn instance(&mut self, key: InstanceKey) -> InstanceId {
        let (id, fresh) = self.instances.intern(key);
        self.counters.instances += u64::from(fresh);
        InstanceId(id)
    }

    pub fn instance_key(&self, id: InstanceId) -> InstanceKey {
        *self.instances.get(id.0)
    }

    pub fn root_creation(&self) -> CreationId {
        self.root_creation
    }

    /// Persistent creation paths: extending a path never copies its ancestors.
    pub(crate) fn creation_sites(
        &self,
        creation: CreationId,
    ) -> impl Iterator<Item = SymbolId> + '_ {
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
                    super::Slot::Pack => super::binding::SlotProof::Pack,
                    super::Slot::Fixed {
                        domain,
                        constraint,
                        default,
                        family,
                    } => super::binding::SlotProof::Fixed {
                        domain,
                        constraint: constraint.map(|term| {
                            formal.constraint_spelling.map_or(
                                super::binding::ConstraintProof::Term(term),
                                super::binding::ConstraintProof::Spelling,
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

    pub fn category(&mut self, id: TermId) -> Option<Category> {
        let id = self.unalias(id);
        if let Some(&category) = self.categories.get(&id) {
            return category;
        }
        if let Term::Surface(inner) = *self.term(id) {
            let category = self.category(inner);
            self.categories.insert(id, category);
            return category;
        }
        let category = match self.term(id) {
            Term::Declared { .. } => Some(Category::Type),
            Term::ContextualField { .. } | Term::IdentityRole { .. } => Some(Category::Role),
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
        self.categories.insert(id, category);
        category
    }

    pub(super) fn frame(&mut self, depth: usize) -> Result<()> {
        self.counters.frames += 1;
        if depth >= self.max_depth {
            return Err(Failure::new(
                "E_ALIAS_LIMIT",
                format!(
                    "template resolution exceeds limit {}; use --max-template-depth to increase it",
                    self.max_depth
                ),
            ));
        }
        Ok(())
    }
}
