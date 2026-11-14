//! Canonical comparison identities are distinct from authored reference identities.
//! A declared type keeps its declaration/reference for the graph while first-order
//! matching can compare its underlying type. Pack normalization shares slices too.
use super::*;
use crate::intern::Interner;
use crate::packs::Packs;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    Atom(TermId),
    Application(u32, u32, Category),
    Pack(u32),
    Sequence(u32, Option<u32>),
    Member(u32, String),
    Surface(u32),
    ContextualField(u32, u32),
    IdentityRole(u32),
}

#[derive(Default)]
pub(super) struct Semantics {
    identities: Interner<Key>,
    roots: Vec<u32>,
    packs: Packs,
    /// Canonical full packs corresponding to each authored backing array.
    arrays: Vec<u32>,
    nodes: Vec<u32>,
}

impl Semantics {
    pub fn add_array(&mut self, terms: &[u32]) {
        self.arrays.push(
            self.packs.pack(
                terms
                    .iter()
                    .map(|&term| self.roots[term as usize])
                    .collect(),
            ),
        );
    }

    fn pack(&mut self, packs: &Packs, id: PackId) -> u32 {
        while self.nodes.len() < packs.count() {
            let node = self.nodes.len() as u32;
            let mapped = match packs.node(node) {
                crate::packs::PackNode::Leaf { array, start, end } => {
                    self.packs.sub(self.arrays[array as usize], start, end)
                }
                crate::packs::PackNode::Concat { left, right } => self
                    .packs
                    .concat(self.nodes[left as usize], self.nodes[right as usize]),
            };
            self.nodes.push(mapped);
        }
        self.nodes[id.0 as usize]
    }

    pub fn record(&mut self, term: &Term, id: TermId, packs: &Packs) {
        let key = match term {
            Term::Alias { target, .. } => {
                self.roots.push(self.roots[target.0 as usize]);
                return;
            }
            Term::Declared {
                reference,
                target,
                transparent,
            } => {
                let target = if *transparent { *target } else { *reference };
                self.roots.push(self.roots[target.0 as usize]);
                return;
            }
            Term::FamilyView { family, .. } => {
                self.roots.push(self.roots[family.0 as usize]);
                return;
            }
            Term::Application {
                family,
                arguments,
                category,
            } => Key::Application(
                self.roots[family.0 as usize],
                self.pack(packs, *arguments),
                *category,
            ),
            Term::Pack(pack) => Key::Pack(self.pack(packs, *pack)),
            Term::Sequence { fixed, tail } => Key::Sequence(
                self.pack(packs, *fixed),
                tail.map(|term| self.roots[term.0 as usize]),
            ),
            Term::Member { receiver, name } => {
                Key::Member(self.roots[receiver.0 as usize], name.clone())
            }
            Term::Surface(inner) => Key::Surface(self.roots[inner.0 as usize]),
            Term::ContextualField { referent, owner } => Key::ContextualField(
                self.roots[referent.0 as usize],
                self.roots[owner.0 as usize],
            ),
            Term::IdentityRole { owner } => Key::IdentityRole(self.roots[owner.0 as usize]),
            _ => Key::Atom(id),
        };
        self.roots.push(self.identities.intern(key).0);
    }

    pub fn pack_work(&self) -> crate::packs::PackWork {
        self.packs.work()
    }

    pub fn equal(&self, left: TermId, right: TermId) -> bool {
        self.roots[left.0 as usize] == self.roots[right.0 as usize]
    }
}
