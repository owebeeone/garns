//! Join projections of one producer. For each condition emit the earliest
//! call for each distinct restriction of the caller map to that condition.
//! The last conjunction still removes exact duplicates in authored order.
use super::{Action, Chain, Changes, Maps, Rows};
use crate::dependence::{Atom, ConditionKind, Db, Dep, Fault, Node};
use std::collections::{BTreeMap, HashMap};
use std::hash::Hash;
use std::rc::Rc;

// A partition groups calls by what they substitute on a set of atoms.
// Missing entries are identity uses. Keep the sparse form so that n
// callers changing one different atom each do not create an n by n table.
#[derive(Default)]
struct Partition {
    calls: Vec<(usize, usize)>,
    representatives: Vec<usize>,
}

type Classes = Rc<Partition>;

impl Partition {
    // The input arrives in call order. Assign nonzero labels for explicit
    // changes. Call zero already contributes every row of its first view.
    fn build<T: Eq + Hash>(
        db: &mut Db,
        count: usize,
        changes: impl IntoIterator<Item = (usize, T)>,
    ) -> Classes {
        let mut classes = HashMap::new();
        let mut result = Self::default();
        let mut first_identity = 0;
        for (call, change) in changes {
            db.work().node_visits += 1;
            if call == first_identity {
                first_identity += 1;
            }
            let label = *classes.entry(change).or_insert_with(|| {
                result.representatives.push(call);
                call + 1
            });
            result.calls.push((call, label));
        }
        if first_identity < count {
            result.representatives.push(first_identity);
        }
        // A shared explicit replacement is as constant across calls as
        // an unchanged ambient dependency. Neither distinguishes a row.
        if result.representatives.len() <= 1 {
            return Classes::default();
        }
        result.representatives.retain(|&i| i != 0);
        Rc::new(result)
    }

    fn refine(db: &mut Db, count: usize, a: Classes, b: Classes) -> Classes {
        if a.calls.is_empty() {
            return b;
        }
        if b.calls.is_empty() || Rc::ptr_eq(&a, &b) {
            return a;
        }
        let mut pairs = BTreeMap::<usize, (usize, usize)>::new();
        db.work().node_visits += (a.calls.len() + b.calls.len()) as u64;
        for &(call, label) in &a.calls {
            pairs.entry(call).or_default().0 = label;
        }
        for &(call, label) in &b.calls {
            pairs.entry(call).or_default().1 = label;
        }
        Self::build(db, count, pairs)
    }
}

// Share the partition of a canonical set subtree across all the rows
// containing it. Ordinary and zip projections filter their uses differently.
struct Index {
    count: usize,
    atoms: HashMap<Atom, Classes>,
    memo: HashMap<Dep, Classes>,
}

impl Index {
    fn new(db: &mut Db, calls: &[&Changes], shapes: bool) -> Self {
        let mut inputs = HashMap::<Atom, Vec<(usize, Dep)>>::new();
        for (call, changes) in calls.iter().enumerate() {
            let edits = if shapes {
                &changes.shapes
            } else {
                &changes.ordinary
            };
            db.work().node_visits += edits.len() as u64;
            for &(atom, image) in &**edits {
                inputs.entry(atom).or_default().push((call, image));
            }
        }
        let count = calls.len();
        let atoms = inputs
            .into_iter()
            .map(|(atom, changes)| (atom, Partition::build(db, count, changes)))
            .collect();
        Self {
            count,
            atoms,
            memo: HashMap::new(),
        }
    }

    fn classes(&mut self, db: &mut Db, dep: Dep) -> Classes {
        db.work().node_visits += 1;
        if dep == Dep::default() || self.atoms.is_empty() {
            return Classes::default();
        }
        if let Some(answer) = self.memo.get(&dep) {
            return answer.clone();
        }
        let result = match db.node(dep) {
            Node::Leaf(atom) => self.atoms.get(&atom).cloned().unwrap_or_default(),
            Node::Fork(a, b) => {
                let left = self.classes(db, a);
                let right = self.classes(db, b);
                Partition::refine(db, self.count, left, right)
            }
        };
        self.memo.insert(dep, result.clone());
        result
    }
}

fn select<F>(db: &mut Db, rows: &Rows<F>, calls: &[&Changes]) -> Vec<Vec<usize>> {
    let mut selected = vec![Vec::new(); calls.len()];
    let mut ordinary = Index::new(db, calls, false);
    let mut shapes = Index::new(db, calls, true);
    for (position, row) in rows.iter().enumerate() {
        let classes = match &row.kind {
            ConditionKind::AnyOf(dep) => ordinary.classes(db, *dep),
            ConditionKind::Zip(entries) => {
                let mut result = Classes::default();
                for &(_, dep) in &**entries {
                    let entry = shapes.classes(db, dep);
                    result = Partition::refine(db, calls.len(), result, entry);
                }
                result
            }
        };
        db.work().node_visits += classes.representatives.len() as u64;
        for &call in &classes.representatives {
            selected[call].push(position);
        }
    }
    selected
}

pub(in crate::dependence) fn partials<'a, F: Fault + 'a>(
    db: &mut Db,
    chains: impl ExactSizeIterator<Item = Option<&'a Chain<F>>>,
) -> Vec<Option<Rows<F>>> {
    let mut result = vec![None; chains.len()];
    let mut related = HashMap::<u64, Vec<_>>::new();
    for (position, chain) in chains.enumerate() {
        let Some(chain) = chain else {
            continue;
        };
        if let Some(step) = &chain.last
            && let Action::Map(parent, changes) = &step.action
        {
            related
                .entry(*parent)
                .or_default()
                .push((position, chain, changes));
        }
    }
    for group in related.into_values().filter(|g| g.len() > 1) {
        let mut prior = group[0].1.clone();
        prior.last = prior.last.as_ref().unwrap().previous.clone();
        let rows = prior.resolve();
        let calls: Vec<_> = group.iter().map(|&(_, _, changes)| changes).collect();
        let positions = select(db, &rows, &calls);
        // Keep the first full chain available as the conjunction base.
        for ((position, _, changes), selected) in group.into_iter().zip(positions).skip(1) {
            let mut maps = Maps::default();
            maps.compose(&mut db.shared.borrow_mut(), changes);
            result[position] = Some(
                selected
                    .into_iter()
                    .map(|i| maps.apply(&db.shared, &rows[i]))
                    .collect(),
            );
        }
    }
    result
}
