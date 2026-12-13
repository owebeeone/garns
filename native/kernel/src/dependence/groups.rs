//! A failure is a nonempty ordered conjunction. Its support answers
//! formation and exhaustion directly. The same immutable ordered view is
//! used for comparison, classification and reporting.
use super::composition::{Chain, Rows, Support};
use super::{Classification, Condition, ConditionKind, Db, Dep, Fault, Project, Site};
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

#[derive(Clone)]
pub struct Failure<F>(Rc<Group<F>>);

struct Group<F> {
    id: OnceCell<u64>,
    has_limit: bool,
    support: Support,
    chain: Option<Chain<F>>,
    view: OnceCell<Rows<F>>,
}

impl<F: Fault> Failure<F> {
    pub fn one(fault: F, dep: Dep) -> Self {
        let active = if fault.permits_rejection() {
            dep
        } else {
            Dep::default()
        };
        let support = Support {
            ordinary: dep,
            active,
            ..Support::default()
        };
        Self::single(fault, ConditionKind::AnyOf(dep), support)
    }

    fn single(fault: F, kind: ConditionKind, support: Support) -> Self {
        Self(Rc::new(Group {
            id: OnceCell::new(),
            has_limit: fault.is_limit(),
            support,
            chain: None,
            view: OnceCell::from(Rc::<[_]>::from([Condition { fault, kind }])),
        }))
    }

    // A standalone failure may be created without a Db. Assign its
    // local identity on first use. Equality still compares exact rows.
    fn id(&self, db: &mut Db) -> u64 {
        *self.0.id.get_or_init(|| db.next_group_id())
    }

    fn weight(&self) -> usize {
        match self.0.view.get() {
            Some(rows) => rows.len(),
            None => self.0.chain.as_ref().expect("deferred failure").weight,
        }
    }

    fn compose(&self, db: &Db) -> Chain<F> {
        // An inner boundary may already have inspected this failure.
        // Continue from those exact rows, including any duplicates created
        // by the last projection. Never replay an observed prefix.
        match self.0.view.get() {
            Some(rows) => Chain::new(db, rows.clone(), self.0.support),
            None => self.0.chain.as_ref().expect("deferred failure").clone(),
        }
    }

    fn rows(&self) -> &Rows<F> {
        self.0
            .view
            .get_or_init(|| self.0.chain.as_ref().expect("deferred failure").resolve())
    }

    pub fn conditions(&self) -> &[Condition<F>] {
        self.rows()
    }

    /// Do not force a deferred conjunction just to check its length.
    pub fn single_condition(&self) -> Option<&Condition<F>> {
        (self.weight() == 1).then(|| &self.conditions()[0])
    }
}
impl<F> Failure<F> {
    pub fn has_limit(&self) -> bool {
        self.0.has_limit
    }
}

impl<F: Fault + fmt::Debug> fmt::Debug for Failure<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.conditions().fmt(f)
    }
}

impl<F: Fault> PartialEq for Failure<F> {
    fn eq(&self, other: &Self) -> bool {
        self.conditions() == other.conditions()
    }
}
impl<F: Fault> Eq for Failure<F> {}
impl<F: Fault> Hash for Failure<F> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.conditions().hash(state);
    }
}

impl Db {
    pub(super) fn next_group_id(&mut self) -> u64 {
        self.serial += 1;
        self.serial
    }

    fn composed<F>(&self, id: u64, chain: Chain<F>, has_limit: bool) -> Failure<F> {
        Failure(Rc::new(Group {
            id: OnceCell::from(id),
            has_limit,
            support: chain.support,
            chain: Some(chain),
            view: OnceCell::new(),
        }))
    }

    pub fn zip<F: Fault>(
        &mut self,
        fault: F,
        facts: impl IntoIterator<Item = (u32, Dep)>,
    ) -> Failure<F> {
        let mut first = None;
        let mut mismatch = false;
        let mut shapes = Dep::default();
        let mut entries = Vec::new();
        for (length, dep) in facts {
            self.work().node_visits += 1;
            assert_eq!(dep, self.shape_only(dep), "zip requires shape atoms");
            mismatch |= *first.get_or_insert(length) != length;
            shapes = self.union(shapes, dep);
            entries.push((length, dep));
        }
        assert!(mismatch, "zip requires a length mismatch");
        let support = Support {
            shapes,
            zip: true,
            active_zip: fault.permits_rejection(),
            ..Support::default()
        };
        Failure::single(fault, ConditionKind::Zip(entries.into()), support)
    }

    /// The first full observation charges the shared work record, whether
    /// reached through this method or directly from the failure.
    pub fn ordered<'a, F: Fault>(&mut self, failure: &'a Failure<F>) -> &'a [Condition<F>] {
        failure.conditions()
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
            self.work().node_visits += 1;
            has_limit |= failure.has_limit();
            if seen.insert(failure.id(self)) {
                groups.push(failure);
            }
        }
        // Keep the largest chain shared. Appending and prepending a small
        // failure both avoid walking the growing group.
        let parts = super::composition::partials(self, groups.iter().map(|g| g.0.chain.as_ref()));
        let (i, base) = groups
            .iter()
            .copied()
            .enumerate()
            .filter(|(index, _)| parts[*index].is_none())
            .max_by_key(|(_, g)| g.weight())
            .expect("missing mandatory failure");
        let mut chain = base.compose(self);
        let mut extra = Vec::new();
        for (j, (g, part)) in groups.iter().zip(parts).enumerate() {
            if i != j {
                extra.push((part.unwrap_or_else(|| g.rows().clone()), g.0.support));
            }
        }
        chain.join(self, extra, i);
        let id = self.next_group_id();
        self.composed(id, chain, has_limit)
    }

    pub fn close<F: Fault>(&mut self, failure: &Failure<F>) -> Failure<F> {
        let support = failure.0.support;
        if !support.zip && support.ordinary == Dep::default() {
            return failure.clone();
        }
        let conditions = failure.conditions();
        self.work().node_visits += conditions.len() as u64;
        let view: Rows<F> = conditions
            .iter()
            .map(|c| Condition {
                fault: c.fault.clone(),
                kind: ConditionKind::AnyOf(Dep::default()),
            })
            .collect();
        Failure(Rc::new(Group {
            id: OnceCell::new(),
            has_limit: failure.has_limit(),
            support: Support::default(),
            chain: None,
            view: OnceCell::from(view),
        }))
    }

    pub fn causes<F>(&mut self, failure: &Failure<F>) -> Dep {
        self.work().node_visits += 1;
        let support = failure.0.support;
        self.union(support.ordinary, support.shapes)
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
        self.work().classification_steps += roots.len() as u64;
        let mut owned = HashSet::new();
        for &symbol in roots {
            self.add_root(&mut owned, symbol);
        }
        let mut memo = HashMap::new();
        let conditions = failure.conditions();
        let hard = conditions.iter().find(|condition| {
            self.work().classification_steps += 1;
            if !condition.fault.permits_rejection() {
                return true;
            }
            let mut eligible = |dep| self.has_owned(dep, 1, &owned, &mut memo);
            match &condition.kind {
                ConditionKind::AnyOf(dep) => !eligible(*dep),
                ConditionKind::Zip(entries) => {
                    let mut fixed = None;
                    for &(length, dep) in &**entries {
                        if !eligible(dep) && *fixed.get_or_insert(length) != length {
                            return true;
                        }
                    }
                    false
                }
            }
        });
        Classification {
            soft: hard.is_none(),
            fault: hard.unwrap_or(&conditions[0]).fault.clone(),
        }
    }

    pub(super) fn fixed<F: Fault>(&mut self, failure: &Failure<F>) -> bool {
        self.work().node_visits += 1;
        let support = failure.0.support;
        !support.active_zip && support.active == Dep::default()
    }
}

impl<F: Fault> Project for Failure<F> {
    fn projected(&self, db: &mut Db, site: Site) -> Self {
        let mut chain = self.compose(db);
        let parent = self.id(db);
        if let Some(id) = chain.project(db, site, parent) {
            db.composed(id, chain, self.has_limit())
        } else {
            self.clone()
        }
    }
}
