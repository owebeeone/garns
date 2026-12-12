//! Persistent recipe operations over the same canonical trie as projection.
//! The extra 32 root bits preserve pruning by bound symbol. A cursor holds
//! only outstanding siblings and remains usable across new insertions.
use super::{Atom, Db, Dep, Node, Sets, atom_prefix};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SetMetrics {
    pub nodes_allocated: u64,
    pub lookups: u64,
    pub iteration_visits: u64,
}

pub struct Cursor {
    pending: Vec<Dep>,
}

impl Sets {
    fn remove(&mut self, set: Dep, key: u128, bit: u128) -> Dep {
        self.work.node_visits += 1;
        if set == Dep::default() {
            return set;
        }
        match self.node(set) {
            Node::Leaf(atom) if atom_prefix(atom) == key => Dep::default(),
            Node::Leaf(_) => set,
            Node::Fork(a, b) => {
                if key & bit == 0 {
                    let left = self.remove(a, key, bit >> 1);
                    self.fork(left, b)
                } else {
                    let right = self.remove(b, key, bit >> 1);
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
            nodes_allocated: sets.nodes.len() as u64,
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
        let key = atom_prefix(atom);
        let mut sets = self.shared.borrow_mut();
        sets.observations.lookups += 1;
        let mut bit = 1u128 << super::ATOM_BITS;
        while set != Dep::default() {
            sets.work.node_visits += 1;
            match sets.node(set) {
                Node::Leaf(value) => return value == atom,
                Node::Fork(a, b) => {
                    bit >>= 1;
                    set = if key & bit == 0 { a } else { b };
                }
            }
        }
        false
    }

    pub fn remove(&mut self, set: Dep, atom: Atom) -> Dep {
        self.shared
            .borrow_mut()
            .remove(set, atom_prefix(atom), 1 << (super::ATOM_BITS - 1))
    }

    pub fn cursor(&self, set: Dep) -> Cursor {
        Cursor { pending: vec![set] }
    }

    pub fn next(&self, cursor: &mut Cursor) -> Option<Atom> {
        let mut sets = self.shared.borrow_mut();
        while let Some(id) = cursor.pending.pop() {
            sets.observations.iteration_visits += 1;
            sets.work.node_visits += 1;
            if id != Dep::default() {
                match sets.node(id) {
                    Node::Leaf(atom) => return Some(atom),
                    Node::Fork(a, b) => cursor.pending.extend([b, a]),
                }
            }
        }
        None
    }
}
