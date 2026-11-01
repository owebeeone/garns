//! Reusable guard causes are recipes over a completed instance's input facets.
//! Probe-local tokens are discarded; each caller supplies its own use evidence.
use super::guard_pack_projection::ProjectionPack;
use super::guard_projection::{InputPath, ProjectionCaller, ProjectionEnvironment, ProjectionSeed};
use super::recipe_sets::{Atom, Metrics as SetMetrics, RecipeSets, SetId, SetNode};
use super::reference_uses::{UseContext, UseFailure};
use super::resolve::Memo;
use super::uses::{ArgumentUse, Evidence, EvidenceId, SiteId, Token, UseEnvironmentId, UseId};
use super::*;
use crate::declarations::model::{Diagnostic, Id, SymbolId};
use crate::intern::{Interner, Map, map};
use garns_syntax::Value;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Facet {
    Value,
    Kind,
    Type,
    Validity,
    Shape,
    Member,
}
impl Facet {
    /// The argument-use property this facet names. Every consumer projects a facet
    /// through this one exhaustive match (ledger row P3-012), so no facet can fall into
    /// another property's evidence.
    pub(super) fn project(self, argument: &ArgumentUse) -> EvidenceId {
        match self {
            Facet::Value => argument.evidence,
            Facet::Kind => argument.kind_evidence,
            Facet::Type => argument.type_evidence,
            Facet::Validity => argument.validity_evidence,
            Facet::Shape => argument.shape_evidence,
            Facet::Member => argument.member_evidence,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct RecipeId(u32);
impl RecipeId {
    pub(super) fn from_index(index: u32) -> Self { Self(index) }
    pub(super) fn index(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Recipe {
    Closed,
    Input(u32, Facet),
    Join(RecipeId, RecipeId),
    Set(SetId),
    /// A deferred support composition: the shared child recipe and the context
    /// it is composed in. It denotes exactly what eager composition returns.
    Composed(u32),
}

/// The prepared-support context of a deferred composition. Ids only; every
/// referenced table is append-only, so the context stays valid.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Composition {
    pub inner: RecipeId,
    pub primary: SymbolId,
    pub token: Token,
    pub environment: UseEnvironmentId,
    pub semantic: EnvironmentId,
    pub site: SiteId,
    pub parent_seed: u32,
}

pub(super) struct GuardProofs {
    nodes: Interner<Recipe>,
    sets: RecipeSets,
    input_sets: Map<RecipeId, SetId>,
    root_sets: Map<SetId, bool>,
    pub(super) compositions: Interner<Composition>,
    lazy: Map<RecipeId, bool>,
    pub(super) set_summaries: Map<SetId, std::rc::Rc<Summary>>,
    pub(super) recipe_summaries: Map<RecipeId, std::rc::Rc<Summary>>,
    cache: Map<(SymbolId, EnvironmentId), Memo<RecipeId>>,
    pub(super) paths: Interner<InputPath>,
    pub(super) projections: Interner<ProjectionEnvironment>,
    pub(super) seeds: Vec<ProjectionSeed>,
    pub(super) eligible_terms: Map<TermId, bool>,
    pub(super) eligible_environments: Map<EnvironmentId, bool>,
    pub(super) member_environments: Map<TermId, Option<EnvironmentId>>,
    pub(super) projected_inputs: Map<(u32, UseEnvironmentId, EnvironmentId, Token), UseId>,
    pub(super) projected_packs: Interner<ProjectionPack>,
    pub(super) eligible_arrays: Map<u32, Vec<usize>>,
    pub(super) element_terms: Map<(TermId, usize), TermId>,
    pub(super) guard_sites: Map<SymbolId, Map<usize, ()>>,
    pub(super) fallback_arguments: Map<(TermId, SiteId, EvidenceId), UseId>,
    pub(super) condition_proofs: Map<
        (usize, crate::declarations::model::ScopeId, EnvironmentId),
        Memo<(Option<bool>, RecipeId)>,
    >,
}
impl Default for GuardProofs {
    fn default() -> Self {
        let mut nodes = Interner::default();
        nodes.intern(Recipe::Closed);
        Self {
            nodes,
            sets: RecipeSets::default(),
            input_sets: map(),
            root_sets: map(),
            compositions: Interner::default(),
            lazy: map(),
            set_summaries: map(),
            recipe_summaries: map(),
            cache: map(),
            paths: Interner::default(),
            projections: Interner::default(),
            seeds: Vec::new(),
            eligible_terms: map(),
            eligible_environments: map(),
            member_environments: map(),
            projected_inputs: map(),
            projected_packs: Interner::default(),
            eligible_arrays: map(),
            element_terms: map(),
            guard_sites: map(),
            fallback_arguments: map(),
            condition_proofs: map(),
        }
    }
}
impl GuardProofs {
    /// Read-only canonical DAG inspection for replay evidence; never evaluates a cause.
    pub(super) fn recipe_node(&self, recipe: RecipeId) -> Recipe {
        *self.nodes.get(recipe.0)
    }
    pub(super) fn closed_recipe(&self) -> RecipeId {
        RecipeId(0)
    }
    pub(super) fn set_metrics(&self) -> SetMetrics {
        self.sets.metrics
    }
    /// Shared-node observer access; callers must memoize SetIds rather than
    /// flattening a set separately for every retained recipe.
    pub(super) fn set_node(&self, set: SetId) -> SetNode {
        self.sets.node(set)
    }
    pub(super) fn set_len(&self, set: SetId) -> u32 {
        self.sets.len(set)
    }
    pub(super) fn set_contains(&mut self, set: SetId, atom: Atom) -> bool {
        self.sets.contains(set, atom)
    }
    pub(super) fn recipe_from_set(&mut self, set: SetId) -> RecipeId {
        if self.sets.len(set) == 0 {
            return self.closed_recipe();
        }
        let recipe = RecipeId(self.nodes.intern(Recipe::Set(set)).0);
        self.input_sets.insert(recipe, set);
        recipe
    }
    /// Convert each old DAG node once. The explicit postorder stack is bounded
    /// by live DAG depth, never by the Rust call stack.
    pub(super) fn recipe_set(&mut self, recipe: RecipeId) -> SetId {
        let mut pending = vec![(recipe, false)];
        while let Some((current, ready)) = pending.pop() {
            self.sets.metrics.recipe_conversions += 1;
            if self.input_sets.contains_key(&current) {
                continue;
            }
            let set = match self.recipe_node(current) {
                Recipe::Closed => self.sets.empty(),
                Recipe::Input(path, facet) => self.sets.singleton(Atom { path, facet }),
                Recipe::Set(set) => set,
                Recipe::Composed(_) => {
                    unreachable!("deferred composition is materialized before set conversion")
                }
                Recipe::Join(left, right) => {
                    if !ready {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                        continue;
                    }
                    self.sets
                        .union(self.input_sets[&left], self.input_sets[&right])
                }
            };
            self.input_sets.insert(current, set);
        }
        self.input_sets[&recipe]
    }
    /// Certify the composition boundary without scanning a shared suffix again
    /// for each parent. General recipes remain valid outside this fast path.
    /// Every atom of a set, in cursor order.
    pub(super) fn set_atoms(&mut self, set: SetId) -> Vec<Atom> {
        let mut atoms = Vec::new();
        let mut cursor = self.sets.cursor(set);
        while let Some(atom) = self.sets.next(&mut cursor) {
            atoms.push(atom);
        }
        atoms
    }
    /// The root symbol of a path, and whether any structural step lies above it.
    pub(super) fn path_root(&self, mut path: u32) -> (SymbolId, bool) {
        let mut structural = false;
        loop {
            match *self.paths.get(path) {
                InputPath::Root(symbol) => {
                    return (symbol, structural);
                }
                InputPath::Binding(parent, _)
                | InputPath::Element(parent, _)
                | InputPath::Slice(parent, _, _)
                | InputPath::Argument(parent, _)
                | InputPath::Family(parent)
                | InputPath::Target(parent)
                | InputPath::Reference(parent)
                | InputPath::Surface(parent) => {
                    structural = true;
                    path = parent;
                }
            }
        }
    }
    pub(super) fn recipe_root_only(&mut self, recipe: RecipeId) -> bool {
        if self.contains_deferred(recipe) {
            return false;
        }
        let set = self.recipe_set(recipe);
        let mut pending = vec![(set, false)];
        while let Some((current, ready)) = pending.pop() {
            self.sets.metrics.node_visits += 1;
            if self.root_sets.contains_key(&current) {
                continue;
            }
            let root_only = match self.sets.node(current) {
                SetNode::Empty => true,
                SetNode::Atom(atom) => matches!(self.paths.get(atom.path), InputPath::Root(_)),
                SetNode::Branch { left, right, .. } => {
                    if !ready {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                        continue;
                    }
                    self.root_sets[&left] && self.root_sets[&right]
                }
            };
            self.root_sets.insert(current, root_only);
        }
        self.root_sets[&set]
    }
    /// Simultaneous substitution: remove matching original atoms first, then
    /// union replacements. Newly introduced atoms are never substituted again.
    /// Unmentioned atoms require the caller's certified ambient identity rule.
    pub(super) fn rebase_recipe(
        &mut self,
        recipe: RecipeId,
        substitutions: &[(Atom, RecipeId)],
    ) -> RecipeId {
        let original = self.recipe_set(recipe);
        let mut remainder = original;
        let mut replacements = self.sets.empty();
        for &(atom, replacement) in substitutions {
            if self.sets.contains(original, atom) {
                remainder = self.sets.remove(remainder, atom);
                let replacement = self.recipe_set(replacement);
                replacements = self.sets.union(replacements, replacement);
            }
        }
        let set = self.sets.union(remainder, replacements);
        self.recipe_from_set(set)
    }
    /// Whether the recipe DAG holds a deferred composition (memoized per node).
    pub(super) fn contains_deferred(&mut self, recipe: RecipeId) -> bool {
        let mut pending = vec![(recipe, false)];
        while let Some((current, ready)) = pending.pop() {
            if self.lazy.contains_key(&current) {
                continue;
            }
            let lazy = match self.recipe_node(current) {
                Recipe::Closed | Recipe::Input(..) | Recipe::Set(_) => false,
                Recipe::Composed(_) => true,
                Recipe::Join(left, right) => {
                    if !ready {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                        continue;
                    }
                    self.lazy[&left] || self.lazy[&right]
                }
            };
            self.lazy.insert(current, lazy);
        }
        self.lazy[&recipe]
    }
    pub(super) fn composed(&mut self, composition: Composition) -> RecipeId {
        let id = self.compositions.intern(composition).0;
        RecipeId(self.nodes.intern(Recipe::Composed(id)).0)
    }
    pub(super) fn composition(&self, id: u32) -> Composition {
        *self.compositions.get(id)
    }
    /// Record a deferred composition's materialized set.
    pub(super) fn materialized(&mut self, recipe: RecipeId, set: SetId) {
        self.input_sets.insert(recipe, set);
    }
    pub(super) fn materialized_set(&self, recipe: RecipeId) -> Option<SetId> {
        self.input_sets.get(&recipe).copied()
    }
    /// A set's composition summary, memoized per shared set node.
    pub(super) fn set_summary(&mut self, set: SetId, visits: &mut u64) -> std::rc::Rc<Summary> {
        let mut pending = vec![(set, false)];
        while let Some((current, ready)) = pending.pop() {
            if self.set_summaries.contains_key(&current) {
                continue;
            }
            *visits += 1;
            let summary = match self.sets.node(current) {
                SetNode::Empty => Summary::default(),
                SetNode::Atom(atom) => self.atom_summary(atom),
                SetNode::Branch { left, right, .. } => {
                    if !ready {
                        pending.push((current, true));
                        pending.push((right, false));
                        pending.push((left, false));
                        continue;
                    }
                    self.set_summaries[&left].merge(&self.set_summaries[&right])
                }
            };
            self.set_summaries.insert(current, std::rc::Rc::new(summary));
        }
        self.set_summaries[&set].clone()
    }
    pub(super) fn atom_summary(&self, atom: Atom) -> Summary {
        let (root, structural) = self.path_root(atom.path);
        if structural {
            Summary {
                roots: Vec::new(),
                structural: vec![(root, atom)],
            }
        } else {
            Summary {
                roots: vec![atom],
                structural: Vec::new(),
            }
        }
    }
    pub(super) fn join(&mut self, left: RecipeId, right: RecipeId) -> RecipeId {
        if left.0 == 0 {
            return right;
        }
        if right.0 == 0 || left == right {
            return left;
        }
        // Never convert a deferred composition into a set merely to join it.
        if (matches!(self.recipe_node(left), Recipe::Set(_))
            || matches!(self.recipe_node(right), Recipe::Set(_)))
            && !self.contains_deferred(left)
            && !self.contains_deferred(right)
        {
            let left = self.recipe_set(left);
            let right = self.recipe_set(right);
            let set = self.sets.union(left, right);
            return self.recipe_from_set(set);
        }
        let (left, right) = if left < right {
            (left, right)
        } else {
            (right, left)
        };
        RecipeId(self.nodes.intern(Recipe::Join(left, right)).0)
    }
}

impl<'a> Session<'a> {
    pub(super) fn sync_retained_set_metrics(&mut self) {
        let metrics = self.guard_proofs.set_metrics();
        self.store.counters.retained_set_node_visits = metrics.node_visits;
        self.store.counters.retained_set_nodes = metrics.nodes_allocated;
        self.store.counters.retained_set_unions = metrics.unions;
        self.store.counters.retained_set_lookups = metrics.lookups;
        self.store.counters.retained_set_iterations = metrics.iteration_visits;
        self.store.counters.retained_set_conversions = metrics.recipe_conversions;
    }

    pub(super) fn can_cache_guard_proof(
        &mut self,
        primary: SymbolId,
        environment: EnvironmentId,
    ) -> bool {
        if !self.registered {
            return false;
        }
        for family in [true, false] {
            match self.guard_expression(primary, family) {
                Ok(Some(expression)) if !self.guard_proof_supported(expression) => return false,
                Err(_) => return false,
                _ => {}
            }
        }
        self.guard_projection_environment_eligible(environment, 0)
    }

    pub(super) fn cached_guard_failure_use(
        &mut self,
        diagnostic: Diagnostic,
        primary: SymbolId,
        environment: EnvironmentId,
        context: UseContext,
        at: &'a Value,
        depth: usize,
    ) -> UseFailure {
        let key = (primary, environment);
        let closed = self.uses.closed();
        let recipe = match self.guard_proofs.cache.get(&key) {
            Some(Memo::Done(recipe)) => *recipe,
            Some(Memo::Busy) => {
                return UseFailure {
                    diagnostic: self.diagnostic(
                        Failure::new("E_ALIAS_CYCLE", "cyclic guard proof"),
                        at,
                        self.core.symbol(primary).scope,
                    ),
                    evidence: closed,
                };
            }
            None => {
                self.guard_proofs.cache.insert(key, Memo::Busy);
                let (boundary, token) = self.substitution.interface();
                let site = self.use_site(at, self.core.symbol(primary).scope);
                let seed_id = self.guard_proofs.seeds.len() as u32;
                self.guard_proofs
                    .seeds
                    .push(ProjectionSeed::new(token, site));
                let use_environment = self.guard_projection_environment(environment, None, seed_id);
                let seed = UseContext {
                    token,
                    environment: use_environment,
                };
                let failure = self.primary_guard_failure_replay(
                    diagnostic.clone(),
                    primary,
                    environment,
                    seed,
                    at,
                    depth + 1,
                );
                self.substitution.leave(boundary);
                let markers = self.guard_proofs.seeds[seed_id as usize].markers.clone();
                if failure.diagnostic.code != diagnostic.code
                    || failure.diagnostic.source_node != diagnostic.source_node
                {
                    self.guard_proofs.cache.remove(&key);
                    return UseFailure {
                        diagnostic: failure.diagnostic,
                        evidence: closed,
                    };
                }
                let mut visited = map();
                match self.abstract_guard_proof(failure.evidence, &markers, &mut visited, depth + 1)
                {
                    Ok(recipe) => {
                        self.guard_proofs.cache.insert(key, Memo::Done(recipe));
                        recipe
                    }
                    Err(error) => {
                        self.guard_proofs.cache.remove(&key);
                        return UseFailure {
                            diagnostic: self.diagnostic(error, at, self.core.symbol(primary).scope),
                            evidence: closed,
                        };
                    }
                }
            }
        };
        let mut visited = map();
        let site = self.use_site(at, self.core.symbol(primary).scope);
        let caller = ProjectionCaller {
            context,
            semantic: environment,
            site,
        };
        match self.instantiate_guard_proof(recipe, caller, &mut visited, depth + 1) {
            Ok(evidence) => UseFailure {
                diagnostic,
                evidence,
            },
            Err(error) => UseFailure {
                diagnostic: self.diagnostic(error, at, self.core.symbol(primary).scope),
                evidence: closed,
            },
        }
    }

    pub(super) fn abstract_guard_proof(
        &mut self,
        proof: EvidenceId,
        markers: &Map<Token, (u32, Facet)>,
        visited: &mut Map<EvidenceId, RecipeId>,
        depth: usize,
    ) -> Result<RecipeId> {
        self.store.counters.recipe_abstractions += 1;
        if let Some(&recipe) = visited.get(&proof) {
            return Ok(recipe);
        }
        self.store.frame(depth)?;
        let recipe = match self.uses.proof_node(proof) {
            Evidence::Closed => RecipeId(0),
            Evidence::Token(token) => markers
                .get(&token)
                .map(|&(path, facet)| {
                    RecipeId(self.guard_proofs.nodes.intern(Recipe::Input(path, facet)).0)
                })
                .unwrap_or(RecipeId(0)),
            Evidence::Join(left, right) => {
                let left = self.abstract_guard_proof(left, markers, visited, depth + 1)?;
                let right = self.abstract_guard_proof(right, markers, visited, depth + 1)?;
                self.guard_proofs.join(left, right)
            }
        };
        visited.insert(proof, recipe);
        Ok(recipe)
    }

    pub(super) fn instantiate_guard_proof(
        &mut self,
        recipe: RecipeId,
        caller: ProjectionCaller,
        visited: &mut Map<RecipeId, EvidenceId>,
        depth: usize,
    ) -> Result<EvidenceId> {
        self.store.counters.recipe_instantiations += 1;
        if let Some(&proof) = visited.get(&recipe) {
            return Ok(proof);
        }
        self.store.frame(depth)?;
        let proof = match *self.guard_proofs.nodes.get(recipe.0) {
            Recipe::Closed => self.uses.closed(),
            Recipe::Input(path, facet) => {
                let argument = self.guard_projected_input(path, caller, depth + 1)?;
                facet.project(&self.uses.get(argument))
            }
            Recipe::Join(left, right) => {
                let left = self.instantiate_guard_proof(left, caller, visited, depth + 1)?;
                let right = self.instantiate_guard_proof(right, caller, visited, depth + 1)?;
                self.uses.join(left, right)
            }
            Recipe::Composed(_) | Recipe::Set(_) => {
                let set = match *self.guard_proofs.nodes.get(recipe.0) {
                    Recipe::Set(set) => set,
                    _ => self.retained_materialize(recipe)?,
                };
                let result = (|| {
                    let mut cursor = self.guard_proofs.sets.cursor(set);
                    let mut proof = self.uses.closed();
                    while let Some(atom) = self.guard_proofs.sets.next(&mut cursor) {
                        self.store.counters.recipe_instantiations += 1;
                        let argument = self.guard_projected_input(atom.path, caller, depth + 1)?;
                        proof = self
                            .uses
                            .join(proof, atom.facet.project(&self.uses.get(argument)));
                    }
                    Ok(proof)
                })();
                self.sync_retained_set_metrics();
                result?
            }
        };
        visited.insert(recipe, proof);
        Ok(proof)
    }
}

/// What composition needs to know about a recipe without enumerating it: its
/// atoms whose path is exactly a Root (at most formals x facets), and for each
/// root symbol with structural atoms one representative atom. All structural
/// atoms under a root bound to a projected argument project uniformly.
#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Summary {
    pub roots: Vec<Atom>,
    pub structural: Vec<(SymbolId, Atom)>,
}

impl Summary {
    pub(super) fn merge(&self, other: &Summary) -> Summary {
        let mut roots: Vec<Atom> = self.roots.iter().chain(&other.roots).copied().collect();
        roots.sort_unstable_by_key(|atom| (atom.path, atom.facet as u8));
        roots.dedup();
        let mut structural: Vec<(SymbolId, Atom)> =
            self.structural.iter().chain(&other.structural).copied().collect();
        structural.sort_unstable_by_key(|(symbol, atom)| (symbol.index(), atom.path, atom.facet as u8));
        structural.dedup_by_key(|(symbol, _)| *symbol);
        Summary { roots, structural }
    }
}
