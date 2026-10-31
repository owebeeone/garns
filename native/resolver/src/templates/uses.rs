//! Per-use evidence is separate from semantic identity. A captured argument can
//! keep one term ID while its source and immediate-context evidence change.
use super::{Failure, Result, Store, TermId};
use crate::declarations::model::SymbolId;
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
#[derive(Clone, Copy, Debug)]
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
    sites: Interner<Site>,
    arguments: Vec<ArgumentUse>,
    packs: Packs,
    pack_views: Interner<UsePack>,
    evidence: Interner<Evidence>,
    evidence_bounds: Vec<Option<(u32, u32)>>,
    membership: Map<(EvidenceId, Token), bool>,
    closed: EvidenceId,
    environments: Interner<UseEnvironment>,
    bindings: Map<(UseEnvironmentId, SymbolId), Option<UseId>>,
    pack_proofs: Map<u32, ArrayProofs>,
    decorated: Map<(UseId, EvidenceId), UseId>,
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
            bindings: map(),
            pack_proofs: map(),
            decorated: map(),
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
        SiteId(self.sites.intern(site).0)
    }
    pub fn origin(&self, site: SiteId) -> &Site {
        self.sites.get(site.0)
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
    pub(super) fn projected_environment(&mut self, source: u32) -> UseEnvironmentId {
        UseEnvironmentId(
            self.environments
                .intern(UseEnvironment {
                    parent: None,
                    bindings: Vec::new(),
                    decoration: self.closed,
                    inherited: self.closed,
                    projection: Some((source, self.closed)),
                })
                .0,
        )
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
        UseEnvironmentId(
            self.environments
                .intern(UseEnvironment {
                    parent: Some(parent),
                    bindings: Vec::new(),
                    decoration,
                    inherited,
                    projection,
                })
                .0,
        )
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
        UseEnvironmentId(
            self.environments
                .intern(UseEnvironment {
                    parent: Some(parent),
                    bindings: Vec::new(),
                    decoration: self.closed,
                    inherited,
                    projection,
                })
                .0,
        )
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
        result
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
        let inherited = self.environment_evidence(parent);
        let projection = self.projection(parent);
        UseEnvironmentId(
            self.environments
                .intern(UseEnvironment {
                    parent: Some(parent),
                    bindings,
                    decoration: self.closed,
                    inherited,
                    projection,
                })
                .0,
        )
    }
    pub fn binding(&mut self, environment: UseEnvironmentId, symbol: SymbolId) -> Option<UseId> {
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
        let raw = self
            .packs
            .pack(arguments.into_iter().map(|id| id.0).collect());
        UsePackId(
            self.pack_views
                .intern(UsePack {
                    source: PackSource::Raw(raw),
                    decoration: self.closed,
                })
                .0,
        )
    }
    pub fn decorate_pack(&mut self, pack: UsePackId, decoration: EvidenceId) -> UsePackId {
        let view = *self.pack_views.get(pack.0);
        let decoration = self.join(view.decoration, decoration);
        UsePackId(self.pack_views.intern(UsePack { decoration, ..view }).0)
    }
    pub fn len(&self, pack: UsePackId) -> usize {
        match self.pack_views.get(pack.0).source {
            PackSource::Raw(raw) => self.packs.len(raw) as usize,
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
            PackSource::Raw(_) => None,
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
        let source = match view.source {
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
        UsePackId(self.pack_views.intern(UsePack { source, ..view }).0)
    }
    pub fn element(&mut self, pack: UsePackId, index: usize) -> Option<UseId> {
        let view = *self.pack_views.get(pack.0);
        let PackSource::Raw(raw) = view.source else {
            return None;
        };
        let argument = UseId(*self.packs.elements(raw).get(index)?);
        Some(self.decorate_argument(argument, view.decoration))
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
        let view = *self.pack_views.get(pack.0);
        let PackSource::Raw(raw) = view.source else {
            return Err(Failure::new(
                "E_INTERNAL",
                "projected pack needs its session proof source",
            ));
        };
        let (array, start, end) = self.packs.layout(raw);
        if !self.pack_proofs.contains_key(&array) {
            let elements = self.packs.array(array).to_vec();
            let mut leaves = Vec::with_capacity(elements.len());
            let mut prefix = Vec::with_capacity(elements.len() + 1);
            prefix.push(self.closed);
            for element in elements {
                self.pack_evidence_steps += 1;
                let evidence = self.get(UseId(element)).evidence;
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
                array,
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
            self.pack_proofs[&array].prefix[end as usize]
        } else if end as usize + 1 == self.pack_proofs[&array].suffix.len() {
            self.pack_proofs[&array].suffix[start as usize]
        } else {
            let width = self.pack_proofs[&array].width;
            let (mut left, mut right) = (start as usize + width, end as usize + width);
            let mut proof = self.closed;
            while left < right {
                if left % 2 == 1 {
                    let part = self.pack_proofs[&array].tree[left];
                    self.pack_union_steps += 1;
                    proof = self.join(proof, part);
                    left += 1;
                }
                if right % 2 == 1 {
                    right -= 1;
                    let part = self.pack_proofs[&array].tree[right];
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
        if !matches!(
            failure.code,
            "E_NAME"
                | "E_MEMBER"
                | "E_VISIBILITY"
                | "E_ARITY"
                | "E_ARGUMENT_KIND"
                | "E_FAMILY_ARGUMENT_KIND"
                | "E_FAMILY_SIGNATURE"
                | "E_CONSTRAINT"
                | "E_NO_SPECIALIZATION"
                | "E_TEMPLATE_REQUIREMENT"
                | "E_CONSTANT_INVALID_VALUE"
                | "E_CONSTANT_OPERAND_TYPE"
                | "E_CONSTANT_RUNTIME"
                | "E_INDEX_TYPE"
                | "E_INDEX_EMPTY"
                | "E_PACK_LENGTH_MISMATCH"
                | "E_PACK_INDEX"
        ) {
            return Ok(false);
        }
        uses.contains(evidence, token, budget)
    }
}
