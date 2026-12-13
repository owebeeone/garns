//! Factor an ordered set of positions from equal path suffixes. A column
//! uses its first interned path as a stable trie key, independently of which
//! positions occur. Each nonzero range id names disjoint maximal closed
//! intervals. The same representation is used for individual insertions.
use super::{Atom, Db, Dep, Facet, HashMap, InputPath as I, Node, Path, Rc, Sets, Work, atom_prefix};

// Splitting starts into even and odd groups turns alternating advances (a pack
// forwarded through an inserted head) into two arithmetic progressions.
// Elements use (index, 0), slices use (start / 2, end).
pub(super) type Point = (usize, usize);
type Parts = Rc<[Span]>;
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Span {
    first: Point,
    pub(super) n: usize,
    rise: bool,
}
impl Span {
    pub(super) fn at(self, i: usize) -> Point {
        (self.first.0 + i, self.first.1 + if self.rise { i } else { 0 })
    }
    pub(super) fn index(self, p: Point) -> Option<usize> {
        let i = p.0.checked_sub(self.first.0)?;
        (i < self.n && self.at(i) == p).then_some(i)
    }
    fn skip(self, i: usize) -> Self {
        Self { first: self.at(i), n: self.n - i, rise: self.rise && self.n - i > 1 }
    }
    // Canonical left-to-right decomposition. The first two positions
    // determine the slope. A change of slope starts a fresh interval.
    fn append(mut self, out: &mut Vec<Self>) {
        if let Some(prev) = out.last_mut() {
            let last = prev.at(prev.n - 1);
            if last.0.checked_add(1) == Some(self.first.0)
                && let Some(delta @ 0..=1) = self.first.1.checked_sub(last.1)
                && (prev.n == 1 || prev.rise == (delta == 1))
            {
                prev.rise = delta == 1;
                if self.n == 1 || self.rise == prev.rise {
                    prev.n = prev.n.checked_add(self.n).expect("dependency size overflow");
                    return;
                }
                prev.n = prev.n.checked_add(1).expect("dependency size overflow");
                self = self.skip(1);
            }
        }
        out.push(self);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Axis {
    Elements(Path, usize, bool),
    Slices(Path, usize),
}
#[derive(Default)]
pub(super) struct Runs {
    axes: HashMap<Axis, Path>,
    columns: HashMap<Path, (Axis, Point)>,
    paths: HashMap<(Axis, Point), Path>,
    pub(super) allocated: usize,
    ids: HashMap<Parts, u32>,
    pub(super) ranges: Vec<Parts>,
}
impl Runs {
    pub(super) fn register(&mut self, input: I, path: Path, paths: &[I]) {
        let (axis, i) = match input {
            I::Element(p, i) if matches!(paths[p.id as usize], I::Root(_)) => {
                (Axis::Elements(p, 0, false), (i, 0))
            }
            I::Slice(p, i, end) if matches!(paths[p.id as usize], I::Root(_)) => {
                (Axis::Slices(p, i % 2), (i / 2, end))
            }
            I::Argument(p, 0) | I::Family(p) => {
                let Some(&(Axis::Elements(parent, n, false), i)) = self.columns.get(&p) else { return };
                let family = matches!(input, I::Family(_));
                (Axis::Elements(parent, n + usize::from(!family), family), i)
            }
            _ => return,
        };
        self.axes.entry(axis).or_insert(path);
        self.columns.insert(path, (axis, i));
        self.paths.insert((axis, i), path);
    }

    fn coordinate(&self, atom: Atom) -> Option<(Atom, Point)> {
        let &(axis, i) = self.columns.get(&atom.0)?;
        use Facet::{Kind, Type, Validity, Value};
        let supported = match axis {
            Axis::Slices(..) => atom.1 == Validity,
            Axis::Elements(_, 0, false) => matches!(atom.1, Kind | Type),
            Axis::Elements(..) => matches!(atom.1, Kind | Value),
        };
        supported.then(|| ((self.axes[&axis], atom.1), i))
    }
    pub(super) fn parts(&self, id: u32) -> &[Span] {
        &self.ranges[id as usize - 1]
    }
    pub(super) fn len(&self, id: u32) -> usize {
        if id == 0 {
            return 1;
        }
        self.parts(id).iter().try_fold(0usize, |n, s| n.checked_add(s.n)).expect("dependency size overflow")
    }
    fn intern(&mut self, parts: Vec<Span>, work: &mut Work) -> u32 {
        work.node_visits += parts.len() as u64;
        if let Some(&id) = self.ids.get(&*parts) {
            return id;
        }
        self.allocated += parts.len();
        let row: Parts = parts.into();
        self.ranges.push(row.clone());
        let id = self.ranges.len().try_into().expect("range store full");
        self.ids.insert(row, id);
        id
    }
    pub(super) fn merge(&mut self, x: u32, y: u32, work: &mut Work) -> u32 {
        let mut out = Vec::new();
        let mut a = self.parts(x).iter().copied();
        let mut b = self.parts(y).iter().copied();
        let (mut left, mut right) = (a.next(), b.next());
        while left.is_some() || right.is_some() {
            work.node_visits += 1;
            if left.is_none() || right.is_some_and(|r| r.first < left.unwrap().first) {
                std::mem::swap(&mut a, &mut b);
                std::mem::swap(&mut left, &mut right);
            }
            let span = left.unwrap();
            let mut take = span.n;
            if let Some(r) = right
                && r.first <= span.at(span.n - 1)
            {
                if span.first == r.first {
                    take = if span.rise == r.rise { span.n.min(r.n) } else { 1 };
                    right = if take == r.n { b.next() } else { Some(r.skip(take)) };
                } else {
                    take = (r.first.0 - span.first.0).max(1);
                }
            }
            Span { n: take, rise: take > 1 && span.rise, ..span }.append(&mut out);
            left = if take == span.n { a.next() } else { Some(span.skip(take)) };
        }
        self.intern(out, work)
    }
}
impl Sets {
    // A general site may have a different image for every position.
    // Share its projection of aligned subranges across growing prefixes.
    pub(super) fn split_run(&mut self, base: Atom, r: u32) -> Option<(Dep, Dep)> {
        if r == 0 {
            return None;
        }
        let [s] = self.runs.parts(r) else { return None };
        let s = *s;
        if s.n < 2 {
            return None;
        }
        let n = 1usize << (s.n - 1).ilog2();
        let mut leaf = |s: Span| {
            let id = self.runs.intern(vec![s], &mut self.work);
            self.intern(Node::Leaf(base, id))
        };
        Some((leaf(Span { n, rise: s.rise && n > 1, ..s }), leaf(s.skip(n))))
    }
    pub(super) fn key(&self, atom: Atom) -> (u128, Point) {
        let (base, i) = self.runs.coordinate(atom).unwrap_or((atom, (0, 0)));
        (atom_prefix(base), i)
    }
    pub(super) fn run(&mut self, atom: Atom, count: usize, rise: bool) -> Dep {
        if count == 0 {
            return Dep::default();
        }
        let (base, id) = if let Some((base, i)) = self.runs.coordinate(atom) {
            let slice = matches!(self.runs.columns[&atom.0].0, Axis::Slices(..));
            assert!(!rise || slice);
            let last = i.0.checked_add(count - 1).expect("position overflow");
            assert!(!slice || last <= usize::MAX / 2);
            assert!(!rise || i.1.checked_add(count - 1).is_some());
            (
                base,
                self.runs.intern(vec![Span { first: i, n: count, rise: rise && count > 1 }], &mut self.work),
            )
        } else {
            assert_eq!(count, 1, "not an indexed input");
            (atom, 0)
        };
        let leaf = self.intern(Node::Leaf(base, id));
        self.wrap(atom_prefix(base), leaf)
    }
    pub(super) fn at(&mut self, base: Atom, i: Point) -> Atom {
        let Some(&(axis, index)) = self.runs.columns.get(&base.0) else { return base };
        if i == index {
            return base;
        }
        if let Some(&p) = self.runs.paths.get(&(axis, i)) {
            return (p, base.1);
        }
        let path = match axis {
            Axis::Slices(p, low_bit) => self.path(I::Slice(p, i.0 * 2 + low_bit, i.1)),
            Axis::Elements(parent, n, family) => {
                let mut d = n;
                while d > 0 && !self.runs.paths.contains_key(&(Axis::Elements(parent, d, false), i)) {
                    d -= 1;
                }
                let mut p = if d == 0 {
                    self.path(I::Element(parent, i.0))
                } else {
                    self.runs.paths[&(Axis::Elements(parent, d, false), i)]
                };
                for _ in d..n {
                    p = self.path(I::Argument(p, 0));
                }
                if family { self.path(I::Family(p)) } else { p }
            }
        };
        (path, base.1)
    }
    pub(super) fn expand(&mut self, atom: Atom, id: u32) -> Vec<Atom> {
        if id == 0 {
            return vec![atom];
        }
        let parts = self.runs.ranges[id as usize - 1].clone();
        let mut out = Vec::new();
        for &s in &*parts {
            for i in 0..s.n {
                out.push(self.at(atom, s.at(i)));
            }
        }
        self.work.node_visits += out.len() as u64;
        out
    }
    pub(super) fn includes(&mut self, id: u32, i: Point) -> bool {
        if id == 0 {
            return true;
        }
        self.runs.parts(id).iter().any(|s| {
            self.work.node_visits += 1;
            s.index(i).is_some()
        })
    }
    pub(super) fn without(&mut self, base: Atom, id: u32, i: Point) -> Dep {
        if id == 0 {
            return Dep::default();
        }
        let mut out = Vec::new();
        for &s in self.runs.parts(id) {
            self.work.node_visits += 1;
            let Some(j) = s.index(i) else {
                s.append(&mut out);
                continue;
            };
            if j > 0 {
                Span { n: j, rise: s.rise && j > 1, ..s }.append(&mut out);
            }
            if j + 1 < s.n {
                s.skip(j + 1).append(&mut out);
            }
        }
        if out.is_empty() {
            return Dep::default();
        }
        let id = self.runs.intern(out, &mut self.work);
        self.intern(Node::Leaf(base, id))
    }
}
impl Db {
    pub fn has_runs(&self, dep: Dep) -> bool {
        dep.0 != 0 && self.shared.borrow().packed[dep.0 as usize - 1]
    }
    /// The owning input and the first element index or slice start.
    pub fn position(&self, atom: Atom) -> Option<(u32, usize)> {
        let sets = self.shared.borrow();
        let (_, i) = sets.runs.coordinate(atom)?;
        let start = match sets.paths[atom.0.id as usize] {
            I::Slice(_, start, _) => start,
            _ => i.0,
        };
        Some((atom.0.root, start))
    }
    /// Consecutive element positions with a common unary argument
    /// and family suffix, or every second slice start with a stationary
    /// or incrementing end. Other paths require a singleton.
    pub fn run(&mut self, first: Atom, count: usize, rise: bool) -> Dep {
        self.shared.borrow_mut().run(first, count, rise)
    }
    pub(super) fn expand(&self, base: Atom, id: u32) -> Vec<Atom> {
        self.shared.borrow_mut().expand(base, id)
    }
    pub(super) fn is_singleton(&self, dep: Dep, atom: Atom) -> bool {
        self.set_len(dep) == 1 && self.contains(dep, atom)
    }
    /// Each entry denotes the exact same atoms as run(first, count, rise).
    pub fn runs(&self, dep: Dep) -> Vec<(Atom, usize, bool)> {
        let mut sets = self.shared.borrow_mut();
        let mut stack = vec![dep];
        let mut out = Vec::new();
        while let Some(id) = stack.pop() {
            sets.work.node_visits += 1;
            sets.observations.iteration_visits += 1;
            if id == Dep::default() {
                continue;
            }
            match sets.node(id) {
                Node::Fork(a, b) => stack.extend([b, a]),
                Node::Leaf(atom, 0) => out.push((atom, 1, false)),
                Node::Leaf(base, r) => {
                    let ranges = sets.runs.ranges[r as usize - 1].clone();
                    for &s in &*ranges {
                        sets.work.node_visits += 1;
                        sets.observations.iteration_visits += 1;
                        out.push((sets.at(base, s.first), s.n, s.rise));
                    }
                }
            }
        }
        out
    }
}
