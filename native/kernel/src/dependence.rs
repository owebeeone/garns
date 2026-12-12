//! Standalone dependence model (§§2.4–2.6). Handles belong to one Db.
//! Symbols are distinct producer-local bindings represented here by u32 IDs.
//! Only store allocation, projection memoisation and work counts are mutable.
//! The caller supplies bound uses, ownership at each boundary, and fault policy.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::{Index, IndexMut};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum InputPath {
    Root(u32),
    Binding(Path, u32),
    Element(Path, usize),
    Slice(Path, usize, usize),
    Argument(Path, usize),
    Family(Path),
    Target(Path),
    Reference(Path),
    Surface(Path),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Path {
    id: u32,
    root: u32,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Facet {
    Value,
    Kind,
    Type,
    Validity,
    Shape,
    Member,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Facets<T>([T; 6]);

impl<T> Index<Facet> for Facets<T> {
    type Output = T;

    fn index(&self, facet: Facet) -> &T {
        &self.0[facet as usize]
    }
}

impl<T> IndexMut<Facet> for Facets<T> {
    fn index_mut(&mut self, facet: Facet) -> &mut T {
        &mut self.0[facet as usize]
    }
}

pub type Atom = (Path, Facet);

/// Canonical set handle. Zero denotes the empty set at every trie depth.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Dep(u32);

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Node {
    Leaf(Atom),
    Fork(Dep, Dep),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Site(usize);

#[derive(Default)]
struct Bindings {
    roots: HashSet<u64>,
    uses: HashMap<Path, Facets<Dep>>,
}

// A leading one distinguishes prefixes with different numbers of leading
// zero bits. A prefix at this depth identifies a complete root symbol.
const ROOT_DEPTH: u64 = 1 << u32::BITS;

/// Counts semantic work, including condition and zip entry visits. Observing
/// the atoms of an answer in a test does not charge the operation under test.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Work {
    pub unions: u64,
    pub node_visits: u64,
    pub projection_misses: u64,
    pub path_steps: u64,
    pub classification_steps: u64,
}

#[derive(Default)]
pub struct Db {
    paths: Vec<InputPath>,
    ids: HashMap<InputPath, Path>,
    nodes: Vec<Node>,
    sets: HashMap<Node, Dep>,
    unions: HashMap<(Dep, Dep), Dep>,
    shapes: HashMap<Dep, Dep>,
    sites: Vec<Bindings>,
    projections: HashMap<(Site, Dep), (Dep, Dep)>,
    work: Work,
}

impl Db {
    pub fn metrics(&self) -> Work {
        self.work
    }

    /// Normalise indices through a view once, when interning the path. A
    /// previously interned slice already has a non-slice parent.
    pub fn path(&mut self, input: InputPath) -> Path {
        use InputPath::*;
        self.work.path_steps += 1;
        let input = match input {
            Element(p, i) | Slice(p, i, _) => {
                self.work.path_steps += 1;
                if let Slice(base, offset, _) = self.paths[p.id as usize] {
                    let shift = |i| offset.checked_add(i).expect("path offset overflow");
                    if let Slice(_, _, end) = input {
                        Slice(base, shift(i), shift(end))
                    } else {
                        Element(base, shift(i))
                    }
                } else {
                    input
                }
            }
            _ => input,
        };
        *self.ids.entry(input).or_insert_with(|| {
            let root = match input {
                Root(symbol) => symbol,
                Binding(p, _)
                | Element(p, _)
                | Slice(p, _, _)
                | Argument(p, _)
                | Family(p)
                | Target(p)
                | Reference(p)
                | Surface(p) => p.root,
            };
            let id = self.paths.len().try_into().expect("path store full");
            self.paths.push(input);
            Path { id, root }
        })
    }

    fn intern(&mut self, node: Node) -> Dep {
        self.work.node_visits += 1;
        *self.sets.entry(node).or_insert_with(|| {
            self.nodes.push(node);
            Dep(self.nodes.len().try_into().expect("dependence store full"))
        })
    }

    fn node(&self, dep: Dep) -> Node {
        self.nodes[dep.0 as usize - 1]
    }

    fn fork(&mut self, a: Dep, b: Dep) -> Dep {
        if a == Dep::default() && b == Dep::default() {
            return Dep::default();
        }
        self.intern(Node::Fork(a, b))
    }

    /// Fixed 32 root, 32 path and three facet bits. Leading with the root
    /// lets projection share entire untouched ambient subtrees.
    pub fn atom(&mut self, path: Path, facet: Facet) -> Dep {
        let key = (u128::from(path.root) << 35) | (u128::from(path.id) << 3) | facet as u128;
        let mut dep = self.intern(Node::Leaf((path, facet)));
        for bit in 0..67 {
            dep = if key & (1 << bit) == 0 {
                self.intern(Node::Fork(dep, Dep::default()))
            } else {
                self.intern(Node::Fork(Dep::default(), dep))
            };
        }
        dep
    }

    pub fn atoms(&self, dep: Dep) -> Vec<Atom> {
        let mut stack = vec![dep];
        let mut atoms = Vec::new();
        while let Some(set) = stack.pop() {
            if set != Dep::default() {
                match self.node(set) {
                    Node::Leaf(atom) => atoms.push(atom),
                    Node::Fork(a, b) => stack.extend([b, a]),
                }
            }
        }
        atoms
    }

    pub fn union(&mut self, a: Dep, b: Dep) -> Dep {
        self.work.unions += 1;
        self.work.node_visits += 2;
        if a == b || b == Dep::default() {
            return a;
        }
        if a == Dep::default() {
            return b;
        }
        // Shared uses can contain interleaved caller sets. Cache each pair
        // down the trie so merging growing prefixes shares their work too.
        let pair = if a.0 < b.0 { (a, b) } else { (b, a) };
        if let Some(&answer) = self.unions.get(&pair) {
            return answer;
        }
        let (Node::Fork(al, ar), Node::Fork(bl, br)) = (self.node(a), self.node(b)) else {
            panic!("distinct atoms at the same trie position");
        };
        let left = self.union(al, bl);
        let right = self.union(ar, br);
        let answer = self.intern(Node::Fork(left, right));
        self.unions.insert(pair, answer);
        answer
    }

    pub fn join(&mut self, a: Facets<Dep>, b: Facets<Dep>) -> Facets<Dep> {
        Facets(std::array::from_fn(|i| self.union(a.0[i], b.0[i])))
    }

    fn add_root(&mut self, roots: &mut HashSet<u64>, symbol: u32) {
        let mut prefix = ROOT_DEPTH | u64::from(symbol);
        while prefix != 0 {
            self.work.path_steps += 1;
            if !roots.insert(prefix) {
                break;
            }
            prefix >>= 1;
        }
    }

    /// The exact use at every path read under a bound root must be supplied.
    /// Unbound roots denote ambient inputs. An explicitly closed use is
    /// different from an unbound root.
    pub fn site(&mut self, bindings: impl IntoIterator<Item = (Path, Facets<Dep>)>) -> Site {
        let mut site = Bindings::default();
        for (path, uses) in bindings {
            self.work.path_steps += 1;
            self.add_root(&mut site.roots, path.root);
            assert!(site.uses.insert(path, uses).is_none(), "duplicate use");
        }
        self.sites.push(site);
        Site(self.sites.len() - 1)
    }

    pub fn project<T: Project>(&mut self, site: Site, value: &T) -> T {
        value.projected(self, site)
    }

    // Keep ambient subtrees at their original depth. Only replacements
    // are full-width sets. They already use caller coordinates, so this
    // substitution is simultaneous even if input and output paths overlap.
    fn substitute(&mut self, site: Site, dep: Dep, prefix: u64) -> (Dep, Dep) {
        self.work.node_visits += 1;
        if dep == Dep::default() {
            return (dep, dep);
        }
        if let Some(&answer) = self.projections.get(&(site, dep)) {
            return answer;
        }
        self.work.projection_misses += 1;
        if prefix != 0 {
            self.work.path_steps += 1;
            if !self.sites[site.0].roots.contains(&prefix) {
                let untouched = (dep, Dep::default());
                self.projections.insert((site, dep), untouched);
                return untouched;
            }
        }
        let answer = match self.node(dep) {
            Node::Leaf((path, facet)) => {
                self.work.path_steps += 1;
                let uses = &self.sites[site.0].uses;
                (
                    Dep::default(),
                    uses.get(&path).expect("missing bound input path")[facet],
                )
            }
            Node::Fork(a, b) => {
                let (l, r) = if (1..ROOT_DEPTH).contains(&prefix) {
                    (prefix * 2, prefix * 2 + 1)
                } else {
                    (0, 0)
                };
                let (ambient_a, mapped_a) = self.substitute(site, a, l);
                let (ambient_b, mapped_b) = self.substitute(site, b, r);
                (
                    self.fork(ambient_a, ambient_b),
                    self.union(mapped_a, mapped_b),
                )
            }
        };
        self.projections.insert((site, dep), answer);
        answer
    }

    // A general Shape use can include non-shape facts. Zip witnesses may
    // carry only Shape atoms, including after projection.
    fn shape_only(&mut self, dep: Dep) -> Dep {
        self.work.node_visits += 1;
        if dep == Dep::default() {
            return dep;
        }
        if let Some(&answer) = self.shapes.get(&dep) {
            return answer;
        }
        let answer = match self.node(dep) {
            Node::Leaf((_, Facet::Shape)) => dep,
            Node::Leaf(_) => Dep::default(),
            Node::Fork(a, b) => {
                let a = self.shape_only(a);
                let b = self.shape_only(b);
                self.fork(a, b)
            }
        };
        self.shapes.insert(dep, answer);
        answer
    }
}

pub trait Project {
    fn projected(&self, db: &mut Db, site: Site) -> Self;
}

impl Project for Dep {
    fn projected(&self, db: &mut Db, site: Site) -> Self {
        let (ambient, mapped) = db.substitute(site, *self, 1);
        db.union(ambient, mapped)
    }
}

impl Project for Facets<Dep> {
    fn projected(&self, db: &mut Db, site: Site) -> Self {
        Facets(self.0.map(|dep| db.project(site, &dep)))
    }
}

/// The model needs only a rejection policy and exact structured identity,
/// including the anchor and details when present.
pub trait Fault: Clone + Eq + Hash {
    fn permits_rejection(&self) -> bool;
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ConditionKind {
    AnyOf(Dep),
    Zip(Rc<[(u32, Dep)]>),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Condition<F> {
    pub fault: F,
    pub kind: ConditionKind,
}

impl<F> Condition<F> {
    fn width(&self) -> u64 {
        match &self.kind {
            ConditionKind::AnyOf(_) => 1,
            ConditionKind::Zip(entries) => 1 + entries.len() as u64,
        }
    }
}

/// A nonempty conjunction in authored order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Failure<F>(Rc<Group<F>>);

// The sized allocation lets Rc compare clones of even very wide groups
// without a second walk over their conditions.
#[derive(Debug, Eq, PartialEq)]
struct Group<F> {
    digest: u64,
    conditions: Box<[Condition<F>]>,
}

// Sharing a failure must also share the work of hashing a wide conjunction
// or zip. Equality still compares the actual conditions on hash collisions.
impl<F> Hash for Failure<F> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.digest.hash(state);
    }
}

impl<F: Hash> Failure<F> {
    fn new(conditions: Box<[Condition<F>]>) -> Self {
        let mut hash = DefaultHasher::new();
        conditions.hash(&mut hash);
        Self(Rc::new(Group {
            digest: hash.finish(),
            conditions,
        }))
    }

    pub fn one(fault: F, dep: Dep) -> Self {
        Self::new(Box::new([Condition {
            fault,
            kind: ConditionKind::AnyOf(dep),
        }]))
    }
}

impl<F> Failure<F> {
    pub fn conditions(&self) -> &[Condition<F>] {
        &self.0.conditions
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Classification<F> {
    pub soft: bool,
    pub fault: F,
}

impl Db {
    fn failure<F: Hash>(&mut self, conditions: Box<[Condition<F>]>) -> Failure<F> {
        assert!(!conditions.is_empty(), "missing mandatory failure");
        for condition in &*conditions {
            self.work.node_visits += condition.width();
        }
        Failure::new(conditions)
    }

    pub fn zip<F: Hash>(
        &mut self,
        fault: F,
        facts: impl IntoIterator<Item = (u32, Dep)>,
    ) -> Failure<F> {
        let entries: Rc<[_]> = facts.into_iter().collect();
        let mut mismatch = false;
        for &(length, dep) in &*entries {
            self.work.node_visits += 1;
            assert_eq!(dep, self.shape_only(dep), "zip requires shape atoms");
            mismatch |= length != entries[0].0;
        }
        assert!(mismatch, "zip requires a length mismatch");
        self.failure(Box::new([Condition {
            fault,
            kind: ConditionKind::Zip(entries),
        }]))
    }

    pub fn and<F: Fault>(&mut self, a: &Failure<F>, b: &Failure<F>) -> Failure<F> {
        self.and_all([a, b])
    }

    /// Collect many mandatory operands in one pass. Only this operation
    /// drops duplicate conditions, including exact fault and site identity.
    pub fn and_all<'a, F: Fault + 'a>(
        &mut self,
        failures: impl IntoIterator<Item = &'a Failure<F>>,
    ) -> Failure<F> {
        let mut groups = HashSet::new();
        let mut seen = HashSet::new();
        let mut conditions = Vec::new();
        for failure in failures {
            self.work.node_visits += 1;
            if !groups.insert(failure) {
                continue;
            }
            for condition in failure.conditions() {
                self.work.node_visits += condition.width();
                if seen.insert(condition) {
                    conditions.push(condition.clone());
                }
            }
        }
        self.failure(conditions.into())
    }

    pub fn close<F: Fault>(&mut self, failure: &Failure<F>) -> Failure<F> {
        self.work.node_visits += failure.conditions().len() as u64;
        self.failure(
            failure
                .conditions()
                .iter()
                .map(|c| Condition {
                    fault: c.fault.clone(),
                    kind: ConditionKind::AnyOf(Dep::default()),
                })
                .collect(),
        )
    }

    pub fn causes<F>(&mut self, failure: &Failure<F>) -> Dep {
        let mut deps = Dep::default();
        for condition in failure.conditions() {
            self.work.node_visits += 1;
            match &condition.kind {
                ConditionKind::AnyOf(dep) => deps = self.union(deps, *dep),
                ConditionKind::Zip(entries) => {
                    for &(_, dep) in &**entries {
                        self.work.node_visits += 1;
                        deps = self.union(deps, dep);
                    }
                }
            }
        }
        deps
    }

    /// Exhaustion deliberately collapses the candidates' individual faults.
    pub fn any<F: Fault>(&mut self, fault: F, candidates: &[Failure<F>]) -> Failure<F> {
        let mut deps = Dep::default();
        let mut seen = HashSet::new();
        for candidate in candidates {
            self.work.node_visits += 1;
            if seen.insert(candidate) {
                let cause = self.causes(candidate);
                deps = self.union(deps, cause);
            }
        }
        Failure::one(fault, deps)
    }

    /// The caller selects the roots in scope for this boundary (§2.6).
    /// A memo belongs to this call alone, never to the shared failure.
    pub fn classify<F: Fault>(&mut self, failure: &Failure<F>, roots: &[u32]) -> Classification<F> {
        self.work.classification_steps += roots.len() as u64;
        let mut owned = HashSet::new();
        for &symbol in roots {
            self.add_root(&mut owned, symbol);
        }
        let mut memo = HashMap::new();
        let hard = failure.conditions().iter().find(|condition| {
            self.work.classification_steps += 1;
            let mut eligible = |dep| self.has_owned(dep, 1, &owned, &mut memo);
            if !condition.fault.permits_rejection() {
                return true;
            }
            match &condition.kind {
                ConditionKind::AnyOf(dep) => !eligible(*dep),
                ConditionKind::Zip(entries) => {
                    // Some common length is possible iff all fixed entries agree.
                    let mut fixed = None;
                    for &(length, dep) in &**entries {
                        if !eligible(dep) && *fixed.get_or_insert(length) != length {
                            return true;
                        }
                    }
                    false
                }
            }
        });
        Classification {
            soft: hard.is_none(),
            fault: hard.unwrap_or(&failure.conditions()[0]).fault.clone(),
        }
    }

    fn has_owned(
        &mut self,
        dep: Dep,
        prefix: u64,
        roots: &HashSet<u64>,
        memo: &mut HashMap<Dep, bool>,
    ) -> bool {
        self.work.classification_steps += 1;
        if dep == Dep::default() {
            return false;
        }
        if let Some(&answer) = memo.get(&dep) {
            return answer;
        }
        self.work.path_steps += 1;
        if !roots.contains(&prefix) {
            return false;
        }
        if prefix >= ROOT_DEPTH {
            return true;
        }
        self.work.node_visits += 1;
        let Node::Fork(a, b) = self.node(dep) else {
            panic!("incomplete root path");
        };
        let answer = self.has_owned(a, prefix * 2, roots, memo)
            || self.has_owned(b, prefix * 2 + 1, roots, memo);
        memo.insert(dep, answer);
        answer
    }
}

impl<F: Fault> Project for Failure<F> {
    fn projected(&self, db: &mut Db, site: Site) -> Self {
        let mut conditions = Vec::with_capacity(self.conditions().len());
        for condition in self.conditions() {
            db.work.node_visits += 1;
            let kind = match &condition.kind {
                ConditionKind::AnyOf(d) => ConditionKind::AnyOf(db.project(site, d)),
                ConditionKind::Zip(entries) => {
                    let mut facts = Vec::with_capacity(entries.len());
                    for &(length, dep) in &**entries {
                        db.work.node_visits += 1;
                        let projected = db.project(site, &dep);
                        facts.push((length, db.shape_only(projected)));
                    }
                    ConditionKind::Zip(facts.into())
                }
            };
            conditions.push(Condition {
                fault: condition.fault.clone(),
                kind,
            });
        }
        db.failure(conditions.into())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Boolean {
    And,
    Or,
    Implies,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Operand<F> {
    Known(bool, Facets<Dep>),
    Pending,
    /// Pending value plus validation still to discharge at the owning boundary.
    /// Project the conditions for that caller. If all are soft, keep Pending
    /// and recheck on binding. Otherwise report the first hard fault.
    PendingValidation(Failure<F>),
    Failed(Failure<F>),
}

impl Db {
    /// R15 determines the value. D-17 independently requires validation.
    /// A pending value cannot become a known value from a later operand,
    /// but neither can it suppress an independent error in that operand.
    pub fn decisive<F: Fault>(
        &mut self,
        op: Boolean,
        operands: impl IntoIterator<Item = Operand<F>>,
    ) -> Operand<F> {
        use Facet::{Validity, Value};
        use Operand::{Failed, Known, Pending, PendingValidation};
        let mut deps = Facets::default();
        let mut failures = Vec::new();
        let mut pending = false;
        let mut count = 0usize;
        for operand in operands {
            self.work.node_visits += 1;
            count += 1;
            match operand {
                Failed(failure) => {
                    if failures.is_empty() && self.fixed(&failure) {
                        return Failed(failure);
                    }
                    failures.push(failure);
                }
                PendingValidation(checks) => {
                    pending |= failures.is_empty();
                    failures.push(checks);
                }
                _ if !failures.is_empty() && !pending => {}
                Pending => pending = true,
                Known(value, facets) => {
                    let decides = match op {
                        Boolean::And => !value,
                        Boolean::Or => value,
                        Boolean::Implies => value == (count == 2),
                    };
                    if pending {
                        if decides {
                            break;
                        }
                        continue;
                    }
                    deps[Validity] = self.union(deps[Validity], facets[Validity]);
                    if decides {
                        deps[Value] = facets[Value];
                        return Known(op != Boolean::And, deps);
                    }
                    deps[Value] = self.union(deps[Value], facets[Value]);
                }
            }
        }
        if !failures.is_empty() {
            let reasons = if failures.len() == 1 {
                failures.pop().unwrap()
            } else {
                self.and_all(&failures)
            };
            return if pending {
                PendingValidation(reasons)
            } else {
                Failed(reasons)
            };
        }
        assert!(
            count > 0 && (op != Boolean::Implies || count == 2),
            "missing Boolean operand"
        );
        if pending {
            Pending
        } else {
            Known(op == Boolean::And, deps)
        }
    }

    fn fixed<F: Fault>(&mut self, failure: &Failure<F>) -> bool {
        failure.conditions().iter().all(|c| {
            self.work.node_visits += 1;
            !c.fault.permits_rejection() || c.kind == ConditionKind::AnyOf(Dep::default())
        })
    }
}
