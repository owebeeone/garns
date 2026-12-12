//! One persistent index of distinct condition kinds and, for each kind,
//! one persistent index of exact faults. Authored ordinals survive projection.
//! Only conjunction starts a new generation, hiding later duplicate ordinals.
use super::index::Tree;
use super::kinds::{Kind, digest};
use super::{Classification, Condition, Db, Dep, Fault, Project, Site};
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

#[derive(Clone)]
struct Row<F> {
    fault: F,
    first: i64,
    extra: Option<(u64, Tree<()>)>,
}

impl<F> Row<F> {
    fn new(fault: F, first: i64) -> Self {
        Self {
            fault,
            first,
            extra: None,
        }
    }

    fn repeats(&self, generation: u64) -> Option<&Tree<()>> {
        self.extra
            .as_ref()
            .filter(|(stamp, _)| *stamp == generation)
            .map(|(_, t)| t)
    }

    fn merge(&mut self, db: &mut Db, generation: u64, other: &Self) {
        let last = self.first.max(other.first) as u64;
        self.first = self.first.min(other.first);
        let mut extra = Tree::item(last, (), Dep::default());
        for tree in [self.repeats(generation), other.repeats(generation)]
            .into_iter()
            .flatten()
        {
            let mut smaller = tree.clone();
            if smaller.len() > extra.len() {
                std::mem::swap(&mut smaller, &mut extra);
            }
            for (ordinal, _) in smaller.entries(Some(db)) {
                extra = extra.put(db, ordinal, (), Dep::default());
            }
        }
        self.extra = Some((generation, extra));
    }
}

#[derive(Clone)]
struct Bucket<F> {
    kind: Kind,
    faults: Tree<Vec<Row<F>>>,
    count: usize,
}

impl<F: Fault> Bucket<F> {
    fn one(kind: Kind, row: Row<F>) -> Self {
        let allowed = row.fault.permits_rejection();
        let faults = Tree::leaf(digest(&row.fault), vec![row], Dep::default(), allowed);
        Self {
            kind,
            faults,
            count: 1,
        }
    }
}

impl<F: Fault> Bucket<F> {
    fn insert(&mut self, db: &mut Db, row: Row<F>, preserve: Option<u64>) {
        let hash = digest(&row.fault);
        let mut batch = self
            .faults
            .get(db, hash, Dep::default())
            .cloned()
            .unwrap_or_default();
        db.work.node_visits += batch.len() as u64;
        if let Some(old) = batch.iter_mut().find(|item| item.fault == row.fault) {
            if let Some(generation) = preserve {
                old.merge(db, generation, &row);
            } else if row.first < old.first {
                *old = row;
            } else {
                return;
            }
        } else {
            batch.push(row);
            self.count += 1;
        }
        let active = batch.iter().any(|row| row.fault.permits_rejection());
        self.faults = self
            .faults
            .put_leaf(db, hash, batch, Dep::default(), active);
    }

    fn active(&self) -> bool {
        self.faults.active() && !matches!(self.kind,Kind::Ordinary(d) if d==Dep::default())
    }

    fn merge(&mut self, db: &mut Db, other: &Self, generation: u64) {
        let mut source = other.clone();
        if source.count > self.count {
            std::mem::swap(self, &mut source);
        }
        for (_, batch) in source.faults.entries(Some(db)) {
            db.work.node_visits += batch.len() as u64;
            for row in batch {
                self.insert(db, row.clone(), Some(generation));
            }
        }
    }
}

#[derive(Clone)]
struct Table<F> {
    kinds: Option<Tree<Bucket<F>>>,
    start: i64,
    end: i64,
    count: usize,
    generation: u64,
}

impl<F> Table<F> {
    fn index(&self) -> &Tree<Bucket<F>> {
        self.kinds.as_ref().expect("nonempty failure")
    }

    fn ordered(&self, mut db: Option<&mut Db>) -> Vec<(&F, &Kind)> {
        let width = (self.end - self.start) as usize;
        if let Some(db) = db.as_deref_mut() {
            db.work.node_visits += width as u64;
        }
        let mut result = vec![None; width];
        for (_, bucket) in self.index().entries(db.as_deref_mut()) {
            for (_, batch) in bucket.faults.entries(db.as_deref_mut()) {
                for row in batch {
                    let value = Some((&row.fault, &bucket.kind));
                    result[(row.first - self.start) as usize] = value;
                    if let Some(extra) = row.repeats(self.generation) {
                        for (ordinal, _) in extra.entries(db.as_deref_mut()) {
                            result[(ordinal as i64 - self.start) as usize] = value;
                        }
                    }
                }
            }
        }
        result.into_iter().flatten().collect()
    }
}

impl<F: Fault> Table<F> {
    fn put(&mut self, db: &mut Db, bucket: Bucket<F>) {
        let key = bucket.kind.key();
        let deps = bucket.kind.deps();
        let active = bucket.active();
        self.count += bucket.count;
        self.kinds = Some(match &self.kinds {
            None => Tree::leaf(key, bucket, deps, active),
            Some(index) => index.put_leaf(db, key, bucket, deps, active),
        });
    }

    // Merge all occurrences of the smaller input into the larger one.
    // The ordinal offset handles prepend as well as append without moving
    // existing faults. A duplicate keeps its earliest position.
    fn add(&mut self, db: &mut Db, other: &Self, prepend: bool) {
        let width = other.end - other.start;
        let offset = if prepend {
            self.start -= width;
            self.start - other.start
        } else {
            self.end += width;
            self.end - other.end
        };
        for (key, source) in other.index().entries(Some(db)) {
            let mut bucket = self.index().get(db, key, source.kind.deps()).cloned();
            if let Some(old) = &bucket {
                self.count -= old.count;
            }
            for (_, batch) in source.faults.entries(Some(db)) {
                db.work.node_visits += batch.len() as u64;
                for item in batch {
                    let row = Row::new(item.fault.clone(), item.first + offset);
                    if let Some(target) = &mut bucket {
                        target.insert(db, row, None);
                    } else {
                        bucket = Some(Bucket::one(source.kind.clone(), row));
                    }
                }
            }
            self.put(db, bucket.unwrap());
        }
    }

    fn compact(&mut self, db: &mut Db) {
        if (self.end - self.start) as usize <= 2 * self.count {
            return;
        }
        // Reclaim holes from dropped duplicates only after they occupy
        // more than half of the ordinal range.
        let mut packed = Self {
            kinds: None,
            start: 0,
            end: 0,
            count: 0,
            generation: 0,
        };
        for (fault, kind) in self.ordered(Some(db)) {
            let row = Row::new(fault.clone(), packed.end);
            packed.end += 1;
            let bucket = match packed
                .kinds
                .as_ref()
                .and_then(|t| t.get(db, kind.key(), kind.deps()))
            {
                Some(old) => {
                    let mut new = old.clone();
                    packed.count -= old.count;
                    new.insert(db, row, None);
                    new
                }
                None => Bucket::one(kind.clone(), row),
            };
            packed.put(db, bucket);
        }
        *self = packed;
    }

    fn remap(&self, db: &mut Db, site: Option<Site>) -> Self {
        let changed = match site {
            Some(s) => self.index().touched(db, s),
            None => self.index().entries(Some(db)),
        };
        let mut result = self.clone();
        let mut updates = Vec::new();
        // Remove all old keys before inserting any new ones. A swap at a
        // site must not substitute an earlier replacement a second time.
        for (key, bucket) in changed {
            let kind = match site {
                Some(s) => bucket.kind.project(db, s),
                None => Kind::Ordinary(Dep::default()),
            };
            if kind.key() != key {
                result.kinds = result.index().remove(db, key, bucket.kind.deps());
                result.count -= bucket.count;
                updates.push(Bucket {
                    kind,
                    ..bucket.clone()
                });
            }
        }
        for mut item in updates {
            if let Some(old) = result
                .kinds
                .as_ref()
                .and_then(|t| t.get(db, item.kind.key(), item.kind.deps()))
            {
                result.count -= old.count;
                item.merge(db, old, self.generation);
            }
            result.put(db, item);
        }
        result
    }
}

/// Nonempty conjunction. The ordered slice is an observer view only.
/// Semantic operations use the persistent table and charge its traversals.
#[derive(Clone)]
pub struct Failure<F>(Rc<Group<F>>);

struct Group<F> {
    has_limit: bool,
    id: Option<u64>,
    table: Table<F>,
    view: OnceCell<Box<[Condition<F>]>>,
}

impl<F: Fault> Failure<F> {
    pub(super) fn single(fault: F, kind: Kind) -> Self {
        let has_limit = fault.is_limit();
        let bucket = Bucket::one(kind.clone(), Row::new(fault, 0));
        let active = bucket.active();
        let item = Tree::leaf(kind.key(), bucket, kind.deps(), active);
        let table = Table {
            kinds: Some(item),
            start: 0,
            end: 1,
            count: 1,
            generation: 0,
        };
        Self(Rc::new(Group {
            id: None,
            has_limit,
            table,
            view: OnceCell::new(),
        }))
    }

    pub fn one(fault: F, dep: Dep) -> Self {
        Self::single(fault, Kind::Ordinary(dep))
    }
}

impl<F> Failure<F> {
    /// No need to render every condition to choose a cache lifetime.
    pub fn has_limit(&self) -> bool {
        self.0.has_limit
    }
}

impl<F: Clone> Failure<F> {
    fn render(&self, mut db: Option<&mut Db>) -> &[Condition<F>] {
        self.0.view.get_or_init(|| {
            self.0
                .table
                .ordered(db.as_deref_mut())
                .into_iter()
                .map(|(fault, kind)| Condition {
                    fault: fault.clone(),
                    kind: kind.render(db.as_deref_mut()),
                })
                .collect()
        })
    }
    pub fn conditions(&self) -> &[Condition<F>] {
        self.render(None)
    }
}

impl<F: fmt::Debug> fmt::Debug for Failure<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(
                self.0
                    .table
                    .ordered(None)
                    .into_iter()
                    .map(|(a, b)| (a, b.render(None))),
            )
            .finish()
    }
}

impl<F: PartialEq> PartialEq for Failure<F> {
    fn eq(&self, other: &Self) -> bool {
        fn display<'a, F>((a, b): (&'a F, &Kind)) -> (&'a F, super::ConditionKind) {
            (a, b.render(None))
        }
        self.0.table.ordered(None).into_iter().map(display).eq(other
            .0
            .table
            .ordered(None)
            .into_iter()
            .map(display))
    }
}

impl<F: Eq> Eq for Failure<F> {}
impl<F: Hash> Hash for Failure<F> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let items = self.0.table.ordered(None);
        items.len().hash(h);
        for (fault, kind) in items {
            fault.hash(h);
            kind.render(None).hash(h);
        }
    }
}

impl Db {
    pub(super) fn next_group_id(&mut self) -> u64 {
        self.serial += 1;
        self.serial
    }
    fn failure<F>(&mut self, table: Table<F>, has_limit: bool) -> Failure<F> {
        let id = Some(self.next_group_id());
        Failure(Rc::new(Group {
            id,
            has_limit,
            table,
            view: OnceCell::new(),
        }))
    }

    /// Charge the first full ordered view when a consumer requests one.
    pub fn ordered<'a, F: Clone>(&mut self, failure: &'a Failure<F>) -> &'a [Condition<F>] {
        failure.render(Some(self))
    }

    pub fn and<F: Fault>(&mut self, a: &Failure<F>, b: &Failure<F>) -> Failure<F> {
        self.and_all([a, b])
    }

    pub fn and_all<'a, F: Fault + 'a>(
        &mut self,
        failures: impl IntoIterator<Item = &'a Failure<F>>,
    ) -> Failure<F> {
        let mut seen = HashSet::new();
        let mut groups = Vec::new();
        let mut has_limit = false;
        for failure in failures {
            has_limit |= failure.has_limit();
            self.work.node_visits += 1;
            if failure.0.id.is_none_or(|id| seen.insert(id)) {
                groups.push(&failure.0.table);
            }
        }
        let (i, base) = groups
            .iter()
            .copied()
            .enumerate()
            .max_by_key(|(_, g)| g.count)
            .expect("missing mandatory failure");
        let mut result = base.clone();
        result.generation += 1;
        for group in groups[..i].iter().rev() {
            result.add(self, group, true);
        }
        for group in &groups[i + 1..] {
            result.add(self, group, false);
        }
        result.compact(self);
        self.failure(result, has_limit)
    }

    pub fn close<F: Fault>(&mut self, failure: &Failure<F>) -> Failure<F> {
        let table = failure.0.table.remap(self, None);
        self.failure(table, failure.has_limit())
    }

    pub fn causes<F>(&mut self, failure: &Failure<F>) -> Dep {
        self.work.node_visits += 1;
        failure.0.table.index().deps(self)
    }

    pub fn any<F: Fault>(&mut self, fault: F, candidates: &[Failure<F>]) -> Failure<F> {
        let mut deps = Dep::default();
        for candidate in candidates {
            let cause = self.causes(candidate);
            deps = self.union(deps, cause);
        }
        Failure::one(fault, deps)
    }

    pub fn classify<F: Fault>(&mut self, failure: &Failure<F>, roots: &[u32]) -> Classification<F> {
        self.work.classification_steps += roots.len() as u64;
        let mut owned = HashSet::new();
        for &symbol in roots {
            self.add_root(&mut owned, symbol);
        }
        let mut memo = HashMap::new();
        let mut first = None;
        let mut hard = None;
        for (_, bucket) in failure.0.table.index().entries(Some(self)) {
            let permitted = bucket.kind.satisfiable(self, &owned, &mut memo);
            for (_, batch) in bucket.faults.entries(Some(self)) {
                for row in batch {
                    self.work.classification_steps += 1;
                    if first.is_none_or(|(at, _)| row.first < at) {
                        first = Some((row.first, &row.fault));
                    }
                    if (!permitted || !row.fault.permits_rejection())
                        && hard.is_none_or(|(at, _)| row.first < at)
                    {
                        hard = Some((row.first, &row.fault));
                    }
                }
            }
        }
        Classification {
            soft: hard.is_none(),
            fault: hard.or(first).unwrap().1.clone(),
        }
    }

    pub(super) fn fixed<F: Fault>(&mut self, failure: &Failure<F>) -> bool {
        self.work.node_visits += 1;
        !failure.0.table.index().active()
    }
}

impl<F: Fault> Project for Failure<F> {
    fn projected(&self, db: &mut Db, site: Site) -> Self {
        let table = self.0.table.remap(db, Some(site));
        db.failure(table, self.has_limit())
    }
}
