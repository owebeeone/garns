//! Standalone dependence model (§§2.4–2.6). Handles belong to one Db.
//! Symbols are distinct producer-local bindings represented here by u32 IDs.
//! Only store allocation, projection memoisation and work counts are mutable.
//! The caller supplies bound uses, ownership at each boundary, and fault policy.

use std::cell::{RefCell, RefMut};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::ops::{Index, IndexMut};
use std::rc::Rc;

mod composition;
#[path = "recipe_sets.rs"]
mod recipe_sets;
mod runs;
pub use recipe_sets::{Cursor, SetMetrics};
mod groups;
pub use groups::Failure;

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

// Fixed-width trie key and a leading one to distinguish prefixes.
const ATOM_BITS: u32 = 32 + 32 + 3;

fn atom_prefix((path, facet): Atom) -> u128 {
    (1 << ATOM_BITS) | (u128::from(path.root) << 35) | (u128::from(path.id) << 3) | facet as u128
}

/// Canonical set handle. Zero denotes the empty set at every trie depth.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Dep(u32);

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Node {
    Leaf(Atom, u32),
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
    pub matcher_steps: u64,
    pub ordering_pairs: u64,
    pub environment_steps: u64,
    pub bindings: u64,
    pub pack_elements: u64,
    pub instances: u64,
    pub frames: u64,
}

#[derive(Default)]
pub struct Db {
    serial: u64,
    mappings: composition::Mappings,

    shapes: HashMap<Dep, Dep>,
    sites: Vec<Bindings>,
    projections: HashMap<(Site, Dep), (Dep, Dep)>,
    shared: Rc<RefCell<Sets>>,
}

// Deferred conditions and their Db share canonical set identities and
// the same counters. Neither declarations nor query results live here.
#[derive(Default)]
struct Sets {
    nodes: Vec<Node>,
    sizes: Vec<usize>,
    packed: Vec<bool>,
    observations: SetMetrics,
    // Indexed like nodes. Each child has at most one canonical parent per
    // side when its sibling is empty. Zero means no such parent yet.
    unary_parents: Vec<[Dep; 2]>,
    // Leaves and forks without a unique nonempty child.
    sets: HashMap<Node, Dep>,
    // Each canonical leaf includes its base atom and run, so it determines
    // both the trie key and the payload within this store.
    wrapped: HashMap<Dep, Dep>,
    unions: HashMap<(Dep, Dep), Dep>,
    paths: Vec<InputPath>,
    ids: HashMap<InputPath, Path>,
    runs: runs::Runs,
    work: Work,
}

impl Sets {
    fn intern(&mut self, node: Node) -> Dep {
        self.work.node_visits += 1;
        let unary = match node {
            Node::Fork(Dep(0), Dep(0)) | Node::Leaf(..) => None,
            Node::Fork(child, Dep(0)) => Some((child.0 as usize - 1, 0)),
            Node::Fork(Dep(0), child) => Some((child.0 as usize - 1, 1)),
            Node::Fork(..) => None,
        };
        if let Some((child, side)) = unary {
            let parent = self.unary_parents[child][side];
            if parent != Dep::default() {
                return parent;
            }
        }

        let mut allocate = || {
            let len = |d: Dep| {
                if d.0 == 0 {
                    0
                } else {
                    self.sizes[d.0 as usize - 1]
                }
            };
            self.sizes.push(match node {
                Node::Leaf(_, r) => self.runs.len(r),
                Node::Fork(a, b) => len(a)
                    .checked_add(len(b))
                    .expect("dependency size overflow"),
            });
            let packed = |d: Dep| d.0 != 0 && self.packed[d.0 as usize - 1];
            self.packed.push(match node {
                Node::Leaf(..) => *self.sizes.last().unwrap() > 1,
                Node::Fork(a, b) => packed(a) || packed(b),
            });
            self.nodes.push(node);
            self.unary_parents.push([Dep::default(); 2]);
            Dep(self.nodes.len().try_into().expect("dependence store full"))
        };
        if let Some((child, side)) = unary {
            let parent = allocate();
            self.unary_parents[child][side] = parent;
            return parent;
        }
        *self.sets.entry(node).or_insert_with(allocate)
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
        self.run((path, facet), 1, false)
    }
    fn wrap(&mut self, base: Atom, run: u32) -> Dep {
        let leaf = self.intern(Node::Leaf(base, run));
        self.work.node_visits += 1;
        if let Some(&root) = self.wrapped.get(&leaf) {
            return root;
        }
        let key = atom_prefix(base);
        let mut dep = leaf;
        for bit in 0..ATOM_BITS {
            dep = if key & (1 << bit) == 0 {
                self.intern(Node::Fork(dep, Dep::default()))
            } else {
                self.intern(Node::Fork(Dep::default(), dep))
            };
        }
        self.wrapped.insert(leaf, dep);
        dep
    }

    pub fn atoms(&mut self, dep: Dep) -> Vec<Atom> {
        let mut stack = vec![dep];
        let mut atoms = Vec::new();
        while let Some(set) = stack.pop() {
            if set != Dep::default() {
                match self.node(set) {
                    Node::Leaf(atom, r) => atoms.extend(self.expand(atom, r)),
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
        if let (Node::Leaf(base, x), Node::Leaf(_, y)) = (self.node(a), self.node(b)) {
            let id = self.runs.merge(x, y, &mut self.work);
            return self.intern(Node::Leaf(base, id));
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
}
impl Db {
    pub(crate) fn work(&self) -> RefMut<'_, Work> {
        RefMut::map(self.shared.borrow_mut(), |s| &mut s.work)
    }

    pub fn metrics(&self) -> Work {
        self.shared.borrow().work
    }

    pub fn input(&self, path: Path) -> InputPath {
        self.shared.borrow().paths[path.id as usize]
    }

    pub fn path_count(&self) -> usize {
        self.shared.borrow().paths.len()
    }

    /// Normalise indices through a view once, when interning the path. A
    /// previously interned slice already has a non-slice parent.
    pub fn path(&mut self, input: InputPath) -> Path {
        self.shared.borrow_mut().path(input)
    }
}
impl Sets {
    fn path(&mut self, input: InputPath) -> Path {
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
            self.runs.register(input, Path { id, root }, &self.paths);
            Path { id, root }
        })
    }
}
impl Db {
    fn node(&self, dep: Dep) -> Node {
        self.shared.borrow().node(dep)
    }

    fn fork(&mut self, a: Dep, b: Dep) -> Dep {
        self.shared.borrow_mut().fork(a, b)
    }

    pub fn atom(&mut self, path: Path, facet: Facet) -> Dep {
        self.shared.borrow_mut().atom(path, facet)
    }
    pub fn atoms(&self, dep: Dep) -> Vec<Atom> {
        let mut sets = self.shared.borrow_mut();
        let before = sets.work;
        let atoms = sets.atoms(dep);
        sets.work = before;
        atoms
    }
    pub fn union(&mut self, a: Dep, b: Dep) -> Dep {
        self.shared.borrow_mut().union(a, b)
    }

    pub fn join(&mut self, a: Facets<Dep>, b: Facets<Dep>) -> Facets<Dep> {
        Facets(std::array::from_fn(|i| self.union(a.0[i], b.0[i])))
    }

    fn add_root(&mut self, roots: &mut HashSet<u64>, symbol: u32) {
        let mut prefix = ROOT_DEPTH | u64::from(symbol);
        while prefix != 0 {
            self.work().path_steps += 1;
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
            self.work().path_steps += 1;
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
        self.work().node_visits += 1;
        if dep == Dep::default() {
            return (dep, dep);
        }
        if let Some(&answer) = self.projections.get(&(site, dep)) {
            return answer;
        }
        self.work().projection_misses += 1;
        if prefix != 0 {
            self.work().path_steps += 1;
            if !self.sites[site.0].roots.contains(&prefix) {
                let untouched = (dep, Dep::default());
                self.projections.insert((site, dep), untouched);
                return untouched;
            }
        }
        let answer = match self.node(dep) {
            Node::Leaf(base, r) => {
                let pieces = self.shared.borrow_mut().split_run(base, r);
                if let Some((a, b)) = pieces {
                    let (_, l) = self.substitute(site, a, 0);
                    let (_, r) = self.substitute(site, b, 0);
                    (Dep::default(), self.union(l, r))
                } else {
                    let mut result = Dep::default();
                    for (path, facet) in self.expand(base, r) {
                        self.work().path_steps += 1;
                        let uses = &self.sites[site.0].uses;
                        let use_dep = uses.get(&path).expect("missing bound input path")[facet];
                        result = self.union(result, use_dep);
                    }
                    (Dep::default(), result)
                }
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
        self.work().node_visits += 1;
        if dep == Dep::default() {
            return dep;
        }
        if let Some(&answer) = self.shapes.get(&dep) {
            return answer;
        }
        let answer = match self.node(dep) {
            Node::Leaf((_, Facet::Shape), _) => dep,
            Node::Leaf(..) => Dep::default(),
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

    /// A limit makes the entire answer run-scoped, even when a different
    /// fault wins classification. Other synthetic faults are stable by default.
    fn is_limit(&self) -> bool {
        false
    }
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

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Classification<F> {
    pub soft: bool,
    pub fault: F,
}

impl Db {
    fn has_owned(
        &mut self,
        dep: Dep,
        prefix: u64,
        roots: &HashSet<u64>,
        memo: &mut HashMap<Dep, bool>,
    ) -> bool {
        self.work().classification_steps += 1;
        if dep == Dep::default() {
            return false;
        }
        if let Some(&answer) = memo.get(&dep) {
            return answer;
        }
        self.work().path_steps += 1;
        if !roots.contains(&prefix) {
            return false;
        }
        if prefix >= ROOT_DEPTH {
            return true;
        }
        self.work().node_visits += 1;
        let Node::Fork(a, b) = self.node(dep) else {
            panic!("incomplete root path");
        };
        let answer = self.has_owned(a, prefix * 2, roots, memo)
            || self.has_owned(b, prefix * 2 + 1, roots, memo);
        memo.insert(dep, answer);
        answer
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Boolean {
    And,
    Or,
    Implies,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Operand<F: Fault> {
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
            self.work().node_visits += 1;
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
                // R15. Once a failure requires validation, a later Boolean
                // cannot end it, even when the value was pending first.
                _ if !failures.is_empty() => {}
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
}

#[cfg(test)]
mod indexing {
    use super::{Dep, Facet, InputPath, Node, Sets};

    #[test]
    fn both_orientations_remain_canonical_across_growth() {
        let mut sets = Sets::default();
        let empty = Dep::default();
        assert_eq!(sets.fork(empty, empty), empty);
        assert!(sets.nodes.is_empty());

        let path = sets.path(InputPath::Root(0));
        let child = sets.atom(path, Facet::Value);
        let left = sets.fork(child, empty);
        let right = sets.fork(empty, child);
        assert_ne!(left, right);
        let pair = sets.fork(left, right);
        let capacity = sets.unary_parents.capacity();
        for i in 1..256 {
            let path = sets.path(InputPath::Root(i));
            let other = sets.atom(path, Facet::Type);
            let branch = sets.fork(child, other);
            assert_eq!(sets.fork(child, other), branch);
        }
        assert!(sets.unary_parents.capacity() > capacity);
        assert_eq!(sets.nodes.len(), sets.unary_parents.len());
        assert_eq!(sets.nodes.len(), sets.sizes.len());
        assert_eq!(sets.nodes.len(), sets.packed.len());
        assert_eq!(sets.sizes[pair.0 as usize - 1], 2);

        let count = sets.nodes.len();
        for i in 0..count {
            let node = sets.nodes[i];
            let id = Dep((i + 1) as u32);
            assert_eq!(sets.intern(node), id);
            match node {
                Node::Fork(_, Dep(0)) | Node::Fork(Dep(0), _) => {
                    assert!(!sets.sets.contains_key(&node));
                }
                _ => assert_eq!(sets.sets.get(&node), Some(&id)),
            }
        }
        assert_eq!(sets.nodes.len(), count);
    }
}
