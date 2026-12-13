//! Persistent recipe operations over the same canonical trie as projection.
//! The extra 32 root bits preserve pruning by bound symbol. A cursor holds
//! only outstanding siblings and remains usable across new insertions.
use super::{Atom, Db, Dep, Node, Sets};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SetMetrics {
    pub nodes_allocated: u64,
    pub lookups: u64,
    pub iteration_visits: u64,
}

pub struct Cursor {
    pending: Vec<Dep>,
    live: Option<(Atom, u32, usize, usize)>,
}

impl Sets {
    fn remove(&mut self, set: Dep, key: u128, bit: u128, index: super::runs::Point) -> Dep {
        self.work.node_visits += 1;
        if set == Dep::default() {
            return set;
        }
        match self.node(set) {
            Node::Leaf(base, r) => self.without(base, r, index),
            Node::Fork(a, b) => {
                if key & bit == 0 {
                    let left = self.remove(a, key, bit >> 1, index);
                    self.fork(left, b)
                } else {
                    let right = self.remove(b, key, bit >> 1, index);
                    self.fork(a, right)
                }
            }
        }
    }
}

impl Db {
    pub fn set_metrics(&self) -> SetMetrics {
        let sets = self.shared.borrow();
        SetMetrics {
            nodes_allocated: (sets.nodes.len() + sets.runs.allocated) as u64,
            ..sets.observations
        }
    }

    pub fn set_len(&self, set: Dep) -> usize {
        if set == Dep::default() {
            0
        } else {
            self.shared.borrow().sizes[set.0 as usize - 1]
        }
    }

    pub fn contains(&self, mut set: Dep, atom: Atom) -> bool {
        let mut sets = self.shared.borrow_mut();
        let (key, index) = sets.key(atom);
        sets.observations.lookups += 1;
        let mut bit = 1u128 << super::ATOM_BITS;
        while set != Dep::default() {
            sets.work.node_visits += 1;
            match sets.node(set) {
                Node::Leaf(_, r) => return sets.includes(r, index),
                Node::Fork(a, b) => {
                    bit >>= 1;
                    set = if key & bit == 0 { a } else { b };
                }
            }
        }
        false
    }

    pub fn remove(&mut self, set: Dep, atom: Atom) -> Dep {
        let mut sets = self.shared.borrow_mut();
        let (key, index) = sets.key(atom);
        sets.remove(set, key, 1 << (super::ATOM_BITS - 1), index)
    }

    pub fn cursor(&self, set: Dep) -> Cursor {
        Cursor {
            pending: vec![set],
            live: None,
        }
    }

    pub fn next(&self, cursor: &mut Cursor) -> Option<Atom> {
        let mut sets = self.shared.borrow_mut();
        loop {
            if let Some((base, r, part, i)) = cursor.live.take() {
                let parts = sets.runs.parts(r);
                let s = parts[part];
                if i + 1 < s.n {
                    cursor.live = Some((base, r, part, i + 1));
                } else if part + 1 < parts.len() {
                    cursor.live = Some((base, r, part + 1, 0));
                }
                sets.observations.iteration_visits += 1;
                sets.work.node_visits += 1;
                return Some(sets.at(base, s.at(i)));
            }
            let id = cursor.pending.pop()?;
            sets.observations.iteration_visits += 1;
            sets.work.node_visits += 1;
            if id != Dep::default() {
                match sets.node(id) {
                    Node::Leaf(atom, 0) => return Some(atom),
                    Node::Leaf(atom, r) => cursor.live = Some((atom, r, 0, 0)),
                    Node::Fork(a, b) => cursor.pending.extend([b, a]),
                }
            }
        }
    }
}
