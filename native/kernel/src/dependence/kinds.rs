//! Group zip participants by shape dependence. Their original indices
//! preserve order even if distinct causes coincide after a projection.
use super::index::Tree;
use super::{ConditionKind, Db, Dep, Failure, Fault, Site};
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

pub(super) fn digest(value: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    value.hash(&mut h);
    h.finish()
}

#[derive(Clone, Debug)]
pub(super) enum Kind {
    Ordinary(Dep),
    Zip(Rc<Zip>),
}

#[derive(Debug)]
pub(super) struct Zip {
    key: u64,
    deps: Dep,
    groups: Tree<Lengths>,
    digest: u64,
    width: usize,
    view: OnceCell<Rc<[(u32, Dep)]>>,
}

#[derive(Clone, Debug)]
struct Lengths {
    entries: Tree<u32>,
    common: Option<u32>,
    digest: u64,
}

impl Lengths {
    fn one(index: usize, length: u32) -> Self {
        Self {
            entries: Tree::item(index as u64, length, Dep::default()),
            common: Some(length),
            digest: digest(&(index, length)),
        }
    }

    fn merge(&self, db: &mut Db, other: &Self) -> Self {
        let (mut result, extra) = if self.entries.len() >= other.entries.len() {
            (self.clone(), other)
        } else {
            (other.clone(), self)
        };
        if self.common != other.common {
            result.common = None;
        }
        result.digest = result.digest.wrapping_add(extra.digest);
        for (i, &length) in extra.entries.entries(Some(db)) {
            result.entries = result.entries.put(db, i, length, Dep::default());
        }
        result
    }

    fn contribution(&self, dep: Dep) -> u64 {
        self.digest.wrapping_mul(digest(&dep))
    }
}

impl Zip {
    fn ordered(&self, mut db: Option<&mut Db>) -> Rc<[(u32, Dep)]> {
        let mut out = vec![(0, Dep::default()); self.width];
        for (key, group) in self.groups.entries(db.as_deref_mut()) {
            for (i, &length) in group.entries.entries(db.as_deref_mut()) {
                out[i as usize] = (length, Dep(key as u32));
            }
        }
        out.into()
    }

    fn projected(self: &Rc<Self>, db: &mut Db, site: Site) -> Kind {
        let mut groups = Some(self.groups.clone());
        let mut digest = self.digest;
        let mut changes = Vec::new();
        for (key, group) in self.groups.touched(db, site) {
            let old = Dep(key as u32);
            let projected = db.project(site, &old);
            let new = db.shape_only(projected);
            if new != old {
                digest = digest
                    .wrapping_sub(group.contribution(old))
                    .wrapping_add(group.contribution(new));
                groups = groups.unwrap().remove(db, key, old);
                changes.push((new, group));
            }
        }
        if changes.is_empty() {
            return Kind::Zip(self.clone());
        }
        for (dep, group) in changes {
            groups = Some(db.add_lengths(groups, dep, group));
        }
        db.intern_zip(groups.unwrap(), digest, self.width)
    }
}

impl Kind {
    pub(super) fn key(&self) -> u64 {
        match self {
            Self::Ordinary(d) => u64::from(d.0),
            Self::Zip(z) => z.key,
        }
    }
    pub(super) fn deps(&self) -> Dep {
        match self {
            Self::Ordinary(d) => *d,
            Self::Zip(z) => z.deps,
        }
    }
    pub(super) fn project(&self, db: &mut Db, site: Site) -> Self {
        match self {
            Self::Ordinary(d) => Self::Ordinary(db.project(site, d)),
            Self::Zip(z) => z.projected(db, site),
        }
    }
    pub(super) fn render(&self, db: Option<&mut Db>) -> ConditionKind {
        match self {
            Self::Ordinary(d) => ConditionKind::AnyOf(*d),
            Self::Zip(z) => ConditionKind::Zip(z.view.get_or_init(|| z.ordered(db)).clone()),
        }
    }
    pub(super) fn satisfiable(
        &self,
        db: &mut Db,
        owned: &HashSet<u64>,
        memo: &mut HashMap<Dep, bool>,
    ) -> bool {
        match self {
            Self::Ordinary(dep) => db.has_owned(*dep, 1, owned, memo),
            Self::Zip(z) => {
                // Some common length is possible iff every fixed entry agrees.
                let mut fixed = None;
                for (key, group) in z.groups.entries(Some(db)) {
                    if !db.has_owned(Dep(key as u32), 1, owned, memo) {
                        let Some(length) = group.common else {
                            return false;
                        };
                        if *fixed.get_or_insert(length) != length {
                            return false;
                        }
                    }
                }
                true
            }
        }
    }
}

impl Db {
    fn add_lengths(
        &mut self,
        groups: Option<Tree<Lengths>>,
        dep: Dep,
        group: &Lengths,
    ) -> Tree<Lengths> {
        let key = u64::from(dep.0);
        let Some(groups) = groups else {
            return Tree::item(key, group.clone(), dep);
        };
        let value = match groups.get(self, key, dep) {
            None => group.clone(),
            Some(others) => others.merge(self, group),
        };
        groups.put(self, key, value, dep)
    }

    // The digest selects candidates only. Equal zip keys require the exact
    // same ordered lengths and dependencies, including all repetitions.
    fn intern_zip(&mut self, groups: Tree<Lengths>, digest: u64, width: usize) -> Kind {
        let zip = Zip {
            deps: groups.deps(self),
            key: self.next_group_id() + (1u64 << 32),
            groups,
            digest,
            width,
            view: OnceCell::new(),
        };
        if let Some(candidates) = self.zips.get(&digest).cloned() {
            for other in candidates {
                if width == other.width
                    && zip.groups.same(self, &other.groups, |db, a, b| {
                        a.entries
                            .same(db, &b.entries, |_, left, right| left == right)
                    })
                {
                    return Kind::Zip(other);
                }
            }
        }
        let shared = Rc::new(zip);
        self.zips.entry(digest).or_default().push(shared.clone());
        Kind::Zip(shared)
    }

    pub fn zip<F: Fault>(
        &mut self,
        fault: F,
        facts: impl IntoIterator<Item = (u32, Dep)>,
    ) -> Failure<F> {
        let mut groups = None;
        let mut first = None;
        let mut mismatch = false;
        let mut width = 0;
        let mut digest = 0u64;
        for (length, dep) in facts {
            self.work.node_visits += 1;
            assert_eq!(dep, self.shape_only(dep), "zip requires shape atoms");
            mismatch |= *first.get_or_insert(length) != length;
            let group = Lengths::one(width, length);
            digest = digest.wrapping_add(group.contribution(dep));
            groups = Some(self.add_lengths(groups, dep, &group));
            width += 1;
        }
        assert!(mismatch, "zip requires a length mismatch");
        Failure::single(fault, self.intern_zip(groups.unwrap(), digest, width))
    }
}
