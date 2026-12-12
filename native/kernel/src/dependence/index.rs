//! Persistent binary radix map. Branches split on the highest differing
//! bit, so traversal and drop depth are bounded by the width of the key.
//! A subtree's dependency summary allows whole ambient branches to pass
//! through unchanged, even when their conditions are interleaved in source.
use super::{Db, Dep, ROOT_DEPTH, Site};
use std::cell::OnceCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub(super) struct Tree<T>(Rc<Node<T>>);

#[derive(Debug)]
struct Node<T> {
    sample: u128,
    deps: OnceCell<Dep>,
    update: Option<(Dep, Dep)>,
    size: usize,
    active: bool,
    value: Value<T>,
}

#[derive(Debug)]
enum Value<T> {
    Item(T),
    Fork(u128, Tree<T>, Tree<T>),
}

impl<T> Tree<T> {
    pub(super) fn item(key: u64, value: T, deps: Dep) -> Self {
        Self::leaf(key, value, deps, false)
    }

    pub(super) fn active(&self) -> bool {
        self.0.active
    }

    pub(super) fn leaf(key: u64, value: T, deps: Dep, active: bool) -> Self {
        Self(Rc::new(Node {
            sample: key.into(),
            deps: OnceCell::from(deps),
            update: None,
            size: 1,
            active,
            value: Value::Item(value),
        }))
    }

    // An exact union is needed only for consumers of all causes or for
    // ambiguous prefixes. Charge it when requested and share the answer.
    pub(super) fn deps(&self, db: &mut Db) -> Dep {
        db.work.node_visits += 1;
        *self.0.deps.get_or_init(|| {
            if let Some((old, added)) = self.0.update {
                return if added == old || added == Dep::default() {
                    old
                } else {
                    db.union(old, added)
                };
            }
            let Value::Fork(_, a, b) = &self.0.value else {
                panic!("missing dependency")
            };
            let x = a.deps(db);
            let y = b.deps(db);
            if x == y { x } else { db.union(x, y) }
        })
    }

    fn sample(&self, db: &mut Db) -> u128 {
        if let Value::Item(_) = &self.0.value {
            let dep = self.deps(db);
            db.tag(self.0.sample as u64, dep)
        } else {
            self.0.sample
        }
    }

    pub(super) fn len(&self) -> usize {
        self.0.size
    }

    pub(super) fn get(&self, db: &mut Db, key: u64, dep: Dep) -> Option<&T> {
        let key = db.tag(key, dep);
        let mut node = self;
        loop {
            db.work.node_visits += 1;
            match &node.0.value {
                Value::Item(item) => return (node.0.sample as u64 == key as u64).then_some(item),
                Value::Fork(bit, low, high) => {
                    node = if key & bit == 0 { low } else { high };
                }
            }
        }
    }

    fn gather<'a>(&'a self, out: &mut Vec<(u64, &'a T)>) {
        match &self.0.value {
            Value::Item(item) => out.push((self.0.sample as u64, item)),
            Value::Fork(_, low, high) => {
                low.gather(out);
                high.gather(out);
            }
        }
    }

    pub(super) fn entries(&self, db: Option<&mut Db>) -> Vec<(u64, &T)> {
        if let Some(db) = db {
            db.work.node_visits += (2 * self.len() - 1) as u64;
        }
        let mut result = Vec::with_capacity(self.len());
        self.gather(&mut result);
        result
    }

    // Keys and split bits determine the tree shape. This exact comparison
    // skips immutable shared subtrees and never keys a lookup by address.
    pub(super) fn same(&self, db: &mut Db, other: &Self, eq: fn(&mut Db, &T, &T) -> bool) -> bool {
        db.work.node_visits += 2;
        if Rc::ptr_eq(&self.0, &other.0) {
            return true;
        }
        if self.0.sample != other.0.sample || self.len() != other.len() {
            return false;
        }
        match (&self.0.value, &other.0.value) {
            (Value::Item(a), Value::Item(b)) => eq(db, a, b),
            (Value::Fork(a, l, r), Value::Fork(b, x, y)) => {
                a == b && l.same(db, x, eq) && r.same(db, y, eq)
            }
            _ => false,
        }
    }

    pub(super) fn touched(&self, db: &mut Db, site: Site) -> Vec<(u64, &T)> {
        let mut memo = HashMap::new();
        let mut out = Vec::new();
        let mut stack = vec![self];
        while let Some(node) = stack.pop() {
            db.work.node_visits += 1;
            let tag = (node.0.sample >> 64) as u64;
            let touched = match &node.0.value {
                Value::Fork(bit, _, _) => {
                    db.work.path_steps += 1;
                    // Discard the 64-bit key and the differing prefix bit.
                    // A zero common prefix can mean mixed prefix widths
                    // (inspect both children) or only closed leaves.
                    let shift = bit.ilog2().saturating_sub(63);
                    let common = tag >> shift;
                    if common == 0 {
                        shift != 0
                    } else if !db.sites[site.0].roots.contains(&common) {
                        false
                    } else if shift != 0 || common >= ROOT_DEPTH {
                        true
                    } else {
                        let deps = node.deps(db);
                        db.intersects(site, deps, 1, &mut memo)
                    }
                }
                _ => {
                    let deps = node.deps(db);
                    db.intersects(site, deps, 1, &mut memo)
                }
            };
            if !touched {
                continue;
            }
            match &node.0.value {
                Value::Item(item) => out.push((node.0.sample as u64, item)),
                Value::Fork(_, low, high) => stack.extend([low, high]),
            }
        }
        out
    }
}

impl<T: Clone> Tree<T> {
    fn fork(db: &mut Db, bit: u128, low: Self, high: Self, update: Option<(Dep, Dep)>) -> Self {
        Self(Rc::new(Node {
            sample: low.sample(db),
            deps: OnceCell::new(),
            update,
            size: low.len() + high.len(),
            active: low.active() || high.active(),
            value: Value::Fork(bit, low, high),
        }))
    }

    pub(super) fn put(&self, db: &mut Db, key: u64, item: T, deps: Dep) -> Self {
        self.put_leaf(db, key, item, deps, false)
    }

    pub(super) fn put_leaf(&self, db: &mut Db, key: u64, item: T, deps: Dep, active: bool) -> Self {
        db.work.node_visits += 1;
        // Each key denotes one immutable dependency. Adding a key to a
        // subtree whose union was already requested needs only one more
        // union. Removal always invalidates the old summary.
        let update = self.0.deps.get().copied().map(|old| (old, deps));
        let tagged = db.tag(key, deps);
        let xor = tagged ^ self.sample(db);
        let different = if xor == 0 { 0 } else { 1u128 << xor.ilog2() };
        if let Value::Fork(bit, low, high) = &self.0.value
            && different <= *bit
        {
            if tagged & bit == 0 {
                let left = low.put_leaf(db, key, item, deps, active);
                return Self::fork(db, *bit, left, high.clone(), update);
            }
            let right = high.put_leaf(db, key, item, deps, active);
            return Self::fork(db, *bit, low.clone(), right, update);
        }
        let other = Self::leaf(key, item, deps, active);
        if different == 0 {
            other
        } else if tagged & different == 0 {
            Self::fork(db, different, other, self.clone(), update)
        } else {
            Self::fork(db, different, self.clone(), other, update)
        }
    }

    pub(super) fn remove(&self, db: &mut Db, key: u64, dep: Dep) -> Option<Self> {
        let tagged = db.tag(key, dep);
        db.work.node_visits += 1;
        match &self.0.value {
            Value::Item(_) => {
                assert_eq!(key, self.0.sample as u64);
                None
            }
            Value::Fork(bit, low, high) => {
                if tagged & bit == 0 {
                    Some(match low.remove(db, key, dep) {
                        None => high.clone(),
                        Some(left) => Self::fork(db, *bit, left, high.clone(), None),
                    })
                } else {
                    Some(match high.remove(db, key, dep) {
                        None => low.clone(),
                        Some(right) => Self::fork(db, *bit, low.clone(), right, None),
                    })
                }
            }
        }
    }
}

impl Db {
    // Prefix the collision-free local key with the longest root prefix
    // shared by every atom. The leading one records its length, so even
    // a root of zero is distinct from a closed set (tag zero).
    fn tag(&mut self, key: u64, dep: Dep) -> u128 {
        if dep == Dep::default() {
            return key.into();
        }
        self.work.node_visits += 1;
        if let Some(&tag) = self.root_tags.get(&dep) {
            return ((tag as u128) << 64) | u128::from(key);
        }
        let mut curr = dep;
        let mut tag = 1;
        while tag < ROOT_DEPTH {
            self.work.node_visits += 1;
            self.work.path_steps += 1;
            let super::Node::Fork(a, b) = self.node(curr) else {
                panic!("short root")
            };
            if a == Dep::default() {
                curr = b;
                tag = tag * 2 + 1;
            } else if b == Dep::default() {
                curr = a;
                tag *= 2;
            } else {
                break;
            }
        }
        self.root_tags.insert(dep, tag);
        ((tag as u128) << 64) | u128::from(key)
    }

    fn intersects(
        &mut self,
        site: Site,
        set: Dep,
        prefix: u64,
        memo: &mut HashMap<Dep, bool>,
    ) -> bool {
        self.work.node_visits += 1;
        if set == Dep::default() {
            return false;
        }
        if let Some(&answer) = memo.get(&set) {
            return answer;
        }
        self.work.path_steps += 1;
        let answer = if !self.sites[site.0].roots.contains(&prefix) {
            false
        } else if prefix >= super::ROOT_DEPTH {
            true
        } else {
            let super::Node::Fork(a, b) = self.node(set) else {
                panic!("incomplete root path");
            };
            self.intersects(site, a, prefix * 2, memo)
                || self.intersects(site, b, prefix * 2 + 1, memo)
        };
        memo.insert(set, answer);
        answer
    }
}
