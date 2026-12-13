//! Compose substitutions backwards. Each use is expanded once
//! into the final coordinates even when many conditions share its atoms.
//! Keep the active and full supports current for validation and R14/R18.
use super::{Atom, Condition, ConditionKind, Db, Dep, Fault, Node, Sets, Site};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

mod fan;
pub(super) use fan::partials;

pub(super) type Rows<F> = Rc<[Condition<F>]>;
type Substitution = Rc<[(Atom, Dep)]>;

// A site may bind irrelevant inputs. Intern just the substitutions read
// by the producer, in deterministic trie order. The site cache also
// prevents hashing the same wide map at each of many uses.
#[derive(Default)]
pub(super) struct Mappings {
    interned: HashMap<Substitution, usize>,
    sites: HashMap<(Site, Dep, bool), (usize, Substitution)>,
    groups: HashMap<(u64, usize, usize), u64>,
}

struct Changes {
    ordinary: Substitution,
    shapes: Substitution,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Support {
    pub ordinary: Dep,
    pub shapes: Dep,
    pub zip: bool,
    pub active_zip: bool,
    pub active: Dep,
}

impl Support {
    fn join(&mut self, db: &mut Db, other: Self) {
        self.ordinary = db.union(self.ordinary, other.ordinary);
        self.shapes = db.union(self.shapes, other.shapes);
        self.zip |= other.zip;
        self.active_zip |= other.active_zip;
        self.active = db.union(self.active, other.active);
    }
}

enum Action<F> {
    Map(u64, Changes),
    And {
        before: Vec<Rows<F>>,
        after: Vec<Rows<F>>,
    },
}

struct Step<F> {
    previous: Option<Rc<Step<F>>>,
    action: Action<F>,
}

#[derive(Clone)]
pub(super) struct Chain<F> {
    sets: Rc<RefCell<Sets>>,
    first: Rows<F>,
    last: Option<Rc<Step<F>>>,
    pub support: Support,
    pub weight: usize,
}

// A long sequence must be safe to release on an ordinary thread stack.
impl<F> Drop for Chain<F> {
    fn drop(&mut self) {
        let mut cursor = self.last.take();
        while let Some(entry) = cursor {
            let Ok(step) = Rc::try_unwrap(entry) else {
                break;
            };
            cursor = step.previous;
        }
    }
}

impl<F: Fault> Chain<F> {
    pub fn new(db: &Db, first: Rows<F>, support: Support) -> Self {
        let weight = first.len();
        Self {
            sets: db.shared.clone(),
            first,
            last: None,
            support,
            weight,
        }
    }

    fn push(&mut self, action: Action<F>) {
        self.last = Some(Rc::new(Step {
            previous: self.last.take(),
            action,
        }));
    }

    pub fn project(&mut self, db: &mut Db, site: Site, parent: u64) -> Option<u64> {
        let previous = self.support;
        let (plain_id, ordinary) = db.changes(site, previous.ordinary, false);
        let (zip_id, shapes) = db.changes(site, previous.shapes, true);
        if ordinary.is_empty() && shapes.is_empty() {
            return None;
        }
        if !ordinary.is_empty() {
            self.support.ordinary = db.project(site, &previous.ordinary);
            self.support.active = if previous.active == previous.ordinary {
                self.support.ordinary
            } else {
                db.project(site, &previous.active)
            };
        }
        if !shapes.is_empty() {
            let projected = db.project(site, &previous.shapes);
            self.support.shapes = db.shape_only(projected);
        }
        self.push(Action::Map(parent, Changes { ordinary, shapes }));
        // Only an identical producer and both identical maps can share
        // a conjunction ID. Classification is always caller-specific.
        let key = (parent, plain_id, zip_id);
        if let Some(&id) = db.mappings.groups.get(&key) {
            return Some(id);
        }
        let id = db.next_group_id();
        db.mappings.groups.insert(key, id);
        Some(id)
    }

    pub fn join(&mut self, db: &mut Db, groups: Vec<(Rows<F>, Support)>, split: usize) {
        let mut before = Vec::new();
        let mut after = Vec::new();
        for (index, (rows, summary)) in groups.into_iter().enumerate() {
            db.work().node_visits += 1;
            self.weight += rows.len();
            self.support.join(db, summary);
            if index < split {
                before.push(rows);
            } else {
                after.push(rows);
            }
        }
        self.push(Action::And { before, after });
    }

    // Equal conditions stay equal under every substitution. The last
    // conjunction therefore subsumes all preceding duplicate removal.
    // Its trailing substitutions can create new duplicates and must run
    // only after that last conjunction. Do not normalize their result.
    pub fn resolve(&self) -> Rows<F> {
        let mut maps = Maps::default();
        let mut trailing = None;
        let mut before = Vec::new();
        let mut after = Vec::new();
        let mut cursor = self.last.as_deref();
        while let Some(step) = cursor {
            self.sets.borrow_mut().work.node_visits += 1;
            match &step.action {
                Action::Map(_, changes) => maps.compose(&mut self.sets.borrow_mut(), changes),
                Action::And {
                    before: front,
                    after: back,
                } => {
                    if trailing.is_none() {
                        trailing = Some(std::mem::take(&mut maps));
                    }
                    for rows in front {
                        for row in &**rows {
                            before.push(maps.apply(&self.sets, row));
                        }
                    }
                    for rows in back.iter().rev() {
                        for row in rows.iter().rev() {
                            after.push(maps.apply(&self.sets, row));
                        }
                    }
                }
            }
            cursor = step.previous.as_deref();
        }
        for row in &*self.first {
            before.push(maps.apply(&self.sets, row));
        }
        self.sets.borrow_mut().work.node_visits += after.len() as u64;
        before.extend(after.into_iter().rev());
        if let Some(mut suffix) = trailing {
            let mut seen = HashSet::new();
            before.retain(|row| {
                let width = match &row.kind {
                    ConditionKind::AnyOf(_) => 1,
                    ConditionKind::Zip(entries) => 1 + entries.len() as u64,
                };
                self.sets.borrow_mut().work.node_visits += width;
                seen.insert(row.clone())
            });
            if !suffix.ordinary.images.is_empty() || !suffix.shapes.images.is_empty() {
                for row in &mut before {
                    *row = suffix.apply(&self.sets, row);
                }
            }
        }
        before.into()
    }
}

#[derive(Default)]
struct Translation {
    images: HashMap<Atom, Dep>,
    // A change only invalidates subtrees on that atom's path. Keep one
    // most recent answer per subtree, even when the same large ambient
    // set occurs in conditions authored at different steps of the chain.
    version: u64,
    changed: HashMap<u128, u64>,
    memo: HashMap<Dep, (u64, Dep, Dep)>,
}

impl Translation {
    fn compose(&mut self, sets: &mut Sets, changes: &Substitution) {
        if changes.is_empty() {
            return;
        }
        // Derive all images before publishing any of them. A swap at one
        // site must not feed one of its replacements through the other.
        let mapped: Vec<_> = changes
            .iter()
            .map(|&(atom, dep)| (atom, self.translate(sets, dep)))
            .collect();
        sets.work.node_visits += mapped.len() as u64;
        self.version += 1;
        for (atom, dep) in mapped {
            if self.images.insert(atom, dep) == Some(dep) {
                continue;
            }
            let mut prefix = sets.key(atom).0;
            while prefix != 0 {
                sets.work.path_steps += 1;
                if self.changed.insert(prefix, self.version) == Some(self.version) {
                    break;
                }
                prefix >>= 1;
            }
        }
    }

    fn translate(&mut self, sets: &mut Sets, dep: Dep) -> Dep {
        if self.images.is_empty() || dep == Dep::default() {
            sets.work.node_visits += 1;
            return dep;
        }
        let (ambient, mapped) = self.substitute(sets, dep, 1);
        sets.union(ambient, mapped)
    }

    fn substitute(&mut self, sets: &mut Sets, dep: Dep, prefix: u128) -> (Dep, Dep) {
        sets.work.node_visits += 1;
        if dep == Dep::default() {
            return (dep, dep);
        }
        sets.work.path_steps += 1;
        let Some(&version) = self.changed.get(&prefix) else {
            return (dep, Dep::default());
        };
        if let Some(&(old, a, b)) = self.memo.get(&dep)
            && old == version
        {
            return (a, b);
        }
        sets.work.projection_misses += 1;
        let (ambient, mapped) = match sets.node(dep) {
            Node::Leaf(base, r) => {
                let mut mapped = Dep::default();
                for atom in sets.expand(base, r) {
                    let dest = self
                        .images
                        .get(&atom)
                        .copied()
                        .unwrap_or_else(|| sets.atom(atom.0, atom.1));
                    mapped = sets.union(mapped, dest);
                }
                (Dep::default(), mapped)
            }
            Node::Fork(a, b) => {
                let (aa, ma) = self.substitute(sets, a, prefix * 2);
                let (ab, mb) = self.substitute(sets, b, prefix * 2 + 1);
                (sets.fork(aa, ab), sets.union(ma, mb))
            }
        };
        self.memo.insert(dep, (version, ambient, mapped));
        (ambient, mapped)
    }
}

#[derive(Default)]
struct Maps {
    ordinary: Translation,
    shapes: Translation,
}

impl Maps {
    fn compose(&mut self, sets: &mut Sets, changes: &Changes) {
        self.ordinary.compose(sets, &changes.ordinary);
        self.shapes.compose(sets, &changes.shapes);
    }

    fn apply<F: Fault>(&mut self, sets: &RefCell<Sets>, row: &Condition<F>) -> Condition<F> {
        let kind = match &row.kind {
            ConditionKind::AnyOf(d) => {
                ConditionKind::AnyOf(self.ordinary.translate(&mut sets.borrow_mut(), *d))
            }
            ConditionKind::Zip(_) if self.shapes.images.is_empty() => {
                sets.borrow_mut().work.node_visits += 1;
                row.kind.clone()
            }
            ConditionKind::Zip(entries) => {
                let mut arena = sets.borrow_mut();
                ConditionKind::Zip(
                    entries
                        .iter()
                        .map(|&(length, dep)| (length, self.shapes.translate(&mut arena, dep)))
                        .collect(),
                )
            }
        };
        Condition {
            fault: row.fault.clone(),
            kind,
        }
    }
}

impl Db {
    // Record only changed atoms read by this producer. Shape-only uses
    // must filter each site's replacements before composition. An
    // intermediate value atom cannot reintroduce a shape at a later site.
    fn changes(&mut self, site: Site, input: Dep, shapes: bool) -> (usize, Substitution) {
        let key = (site, input, shapes);
        self.work().node_visits += 1;
        if let Some(hit) = self.mappings.sites.get(&key) {
            return hit.clone();
        }
        let substitutions = self.collect_changes(site, input, shapes);
        self.work().node_visits += substitutions.len() as u64;
        let next = self.mappings.interned.len();
        let (id, shared) = match self
            .mappings
            .interned
            .get_key_value(substitutions.as_slice())
        {
            Some((items, id)) => (*id, items.clone()),
            None => {
                let shared: Substitution = substitutions.into();
                self.mappings.interned.insert(shared.clone(), next);
                (next, shared)
            }
        };
        self.mappings.sites.insert(key, (id, shared.clone()));
        (id, shared)
    }

    fn collect_changes(&mut self, site: Site, input: Dep, shapes: bool) -> Vec<(Atom, Dep)> {
        if input == Dep::default() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut stack = vec![(input, 1u64)];
        while let Some((dep, prefix)) = stack.pop() {
            self.work().node_visits += 1;
            if dep == Dep::default() {
                continue;
            }
            if prefix != 0 {
                self.work().path_steps += 1;
                if !self.sites[site.0].roots.contains(&prefix) {
                    continue;
                }
            }
            match self.node(dep) {
                Node::Leaf(base, r) => {
                    for atom in self.expand(base, r) {
                        let mut use_dep = self.sites[site.0]
                            .uses
                            .get(&atom.0)
                            .expect("missing bound input path")[atom.1];
                        if shapes {
                            use_dep = self.shape_only(use_dep);
                        }
                        if !self.is_singleton(use_dep, atom) {
                            out.push((atom, use_dep));
                        }
                    }
                }
                Node::Fork(a, b) => {
                    if (1..super::ROOT_DEPTH).contains(&prefix) {
                        stack.extend([(a, prefix * 2), (b, prefix * 2 + 1)]);
                    } else {
                        stack.extend([(a, 0), (b, 0)]);
                    }
                }
            }
        }
        out
    }
}
