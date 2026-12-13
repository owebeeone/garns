//! A session keeps only completed, stable answers between root runs.
//! Futures may borrow the engine for one run. Task IDs are private to it.
use super::{LocalFuture, Metrics, Run, TaskContext};
use crate::intern::{Map, map};
use std::hash::Hash;
use std::rc::Rc;

/// Only invariant failures abort. Semantic failures, deferrals and limits
/// are ordinary outcomes, so every waiter can observe the same answer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Abort {
    Task,
    WrongOwner,
    MissingDependency,
    InvalidCut,
    ComponentIdExhausted,
}

/// One internal edge per waiting slot, including repeated target keys.
pub struct Edge<K, L> {
    pub requester: K,
    pub requested: K,
    pub label: L,
}

/// Session-unique ID. Member order only indexes the response. Decisions
/// about the best edge must use its label, independently of poll order.
pub struct Component<K, L> {
    pub id: u32,
    pub members: Rc<[K]>,
    pub edges: Vec<Edge<K, L>>,
}

/// Return one slot per member in the supplied order. A projected cut leaves
/// some tasks live. Only a projected component containing a concept imposes
/// run scope by itself (§2.8).
pub enum Cut<V> {
    Shared(Vec<V>),
    Projected {
        contains_concept: bool,
        outcomes: Vec<Option<V>>,
    },
}

/// The engine supplies semantics. The runtime owns charging, sharing,
/// lifetime propagation and eviction. No evaluator sets a cache flag.
pub trait Policy<K, V, L> {
    fn cost(&self, requester: &K, requested: &K) -> u32;
    fn limit(&self, requested: &K, origin: Option<&L>) -> V;
    fn has_limit(&self, outcome: &V) -> bool;
    fn cycle(&self, component: &Component<K, L>) -> Result<Cut<V>, Abort>;
}

pub struct Runtime<K, V> {
    memo: Rc<Map<K, Rc<V>>>,
    metrics: Metrics,
}

impl<K, V> Default for Runtime<K, V> {
    fn default() -> Self {
        Self {
            memo: Rc::new(map()),
            metrics: Metrics::default(),
        }
    }
}

impl<K: Copy + Eq + Hash, V> Runtime<K, V> {
    pub fn metrics(&self) -> Metrics {
        self.metrics
    }

    /// Read the stable snapshot between runs (§2.9). This schedules no work
    /// and excludes run-scoped answers and every publication from aborted runs.
    pub fn published(&self, key: &K) -> Option<&V> {
        self.memo.get(key).map(Rc::as_ref)
    }

    /// Use a single linked environment and consistent policy per session.
    /// A root starts at zero. Completed hits bypass even a zero limit.
    pub fn run<'r, L: Copy + 'r>(
        &mut self,
        root: K,
        max_depth: usize,
        policy: &'r dyn Policy<K, V, L>,
        factory: impl Fn(TaskContext<'r, K, V, L>, K) -> LocalFuture<'r, Result<V, Abort>> + 'r,
    ) -> Result<Rc<V>, Abort>
    where
        K: 'r,
        V: 'r,
    {
        if let Some(result) = self.memo.get(&root) {
            self.metrics.completed_hits += 1;
            return Ok(result.clone());
        }
        let mut driver = Run::start(self.memo.clone(), self.metrics, max_depth, policy, factory);
        let id = driver.demand(root);
        let verdict = driver.finish(
            |component| policy.cycle(component),
            |_| Err(Abort::MissingDependency),
        );
        self.metrics = driver.metrics();
        let nodes = std::mem::take(&mut driver.shared.state.borrow_mut().nodes);
        drop(driver);
        if let Err(failure) = verdict {
            self.metrics.aborts += 1;
            return Err(failure);
        }
        let answer = nodes[id.0].result.clone().expect("closed root");
        // Commit only after success, visiting this root's nodes exactly once.
        // No stable entry is scanned or cloned to evict a run-scoped result.
        let memo = Rc::get_mut(&mut self.memo).expect("driver dropped");
        for node in nodes {
            if node.run_scoped {
                self.metrics.evicted += 1;
            } else {
                memo.insert(node.key, node.result.expect("closed task"));
            }
        }
        Ok(answer)
    }
}
