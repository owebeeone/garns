//! Per-use evidence is separate from semantic identity. A captured argument can
//! keep one term ID while its source and immediate-context evidence change.
use super::{Failure, Result, Store, TermId};
use crate::declarations::model::{ScopeId, SymbolId};
use crate::intern::{Interner, Map, map};
use crate::packs::Packs;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UseId(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UsePackId(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UseEnvironmentId(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SiteId(u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Token(u32);
impl Token {
    pub fn index(self) -> u32 {
        self.0
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EvidenceId(u32);
impl EvidenceId {
    pub(super) fn proof(self) -> u32 {
        self.0
    }
    pub(super) fn from_proof(proof: u32) -> Self {
        Self(proof)
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Site {
    pub file: String,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SourceSpan {
    pub start_offset: usize,
    pub start_line: usize,
    pub start_column: usize,
    pub end_offset: usize,
    pub end_line: usize,
    pub end_column: usize,
}
impl From<garns_syntax::Span> for SourceSpan {
    fn from(span: garns_syntax::Span) -> Self {
        Self {
            start_offset: span.start.offset,
            start_line: span.start.line,
            start_column: span.start.column,
            end_offset: span.end.offset,
            end_line: span.end.line,
            end_column: span.end.column,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SourceOrigin {
    pub scope: ScopeId,
    pub span: Option<SourceSpan>,
    pub container: Option<SourceSpan>,
}
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct SiteKey {
    origin: Site,
    source: Option<SourceOrigin>,
}

#[derive(Clone, Copy, Debug)]
pub struct ArgumentUse {
    pub term: TermId,
    pub site: SiteId,
    pub evidence: EvidenceId,
    /// The source of the argument's category can be independent of its value.
    pub kind_evidence: EvidenceId,
    /// Evidence for the value's declared/result type, separate from its payload.
    pub type_evidence: EvidenceId,
    pub validity_evidence: EvidenceId,
    /// Which declaration/body supplies members, independently of instance inputs.
    pub member_evidence: EvidenceId,
    /// Evidence for a captured sequence's length, independently of its elements.
    pub shape_evidence: EvidenceId,
    pub environment: UseEnvironmentId,
    pub pack: Option<UsePackId>,
    pub family: Option<UseLink>,
    pub target: Option<UseLink>,
}

/// A structural child receives probe decorations only when it is inspected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseLink {
    argument: UseId,
    decoration: EvidenceId,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct UseEnvironment {
    parent: Option<UseEnvironmentId>,
    bindings: Vec<(SymbolId, UseId)>,
    decoration: EvidenceId,
    inherited: EvidenceId,
    projection: Option<(u32, EvidenceId)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct UsePack {
    source: PackSource,
    decoration: EvidenceId,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum PackSource {
    Raw(u32),
    Concat {
        left: UsePackId,
        right: UsePackId,
        length: usize,
        height: u32,
    },
    Projected {
        source: u32,
        start: usize,
        end: usize,
    },
}

struct ArrayProofs {
    prefix: Vec<EvidenceId>,
    suffix: Vec<EvidenceId>,
    tree: Vec<EvidenceId>,
    width: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Evidence {
    Closed,
    Token(Token),
    Join(EvidenceId, EvidenceId),
}

/// Evidence joins are hash-consed DAG nodes, never copies of growing token sets.
/// Membership memoizes each (node, token) pair, including negative answers.
pub struct Uses {
    sites: Interner<SiteKey>,
    arguments: Vec<ArgumentUse>,
    packs: Packs,
    pack_views: Interner<UsePack>,
    evidence: Interner<Evidence>,
    evidence_bounds: Vec<Option<(u32, u32)>>,
    membership: Map<(EvidenceId, Token), bool>,
    closed: EvidenceId,
    environments: Interner<UseEnvironment>,
    /// Lookup index, depth and nearest decorated ancestor-or-self of each layer (F2).
    layers: super::model::LayerIndex<UseId>,
    depths: Vec<u32>,
    decorated_layers: Vec<Option<UseEnvironmentId>>,
    bindings: Map<(UseEnvironmentId, SymbolId), Option<UseId>>,
    pack_proofs: Map<(u32, bool), ArrayProofs>,
    decorated: Map<(UseId, EvidenceId), UseId>,
    /// Each decorated use's undecorated source, and each term-unaliasing copy's
    /// source: uses that project exactly as their source (deferred composition).
    decorated_base: Map<UseId, UseId>,
    closed_projectors: Map<UseId, ()>,
    closed_pack_projectors: Map<UsePackId, ()>,
    pack_view_visits: std::cell::Cell<u64>,
    pub evidence_steps: u64,
    pub environment_steps: u64,
    pub pack_evidence_steps: u64,
    pub pack_union_steps: u64,
}

impl Default for Uses {
    fn default() -> Self {
        let mut evidence = Interner::default();
        let closed = EvidenceId(evidence.intern(Evidence::Closed).0);
        let mut environments = Interner::default();
        environments.intern(UseEnvironment {
            parent: None,
            bindings: Vec::new(),
            decoration: closed,
            inherited: closed,
            projection: None,
        });
        let mut layers = super::model::LayerIndex::new();
        layers.add(0, None, false, |_| &[]);
        Self {
            sites: Interner::default(),
            arguments: Vec::new(),
            packs: Packs::new(),
            pack_views: Interner::default(),
            evidence,
            evidence_bounds: vec![None],
            membership: map(),
            closed,
            environments,
            layers,
            depths: vec![0],
            decorated_layers: vec![None],
            bindings: map(),
            pack_proofs: map(),
            decorated: map(),
            decorated_base: map(),
            closed_projectors: map(),
            closed_pack_projectors: map(),
            pack_view_visits: std::cell::Cell::new(0),
            evidence_steps: 0,
            environment_steps: 0,
            pack_evidence_steps: 0,
            pack_union_steps: 0,
        }
    }
}

impl Uses {
    pub(super) fn proof_node(&self, evidence: EvidenceId) -> Evidence {
        *self.evidence.get(evidence.0)
    }
    pub fn site(&mut self, site: Site) -> SiteId {
        SiteId(
            self.sites
                .intern(SiteKey {
                    origin: site,
                    source: None,
                })
                .0,
        )
    }
    pub fn origin(&self, site: SiteId) -> &Site {
        &self.sites.get(site.0).origin
    }
    pub(super) fn site_with_source(&mut self, site: Site, source: SourceOrigin) -> SiteId {
        SiteId(
            self.sites
                .intern(SiteKey {
                    origin: site,
                    source: Some(source),
                })
                .0,
        )
    }
    pub(crate) fn source_origin(&self, site: SiteId) -> Option<&SourceOrigin> {
        self.sites.get(site.0).source.as_ref()
    }
    pub fn closed(&self) -> EvidenceId {
        self.closed
    }
    pub fn token(&mut self, token: Token) -> EvidenceId {
        let id = EvidenceId(self.evidence.intern(Evidence::Token(token)).0);
        if id.0 as usize == self.evidence_bounds.len() {
            self.evidence_bounds.push(Some((token.0, token.0)));
        }
        id
    }
    pub fn join(&mut self, left: EvidenceId, right: EvidenceId) -> EvidenceId {
        if left == self.closed {
            return right;
        }
        if right == self.closed || left == right {
            return left;
        }
        let (left, right) = if left.0 < right.0 {
            (left, right)
        } else {
            (right, left)
        };
        let id = EvidenceId(self.evidence.intern(Evidence::Join(left, right)).0);
        if id.0 as usize == self.evidence_bounds.len() {
            let (a, b) = self.evidence_bounds[left.0 as usize].expect("nonclosed evidence");
            let (c, d) = self.evidence_bounds[right.0 as usize].expect("nonclosed evidence");
            self.evidence_bounds.push(Some((a.min(c), b.max(d))));
        }
        id
    }
    pub fn argument(&mut self, term: TermId, site: SiteId, evidence: EvidenceId) -> UseId {
        let id = UseId(self.arguments.len() as u32);
        self.arguments.push(ArgumentUse {
            term,
            site,
            evidence,
            kind_evidence: evidence,
            type_evidence: evidence,
            validity_evidence: evidence,
            member_evidence: evidence,
            shape_evidence: evidence,
            environment: self.empty_environment(),
            pack: None,
            family: None,
            target: None,
        });
        id
    }
    pub fn derived(&mut self, argument: ArgumentUse) -> UseId {
        let id = UseId(self.arguments.len() as u32);
        self.arguments.push(argument);
        id
    }
    pub(super) fn link(&self, argument: UseId) -> UseLink {
        UseLink {
            argument,
            decoration: self.closed,
        }
    }
    pub(super) fn follow(&mut self, link: UseLink) -> UseId {
        self.decorate_argument(link.argument, link.decoration)
    }
    pub fn empty_environment(&self) -> UseEnvironmentId {
        UseEnvironmentId(0)
    }
    pub fn environment_evidence(&self, environment: UseEnvironmentId) -> EvidenceId {
        self.environments.get(environment.0).inherited
    }
    /// Interns a layer and, on first sight, indexes it: its binding position, its depth
    /// and its nearest decorated ancestor-or-self, so lookups never rescan parents.
    fn intern_environment(&mut self, environment: UseEnvironment) -> UseEnvironmentId {
        let (id, fresh) = self.environments.intern(environment);
        if fresh {
            let environments = &self.environments;
            let view = environments.get(id);
            let parent = view.parent;
            self.environment_steps += self.layers.add(
                id,
                parent.map(|parent| parent.0),
                !view.bindings.is_empty(),
                |layer| &environments.get(layer).bindings,
            );
            let nearest = if view.decoration == self.closed {
                parent.and_then(|parent| self.decorated_layers[parent.0 as usize])
            } else {
                Some(UseEnvironmentId(id))
            };
            let depth = parent.map_or(0, |parent| self.depths[parent.0 as usize] + 1);
            self.depths.push(depth);
            self.decorated_layers.push(nearest);
        }
        UseEnvironmentId(id)
    }
    pub(super) fn projected_environment(&mut self, source: u32) -> UseEnvironmentId {
        self.intern_environment(UseEnvironment {
            parent: None,
            bindings: Vec::new(),
            decoration: self.closed,
            inherited: self.closed,
            projection: Some((source, self.closed)),
        })
    }
    pub(super) fn projection(&self, environment: UseEnvironmentId) -> Option<(u32, EvidenceId)> {
        self.environments.get(environment.0).projection
    }
    pub(super) fn cache_binding(
        &mut self,
        environment: UseEnvironmentId,
        symbol: SymbolId,
        argument: UseId,
    ) {
        self.bindings.insert((environment, symbol), Some(argument));
    }
    pub fn decorate_environment(
        &mut self,
        parent: UseEnvironmentId,
        decoration: EvidenceId,
    ) -> UseEnvironmentId {
        if decoration == self.closed {
            return parent;
        }
        let inherited = self.join(self.environment_evidence(parent), decoration);
        let projection = self
            .projection(parent)
            .map(|(source, prior)| (source, self.join(prior, decoration)));
        self.intern_environment(UseEnvironment {
            parent: Some(parent),
            bindings: Vec::new(),
            decoration,
            inherited,
            projection,
        })
    }
    pub(super) fn fallback_environment(
        &mut self,
        parent: UseEnvironmentId,
        evidence: EvidenceId,
    ) -> UseEnvironmentId {
        if evidence == self.closed {
            return parent;
        }
        let inherited = self.join(self.environment_evidence(parent), evidence);
        let projection = self.projection(parent);
        self.intern_environment(UseEnvironment {
            parent: Some(parent),
            bindings: Vec::new(),
            decoration: self.closed,
            inherited,
            projection,
        })
    }
    pub fn decorate_argument(&mut self, argument: UseId, decoration: EvidenceId) -> UseId {
        if decoration == self.closed {
            return argument;
        }
        if let Some(&result) = self.decorated.get(&(argument, decoration)) {
            return result;
        }
        let value = self.get(argument);
        let evidence = self.join(value.evidence, decoration);
        let kind_evidence = self.join(value.kind_evidence, decoration);
        let type_evidence = self.join(value.type_evidence, decoration);
        let validity_evidence = self.join(value.validity_evidence, decoration);
        let member_evidence = self.join(value.member_evidence, decoration);
        let shape_evidence = self.join(value.shape_evidence, decoration);
        let environment = self.decorate_environment(value.environment, decoration);
        let environment = self.fallback_environment(environment, value.evidence);
        let pack = value.pack.map(|pack| self.decorate_pack(pack, decoration));
        let family = value.family.map(|link| UseLink {
            decoration: self.join(link.decoration, decoration),
            ..link
        });
        let target = value.target.map(|link| UseLink {
            decoration: self.join(link.decoration, decoration),
            ..link
        });
        let result = self.derived(ArgumentUse {
            evidence,
            kind_evidence,
            type_evidence,
            validity_evidence,
            member_evidence,
            shape_evidence,
            environment,
            pack,
            family,
            target,
            ..value
        });
        self.decorated.insert((argument, decoration), result);
        self.decorated_base.insert(result, argument);
        result
    }

    pub(super) fn certify_closed_projector(&mut self, argument: UseId) {
        self.closed_projectors.insert(argument, ());
    }
    pub(super) fn closed_projector(&self, argument: UseId) -> bool {
        self.closed_projectors.contains_key(&argument)
    }
    pub(super) fn record_base(&mut self, argument: UseId, base: UseId) {
        // A closed decoration can return its input unchanged. Such a result
        // already is its source; a self edge would make undecoration loop.
        if argument == base {
            return;
        }
        let a = self.get(argument);
        let b = self.get(base);
        if self.closed_projector(base)
            && a.term == b.term
            && a.environment == b.environment
            && a.pack == b.pack
            && a.family == b.family
            && a.target == b.target
            && super::rules::ALL_FACETS
                .iter()
                .all(|f| f.project(&a) == self.closed)
        {
            self.certify_closed_projector(argument);
        }

        if a.term == b.term
            && a.environment == b.environment
            && a.pack == b.pack
            && a.family == b.family
            && a.target == b.target
        {
            self.decorated_base.insert(argument, base);
        }
    }

    /// The recorded source-preserving parent of this use, without replaying or
    /// traversing its proof. Naming/report consumers may inspect origin chains.
    pub(crate) fn source_base(&self, argument: UseId) -> Option<UseId> {
        self.decorated_base.get(&argument).copied()
    }

    /// Strip probe decorations and term-unaliasing copies back to their source.
    pub(super) fn undecorated(&self, mut argument: UseId) -> UseId {
        while let Some(&base) = self.decorated_base.get(&argument) {
            argument = base;
        }
        argument
    }
    pub fn extend_environment(
        &mut self,
        parent: UseEnvironmentId,
        mut bindings: Vec<(SymbolId, UseId)>,
    ) -> UseEnvironmentId {
        if bindings.is_empty() {
            return parent;
        }
        bindings.sort_unstable_by_key(|&(symbol, _)| symbol);
        // As for semantic layers: one binding per symbol, so a layer's answer is the same
        // whether its own bindings are searched or its map is.
        assert!(bindings.windows(2).all(|pair| pair[0].0 != pair[1].0));
        let inherited = self.environment_evidence(parent);
        let projection = self.projection(parent);
        self.intern_environment(UseEnvironment {
            parent: Some(parent),
            bindings,
            decoration: self.closed,
            inherited,
            projection,
        })
    }
    /// A layer's parent, own bindings and decoration: read-only views for audits.
    pub fn parent_environment(&self, environment: UseEnvironmentId) -> Option<UseEnvironmentId> {
        self.environments.get(environment.0).parent
    }
    pub fn local_bindings(&self, environment: UseEnvironmentId) -> &[(SymbolId, UseId)] {
        &self.environments.get(environment.0).bindings
    }
    pub fn decoration(&self, environment: UseEnvironmentId) -> EvidenceId {
        self.environments.get(environment.0).decoration
    }
    /// Retained environment lookup state: index nodes and entries, and cached answers.
    pub fn environment_lookup_state(&self) -> u64 {
        self.layers.retained() + self.bindings.len() as u64
    }
    /// The nearest explicit binding of `symbol` visible from `environment`, decorated by
    /// each decorated layer between it and `environment`: exactly what the walk over
    /// parent layers returns. A first lookup searches at most one leaf layer and one trie
    /// map, then applies only that binding's decorations, resuming from the nearest
    /// decorated layer whose answer is known. A projected layer without an explicit
    /// binding keeps the walk, so a projected fallback cached on an ancestor still
    /// reaches it.
    pub fn binding(&mut self, environment: UseEnvironmentId, symbol: SymbolId) -> Option<UseId> {
        if let Some(&answer) = self.bindings.get(&(environment, symbol)) {
            return answer;
        }
        let (found, work) = self.layers.find(environment.0, symbol, |layer| {
            &self.environments.get(layer).bindings
        });
        self.environment_steps += work;
        let Some((argument, layer)) = found else {
            if self.projection(environment).is_some() {
                return self.projected_binding(environment, symbol);
            }
            self.environment_steps += 1;
            self.bindings.insert((environment, symbol), None);
            return None;
        };
        let depth = self.depths[layer as usize];
        let mut answer = argument;
        let mut pending = Vec::new();
        let mut current = self.decorated_layers[environment.0 as usize];
        while let Some(decorated) = current
            && self.depths[decorated.0 as usize] > depth
        {
            self.environment_steps += 1;
            if let Some(&Some(known)) = self.bindings.get(&(decorated, symbol)) {
                answer = known;
                break;
            }
            pending.push(decorated);
            current = self
                .environments
                .get(decorated.0)
                .parent
                .and_then(|parent| self.decorated_layers[parent.0 as usize]);
        }
        for decorated in pending.into_iter().rev() {
            let decoration = self.environments.get(decorated.0).decoration;
            answer = self.decorate_argument(answer, decoration);
            self.environment_steps += 1;
            self.bindings.insert((decorated, symbol), Some(answer));
        }
        self.environment_steps += 1;
        self.bindings.insert((environment, symbol), Some(answer));
        Some(answer)
    }
    fn projected_binding(
        &mut self,
        environment: UseEnvironmentId,
        symbol: SymbolId,
    ) -> Option<UseId> {
        let mut current = environment;
        let mut path = Vec::new();
        let mut answer = loop {
            if let Some(&answer) = self.bindings.get(&(current, symbol)) {
                break answer;
            }
            path.push(current);
            self.environment_steps += 1;
            let view = self.environments.get(current.0);
            if let Ok(index) = view
                .bindings
                .binary_search_by_key(&symbol, |&(symbol, _)| symbol)
            {
                break Some(view.bindings[index].1);
            }
            let Some(parent) = view.parent else {
                break None;
            };
            current = parent;
        };
        for environment in path.into_iter().rev() {
            let decoration = self.environments.get(environment.0).decoration;
            answer = answer.map(|argument| self.decorate_argument(argument, decoration));
            self.bindings.insert((environment, symbol), answer);
        }
        answer
    }
    pub fn get(&self, id: UseId) -> ArgumentUse {
        self.arguments[id.0 as usize]
    }
    pub fn pack(&mut self, arguments: impl IntoIterator<Item = UseId>) -> UsePackId {
        let arguments: Vec<_> = arguments.into_iter().collect();
        let closed = arguments.iter().all(|&id| self.closed_projector(id));
        let raw = self
            .packs
            .pack(arguments.into_iter().map(|id| id.0).collect());
        let id = UsePackId(
            self.pack_views
                .intern(UsePack {
                    source: PackSource::Raw(raw),
                    decoration: self.closed,
                })
                .0,
        );
        if closed {
            self.closed_pack_projectors.insert(id, ());
        }
        id
    }
    pub(super) fn closed_pack_projector(&self, pack: UsePackId) -> bool {
        self.closed_pack_projectors.contains_key(&pack)
    }
    pub(super) fn certify_closed_pack_projector(&mut self, pack: UsePackId) {
        self.closed_pack_projectors.insert(pack, ());
    }
    fn pack_height(&self, pack: UsePackId) -> u32 {
        self.pack_view_visits.set(self.pack_view_visits.get() + 1);
        match self.pack_views.get(pack.0).source {
            PackSource::Concat { height, .. } => height,
            _ => 1,
        }
    }
    pub(super) fn pack_parts(&mut self, pack: UsePackId) -> Option<(UsePackId, UsePackId)> {
        self.pack_view_visits.set(self.pack_view_visits.get() + 1);
        let view = *self.pack_views.get(pack.0);
        let PackSource::Concat { left, right, .. } = view.source else {
            return None;
        };
        Some((
            self.decorate_pack(left, view.decoration),
            self.decorate_pack(right, view.decoration),
        ))
    }
    pub fn concat(&mut self, left: UsePackId, right: UsePackId) -> UsePackId {
        if self.len(left) == 0 {
            return right;
        }
        if self.len(right) == 0 {
            return left;
        }
        if self.pack_height(left) > self.pack_height(right) + 1 {
            let (a, b) = self.pack_parts(left).unwrap();
            let b = self.concat(b, right);
            return self.pack_balance(a, b);
        }
        if self.pack_height(right) > self.pack_height(left) + 1 {
            let (a, b) = self.pack_parts(right).unwrap();
            let a = self.concat(left, a);
            return self.pack_balance(a, b);
        }
        self.pack_branch(left, right)
    }
    fn pack_branch(&mut self, left: UsePackId, right: UsePackId) -> UsePackId {
        let length = self
            .len(left)
            .checked_add(self.len(right))
            .expect("use pack capacity exhausted");
        let height = self.pack_height(left).max(self.pack_height(right)) + 1;
        let id = UsePackId(
            self.pack_views
                .intern(UsePack {
                    source: PackSource::Concat {
                        left,
                        right,
                        length,
                        height,
                    },
                    decoration: self.closed,
                })
                .0,
        );
        if self.closed_pack_projector(left) && self.closed_pack_projector(right) {
            self.certify_closed_pack_projector(id);
        }
        id
    }
    fn pack_balance(&mut self, left: UsePackId, right: UsePackId) -> UsePackId {
        if self.pack_height(left) > self.pack_height(right) + 1 {
            let (a, b) = self.pack_parts(left).unwrap();
            if self.pack_height(a) >= self.pack_height(b) {
                let r = self.pack_branch(b, right);
                self.pack_branch(a, r)
            } else {
                let (c, d) = self.pack_parts(b).unwrap();
                let l = self.pack_branch(a, c);
                let r = self.pack_branch(d, right);
                self.pack_branch(l, r)
            }
        } else if self.pack_height(right) > self.pack_height(left) + 1 {
            let (a, b) = self.pack_parts(right).unwrap();
            if self.pack_height(b) >= self.pack_height(a) {
                let l = self.pack_branch(left, a);
                self.pack_branch(l, b)
            } else {
                let (c, d) = self.pack_parts(a).unwrap();
                let l = self.pack_branch(left, c);
                let r = self.pack_branch(d, b);
                self.pack_branch(l, r)
            }
        } else {
            self.pack_branch(left, right)
        }
    }
    pub fn decorate_pack(&mut self, pack: UsePackId, decoration: EvidenceId) -> UsePackId {
        let view = *self.pack_views.get(pack.0);
        let decoration = self.join(view.decoration, decoration);
        let id = UsePackId(self.pack_views.intern(UsePack { decoration, ..view }).0);
        if decoration == self.closed && self.closed_pack_projector(pack) {
            self.certify_closed_pack_projector(id);
        }
        id
    }
    pub fn len(&self, pack: UsePackId) -> usize {
        match self.pack_views.get(pack.0).source {
            PackSource::Raw(raw) => self.packs.len(raw) as usize,
            PackSource::Concat { length, .. } => length,
            PackSource::Projected { start, end, .. } => end - start,
        }
    }
    pub(super) fn projected_pack(&mut self, source: u32, length: usize) -> UsePackId {
        UsePackId(
            self.pack_views
                .intern(UsePack {
                    source: PackSource::Projected {
                        source,
                        start: 0,
                        end: length,
                    },
                    decoration: self.closed,
                })
                .0,
        )
    }
    pub(super) fn pack_projection(
        &self,
        pack: UsePackId,
    ) -> Option<(u32, usize, usize, EvidenceId)> {
        let view = *self.pack_views.get(pack.0);
        match view.source {
            PackSource::Raw(_) | PackSource::Concat { .. } => None,
            PackSource::Projected { source, start, end } => {
                Some((source, start, end, view.decoration))
            }
        }
    }
    pub fn is_empty(&self, pack: UsePackId) -> bool {
        self.len(pack) == 0
    }
    pub fn slice(&mut self, pack: UsePackId, start: usize, end: usize) -> UsePackId {
        assert!(start <= end && end <= self.len(pack));
        let view = *self.pack_views.get(pack.0);
        if let Some((left, right)) = self.pack_parts(pack) {
            let split = self.len(left);
            return if end <= split {
                self.slice(left, start, end)
            } else if start >= split {
                self.slice(right, start - split, end - split)
            } else {
                let a = self.slice(left, start, split);
                let b = self.slice(right, 0, end - split);
                self.concat(a, b)
            };
        }
        let source = match view.source {
            PackSource::Concat { .. } => unreachable!(),
            PackSource::Raw(raw) => PackSource::Raw(self.packs.sub(raw, start as u32, end as u32)),
            PackSource::Projected {
                source,
                start: offset,
                ..
            } => PackSource::Projected {
                source,
                start: offset + start,
                end: offset + end,
            },
        };
        let id = UsePackId(self.pack_views.intern(UsePack { source, ..view }).0);
        if view.decoration == self.closed && self.closed_pack_projector(pack) {
            self.certify_closed_pack_projector(id);
        }
        id
    }
    pub fn element(&mut self, pack: UsePackId, index: usize) -> Option<UseId> {
        let view = *self.pack_views.get(pack.0);
        let PackSource::Raw(raw) = view.source else {
            return None;
        };
        let argument = UseId(self.packs.element(raw, index)?);
        Some(self.decorate_argument(argument, view.decoration))
    }
    pub fn pack_work(&self) -> crate::packs::PackWork {
        let mut work = self.packs.work();
        work.node_visits += self.pack_view_visits.get();
        work.structural_storage += self.pack_views.len() as u64;
        work
    }
    pub fn retained_records(&self) -> u64 {
        (self.arguments.len()
            + self.pack_views.len()
            + self.evidence.len()
            + self.membership.len()
            + self.environments.len()
            + self.bindings.len()
            + self.pack_proofs.len()
            + self.decorated.len()
            + self.decorated_base.len()
            + self.closed_projectors.len()
            + self.closed_pack_projectors.len()) as u64
    }

    pub fn pack_comparisons(&self) -> u64 {
        self.packs.comparisons
    }
    /// Shared prefix/suffix unions preserve every context in O(1) for forwarding
    /// and tails. General interior slices use the same array's O(log n) range tree.
    pub fn pack_evidence(
        &mut self,
        pack: UsePackId,
        _token: Token,
        _budget: &mut Store,
    ) -> Result<EvidenceId> {
        self.raw_pack_evidence(pack)
    }
    pub(super) fn raw_pack_evidence(&mut self, pack: UsePackId) -> Result<EvidenceId> {
        self.raw_pack_facet(pack, false)
    }
    pub(super) fn raw_pack_validity(&mut self, pack: UsePackId) -> Result<EvidenceId> {
        self.raw_pack_facet(pack, true)
    }
    fn raw_pack_facet(&mut self, pack: UsePackId, validity: bool) -> Result<EvidenceId> {
        let view = *self.pack_views.get(pack.0);
        let PackSource::Raw(raw) = view.source else {
            return Err(Failure::new(
                "E_INTERNAL",
                "projected pack needs its session proof source",
            ));
        };
        if let crate::packs::PackNode::Concat { left, right } = self.packs.node(raw) {
            let left = UsePackId(
                self.pack_views
                    .intern(UsePack {
                        source: PackSource::Raw(left),
                        decoration: self.closed,
                    })
                    .0,
            );
            let right = UsePackId(
                self.pack_views
                    .intern(UsePack {
                        source: PackSource::Raw(right),
                        decoration: self.closed,
                    })
                    .0,
            );
            let a = self.raw_pack_facet(left, validity)?;
            let b = self.raw_pack_facet(right, validity)?;
            let result = self.join(a, b);
            return Ok(self.join(result, view.decoration));
        }
        let (array, start, end) = self.packs.layout(raw);
        if !self.pack_proofs.contains_key(&(array, validity)) {
            let length = self.packs.array_len(array);
            let mut leaves = Vec::with_capacity(length);
            let mut prefix = Vec::with_capacity(length + 1);
            prefix.push(self.closed);
            for index in 0..length {
                let element = self.packs.array_element(array, index);
                self.pack_evidence_steps += 1;
                let value = self.get(UseId(element));
                let evidence = if validity {
                    value.validity_evidence
                } else {
                    value.evidence
                };
                self.pack_union_steps += 1;
                prefix.push(self.join(*prefix.last().unwrap(), evidence));
                leaves.push(evidence);
            }
            let mut suffix = vec![self.closed; leaves.len() + 1];
            for index in (0..leaves.len()).rev() {
                self.pack_union_steps += 1;
                suffix[index] = self.join(leaves[index], suffix[index + 1]);
            }
            let width = leaves.len().max(1).next_power_of_two();
            let mut tree = vec![self.closed; 2 * width];
            tree[width..width + leaves.len()].copy_from_slice(&leaves);
            for index in (1..width).rev() {
                self.pack_union_steps += 1;
                tree[index] = self.join(tree[index * 2], tree[index * 2 + 1]);
            }
            self.pack_proofs.insert(
                (array, validity),
                ArrayProofs {
                    prefix,
                    suffix,
                    tree,
                    width,
                },
            );
        }
        if start == end {
            return Ok(self.closed);
        }
        let base = if start == 0 {
            self.pack_proofs[&(array, validity)].prefix[end as usize]
        } else if end as usize + 1 == self.pack_proofs[&(array, validity)].suffix.len() {
            self.pack_proofs[&(array, validity)].suffix[start as usize]
        } else {
            let width = self.pack_proofs[&(array, validity)].width;
            let (mut left, mut right) = (start as usize + width, end as usize + width);
            let mut proof = self.closed;
            while left < right {
                if left % 2 == 1 {
                    let part = self.pack_proofs[&(array, validity)].tree[left];
                    self.pack_union_steps += 1;
                    proof = self.join(proof, part);
                    left += 1;
                }
                if right % 2 == 1 {
                    right -= 1;
                    let part = self.pack_proofs[&(array, validity)].tree[right];
                    self.pack_union_steps += 1;
                    proof = self.join(proof, part);
                }
                left /= 2;
                right /= 2;
            }
            proof
        };
        self.pack_union_steps += 1;
        Ok(self.join(base, view.decoration))
    }
    pub fn contains(
        &mut self,
        evidence: EvidenceId,
        token: Token,
        budget: &mut Store,
    ) -> Result<bool> {
        self.contains_at(evidence, token, budget, 0)
    }
    fn contains_at(
        &mut self,
        evidence: EvidenceId,
        token: Token,
        budget: &mut Store,
        depth: usize,
    ) -> Result<bool> {
        if let Some(&answer) = self.membership.get(&(evidence, token)) {
            return Ok(answer);
        }
        budget.frame(depth)?;
        self.evidence_steps += 1;
        if self.evidence_bounds[evidence.0 as usize]
            .is_none_or(|(min, max)| token.0 < min || token.0 > max)
        {
            self.membership.insert((evidence, token), false);
            return Ok(false);
        }
        let answer = match *self.evidence.get(evidence.0) {
            Evidence::Closed => false,
            Evidence::Token(found) => found == token,
            Evidence::Join(left, right) => {
                self.contains_at(left, token, budget, depth + 1)?
                    || self.contains_at(right, token, budget, depth + 1)?
            }
        };
        self.membership.insert((evidence, token), answer);
        Ok(answer)
    }
}

#[derive(Clone, Copy)]
pub struct Boundary {
    previous: Option<Token>,
    level: usize,
}

/// Entering a selected definition body blocks its caller's rejection context.
/// A new probe inside that body can establish its own immediate context.
#[derive(Default)]
pub struct Substitution {
    next_token: u32,
    current: Option<Token>,
    level: usize,
}

impl Substitution {
    pub(super) fn fresh_token(&mut self) -> Token {
        let token = Token(self.next_token);
        self.next_token = self
            .next_token
            .checked_add(1)
            .expect("substitution token capacity exhausted");
        token
    }
    pub fn interface(&mut self) -> (Boundary, Token) {
        let boundary = self.push();
        let token = self.fresh_token();
        self.current = Some(token);
        (boundary, token)
    }
    /// Re-enter a suspended candidate's token for one synchronous leaf. The caller
    /// must leave this boundary before yielding; the token itself remains reusable.
    pub(super) fn enter_token(&mut self, token: Token) -> Boundary {
        let boundary = self.push();
        self.current = Some(token);
        boundary
    }
    pub fn body(&mut self) -> Boundary {
        let boundary = self.push();
        self.current = None;
        boundary
    }
    fn push(&mut self) -> Boundary {
        let boundary = Boundary {
            previous: self.current,
            level: self.level,
        };
        self.level += 1;
        boundary
    }
    pub fn leave(&mut self, boundary: Boundary) {
        assert_eq!(
            self.level,
            boundary.level + 1,
            "substitution boundaries must close in source nesting order"
        );
        self.level -= 1;
        self.current = boundary.previous;
    }
    pub fn current(&self) -> Option<Token> {
        self.current
    }
    pub fn can_reject(
        &self,
        failure: &Failure,
        evidence: EvidenceId,
        uses: &mut Uses,
        budget: &mut Store,
    ) -> Result<bool> {
        let Some(token) = self.current else {
            return Ok(false);
        };
        // Neither resource failures nor unsupported semantic services are evidence
        // that an authored candidate is invalid for a particular supplied argument.
        if !super::rules::permits_rejection(failure.code) {
            return Ok(false);
        }
        uses.contains(evidence, token, budget)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::model::Id;
    use crate::templates::{Category, Term};

    /// Projected trees: two identical constructions, one through `binding` and one
    /// through the walk it replaced, sharing one cache with `cache_binding` as before.
    /// Each lookup is also tried as guard projection's `use_binding` does: an explicit
    /// binding first, else the projected fallback, cached where it was asked for.
    fn projected_lookups(seed: u64, indexed: bool) -> Vec<Option<(UseId, EvidenceId)>> {
        let mut state = seed;
        let mut below = |bound: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 33) % bound as u64) as usize
        };
        let mut store = Store::new(4096).unwrap();
        let term = store.intern(Term::Nominal {
            symbol: SymbolId::from_index(100),
            category: Category::Module,
        });
        let mut uses = Uses::default();
        let site = uses.site(Site {
            file: "/p/synthetic.garns".to_owned(),
            line: 1,
            column: 1,
        });
        let mut substitution = Substitution::default();
        let evidence: Vec<EvidenceId> = (0..5)
            .map(|_| {
                let token = substitution.fresh_token();
                uses.token(token)
            })
            .collect();
        let arguments: Vec<UseId> = evidence
            .iter()
            .map(|&evidence| uses.argument(term, site, evidence))
            .collect();
        let mut walked: Map<(UseEnvironmentId, SymbolId), Option<UseId>> = map();
        let mut projected: Map<(u32, SymbolId), UseId> = map();
        let mut environments = vec![uses.empty_environment()];
        for source in 0..3 {
            environments.push(uses.projected_environment(source));
        }
        let mut answers = Vec::new();
        for _ in 0..50 {
            let parent = if below(4) == 0 {
                environments[below(environments.len())]
            } else {
                environments[environments.len() - 1 - below(environments.len().min(3))]
            };
            let extra = evidence[below(evidence.len())];
            let environment = match below(5) {
                0 => uses.decorate_environment(parent, extra),
                1 => uses.fallback_environment(parent, extra),
                _ => {
                    let symbol = SymbolId::from_index(below(4));
                    let argument = arguments[below(arguments.len())];
                    uses.extend_environment(parent, vec![(symbol, argument)])
                }
            };
            environments.push(environment);
            for _ in 0..3 {
                let environment = environments[below(environments.len())];
                let symbol = SymbolId::from_index(below(5));
                let mut found = if indexed {
                    uses.binding(environment, symbol)
                } else {
                    walk(&mut uses, &mut walked, environment, symbol)
                };
                if found.is_none()
                    && below(2) == 0
                    && let Some((source, decoration)) = uses.projection(environment)
                {
                    let argument = *projected
                        .entry((source, symbol))
                        .or_insert_with(|| uses.argument(term, site, evidence[0]));
                    let argument = uses.decorate_argument(argument, decoration);
                    if indexed {
                        uses.cache_binding(environment, symbol, argument);
                    } else {
                        walked.insert((environment, symbol), Some(argument));
                    }
                    found = Some(argument);
                }
                answers.push(found.map(|found| (found, uses.get(found).evidence)));
            }
        }
        answers
    }

    /// `Uses::binding` before the index: walk parents, decorate top-down, cache each layer.
    fn walk(
        uses: &mut Uses,
        cache: &mut Map<(UseEnvironmentId, SymbolId), Option<UseId>>,
        environment: UseEnvironmentId,
        symbol: SymbolId,
    ) -> Option<UseId> {
        let mut current = environment;
        let mut path = Vec::new();
        let mut answer = loop {
            if let Some(&answer) = cache.get(&(current, symbol)) {
                break answer;
            }
            path.push(current);
            let view = uses.environments.get(current.0);
            if let Ok(index) = view
                .bindings
                .binary_search_by_key(&symbol, |&(symbol, _)| symbol)
            {
                break Some(view.bindings[index].1);
            }
            let Some(parent) = view.parent else {
                break None;
            };
            current = parent;
        };
        for environment in path.into_iter().rev() {
            let decoration = uses.environments.get(environment.0).decoration;
            answer = answer.map(|argument| uses.decorate_argument(argument, decoration));
            cache.insert((environment, symbol), answer);
        }
        answer
    }

    #[test]
    fn projected_trees_keep_explicit_bindings_first_and_cached_fallbacks_exact() {
        for seed in 0..300 {
            assert_eq!(
                projected_lookups(seed, true),
                projected_lookups(seed, false),
                "seed {seed}"
            );
        }
    }
}
