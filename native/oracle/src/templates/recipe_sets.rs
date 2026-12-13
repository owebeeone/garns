//! Persistent canonical sets of input witnesses. Every nonempty root uses the
//! same 35 key levels, so updates copy a fixed-width path and share untouched
//! subtrees. Neither a parent recipe nor an observer copies a growing suffix.
use super::guard_proofs::Facet;
use crate::intern::Interner;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) struct SetId(u32);

impl SetId {
    pub(super) fn index(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Atom {
    pub path: u32,
    pub facet: Facet,
}

impl Atom {
    fn key(self) -> u64 {
        let facet = match self.facet {
            Facet::Value => 0,
            Facet::Kind => 1,
            Facet::Type => 2,
            Facet::Validity => 3,
            Facet::Shape => 4,
            Facet::Member => 5,
        };
        (u64::from(self.path) << 3) | facet
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum SetNode {
    Empty,
    Atom(Atom),
    Branch {
        prefix: u64,
        bit: u8,
        left: SetId,
        right: SetId,
        len: u32,
    },
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Metrics {
    pub node_visits: u64,
    pub nodes_allocated: u64,
    pub unions: u64,
    pub lookups: u64,
    pub iteration_visits: u64,
    pub recipe_conversions: u64,
}

pub(super) struct RecipeSets {
    nodes: Interner<SetNode>,
    pub metrics: Metrics,
}

pub(super) struct Cursor {
    pending: Vec<SetId>,
}

impl Default for RecipeSets {
    fn default() -> Self {
        let mut nodes = Interner::default();
        nodes.intern(SetNode::Empty);
        Self {
            nodes,
            metrics: Metrics::default(),
        }
    }
}

impl RecipeSets {
    pub(super) fn empty(&self) -> SetId {
        SetId(0)
    }

    /// Read-only observer access does not count as semantic set work.
    pub(super) fn node(&self, set: SetId) -> SetNode {
        *self.nodes.get(set.0)
    }

    pub(super) fn len(&self, set: SetId) -> u32 {
        match self.node(set) {
            SetNode::Empty => 0,
            SetNode::Atom(_) => 1,
            SetNode::Branch { len, .. } => len,
        }
    }

    fn intern(&mut self, node: SetNode) -> SetId {
        let (id, fresh) = self.nodes.intern(node);
        self.metrics.nodes_allocated += u64::from(fresh);
        SetId(id)
    }

    pub(super) fn singleton(&mut self, atom: Atom) -> SetId {
        self.metrics.node_visits += 1;
        let key = atom.key();
        let mut set = self.intern(SetNode::Atom(atom));
        for bit in 0..35 {
            self.metrics.node_visits += 1;
            set = if key & (1u64 << bit) == 0 {
                self.branch(Self::prefix(key, bit), bit, set, self.empty())
            } else {
                self.branch(Self::prefix(key, bit), bit, self.empty(), set)
            };
        }
        set
    }

    fn prefix(key: u64, bit: u8) -> u64 {
        key & !((1u64 << (bit + 1)) - 1)
    }

    fn branch(&mut self, prefix: u64, bit: u8, left: SetId, right: SetId) -> SetId {
        if left.0 == 0 && right.0 == 0 {
            return self.empty();
        }
        self.intern(SetNode::Branch {
            prefix,
            bit,
            left,
            right,
            len: self.len(left) + self.len(right),
        })
    }

    /// Canonical union descends only where both tries overlap. Equal shared
    /// subtrees and empty sides stop immediately. The maximum depth is 35.
    pub(super) fn union(&mut self, left: SetId, right: SetId) -> SetId {
        self.metrics.unions += 1;
        self.metrics.node_visits += 2;
        if left == right || right.0 == 0 {
            return left;
        }
        if left.0 == 0 {
            return right;
        }
        match (self.node(left), self.node(right)) {
            (
                SetNode::Branch {
                    prefix,
                    bit,
                    left: ll,
                    right: lr,
                    ..
                },
                SetNode::Branch {
                    prefix: rp,
                    bit: rb,
                    left: rl,
                    right: rr,
                    ..
                },
            ) => {
                debug_assert_eq!((prefix, bit), (rp, rb));
                let low = self.union(ll, rl);
                let high = self.union(lr, rr);
                self.branch(prefix, bit, low, high)
            }
            _ => unreachable!("different atoms cannot occupy the same trie position"),
        }
    }

    pub(super) fn contains(&mut self, mut set: SetId, atom: Atom) -> bool {
        self.metrics.lookups += 1;
        let key = atom.key();
        loop {
            self.metrics.node_visits += 1;
            match self.node(set) {
                SetNode::Empty => return false,
                SetNode::Atom(found) => return found == atom,
                SetNode::Branch {
                    prefix,
                    bit,
                    left,
                    right,
                    ..
                } => {
                    if Self::prefix(key, bit) != prefix {
                        return false;
                    }
                    set = if key & (1u64 << bit) == 0 {
                        left
                    } else {
                        right
                    };
                }
            }
        }
    }

    pub(super) fn remove(&mut self, set: SetId, atom: Atom) -> SetId {
        self.metrics.node_visits += 1;
        match self.node(set) {
            SetNode::Atom(found) if found == atom => self.empty(),
            SetNode::Branch {
                prefix,
                bit,
                left,
                right,
                ..
            } if Self::prefix(atom.key(), bit) == prefix => {
                if atom.key() & (1u64 << bit) == 0 {
                    let left = self.remove(left, atom);
                    self.branch(prefix, bit, left, right)
                } else {
                    let right = self.remove(right, atom);
                    self.branch(prefix, bit, left, right)
                }
            }
            _ => set,
        }
    }

    pub(super) fn cursor(&self, set: SetId) -> Cursor {
        Cursor { pending: vec![set] }
    }

    pub(super) fn next(&mut self, cursor: &mut Cursor) -> Option<Atom> {
        while let Some(id) = cursor.pending.pop() {
            self.metrics.iteration_visits += 1;
            self.metrics.node_visits += 1;
            match self.node(id) {
                SetNode::Empty => {}
                SetNode::Atom(atom) => return Some(atom),
                SetNode::Branch { left, right, .. } => {
                    cursor.pending.push(right);
                    cursor.pending.push(left);
                }
            }
        }
        None
    }
}
