//! Join several projections of one producer without visiting all its
//! unchanged conditions for every consumer. This index lives for one
//! conjunction only. Keys are exact atoms and canonical set nodes.
use super::{Chain, Changes, Maps, Rows};
use crate::dependence::{Atom, ConditionKind, Db, Dep, Fault, Node};
use std::collections::{BTreeSet, HashMap, HashSet, hash_map::Entry};

#[derive(Default)]
struct Index {
    leaf: HashMap<Atom, Dep>,
    parents: HashMap<Dep, Vec<Dep>>,
    positions: HashMap<Dep, Vec<usize>>,
}

impl Index {
    fn insert(&mut self, db: &mut Db, position: usize, root: Dep) {
        db.work().node_visits += 1;
        if root == Dep::default() {
            return;
        }
        self.positions.entry(root).or_default().push(position);
        let mut stack = vec![(root, None)];
        while let Some((dep, parent)) = stack.pop() {
            db.work().node_visits += 1;
            // Shared subtrees have several parents. Link each incoming
            // edge, but expand the subtree only on its first visit.
            match self.parents.entry(dep) {
                Entry::Occupied(mut old) => {
                    old.get_mut().extend(parent);
                    continue;
                }
                Entry::Vacant(new) => {
                    new.insert(parent.into_iter().collect());
                }
            }
            match db.node(dep) {
                Node::Leaf(atom) => {
                    self.leaf.insert(atom, dep);
                }
                Node::Fork(a, b) => {
                    for child in [a, b] {
                        if child != Dep::default() {
                            stack.push((child, Some(dep)));
                        }
                    }
                }
            }
        }
    }

    fn collect(&self, db: &mut Db, changes: &[(Atom, Dep)], output: &mut BTreeSet<usize>) {
        let mut seen = HashSet::new();
        let mut stack: Vec<Dep> = Vec::new();
        for (atom, _) in changes {
            db.work().node_visits += 1;
            stack.push(self.leaf[atom]);
        }
        while let Some(dep) = stack.pop() {
            db.work().node_visits += 1;
            if !seen.insert(dep) {
                continue;
            }
            if let Some(positions) = self.positions.get(&dep) {
                db.work().node_visits += positions.len() as u64;
                output.extend(positions);
            }
            stack.extend(&self.parents[&dep]);
        }
    }
}

struct Source<F> {
    rows: Rows<F>,
    ordinary: Index,
    shapes: Index,
    unseen: BTreeSet<usize>,
}

impl<F: Fault> Source<F> {
    fn new(db: &mut Db, rows: Rows<F>, first: &Changes) -> Self {
        let mut ordinary = Index::default();
        let mut shapes = Index::default();
        for (i, row) in rows.iter().enumerate() {
            match &row.kind {
                ConditionKind::AnyOf(dep) => ordinary.insert(db, i, *dep),
                ConditionKind::Zip(entries) => {
                    for &(_, dep) in &**entries {
                        shapes.insert(db, i, dep);
                    }
                }
            }
        }
        // The first full view already supplied the original form of
        // every row except those touched by its map.
        let mut unseen = BTreeSet::new();
        ordinary.collect(db, &first.ordinary, &mut unseen);
        shapes.collect(db, &first.shapes, &mut unseen);
        Self {
            rows,
            ordinary,
            shapes,
            unseen,
        }
    }

    fn project(&mut self, db: &mut Db, changes: &Changes) -> Rows<F> {
        let mut positions = BTreeSet::new();
        self.ordinary.collect(db, &changes.ordinary, &mut positions);
        self.shapes.collect(db, &changes.shapes, &mut positions);
        // Emit each untouched original once, at the first site that
        // leaves it untouched. All changed rows still need exact dedup.
        db.work().node_visits += self.unseen.len() as u64;
        self.unseen.retain(|&i| !positions.insert(i));
        let mut maps = Maps::default();
        maps.compose(&mut db.shared.borrow_mut(), changes);
        positions
            .into_iter()
            .map(|i| maps.apply(&db.shared, &self.rows[i]))
            .collect()
    }
}

pub(in crate::dependence) fn partials<'a, F: Fault + 'a>(
    db: &mut Db,
    chains: impl Iterator<Item = Option<&'a Chain<F>>>,
) -> Vec<Option<Rows<F>>> {
    let mut seen = HashMap::new();
    let mut sparse = HashMap::new();
    chains
        .map(|chain| {
            let chain = chain?;
            let last = chain.last.as_ref()?;
            let super::Action::Map(parent, changes) = &last.action else {
                return None;
            };
            let first = match seen.entry(*parent) {
                Entry::Vacant(entry) => {
                    entry.insert(changes);
                    return None;
                }
                Entry::Occupied(entry) => *entry.get(),
            };
            let source = sparse.entry(*parent).or_insert_with(|| {
                let mut prior = chain.clone();
                prior.last = last.previous.clone();
                Source::new(db, prior.resolve(), first)
            });
            Some(source.project(db, changes))
        })
        .collect()
}
