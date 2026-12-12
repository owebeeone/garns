//! Local futures for closed resolver runs.
//!
//! Keys and outcomes belong to the semantic adapter. They must contain immutable
//! operation/context identities and canonical causes, never caller permission
//! tokens. A semantic deferred result is a completed outcome, not `Poll::Pending`.
//! Factories only construct futures; evaluation starts when the LIFO driver polls.
//! Host/session borrows must end before an await. Dependency producers are separate
//! tasks, so awaiting a deep chain never recursively polls that chain.
mod graph;
mod session;
pub use session::{Abort, Component, Cut, Edge, Policy, Runtime};

use crate::intern::{Map, map};
use std::cell::RefCell;
use std::future::Future;
use std::hash::Hash;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

pub type LocalFuture<'run, V> = Pin<Box<dyn Future<Output = V> + 'run>>;
type Factory<'run, K, V, L> =
    dyn Fn(TaskContext<'run, K, V, L>, K) -> LocalFuture<'run, Result<V, Abort>> + 'run;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct TaskId(usize);

#[derive(Clone, Copy, Default, Debug)]
pub struct Metrics {
    pub completed_hits: u64,
    pub limits: u64,
    pub evicted: u64,
    pub aborts: u64,
    pub components: u64,
    pub peak_depth: usize,
    pub unique_tasks: u64,
    pub polls: u64,
    pub completed_tasks: u64,
    pub requests: u64,
    pub join_slot_updates: u64,
    pub notifications: u64,
    pub stall_passes: u64,
    pub stall_graph_visits: u64,
    /// Sum across stall passes; a dependent can appear in more than one pass.
    pub blocked_tasks_observed: u64,
    pub peak_live_tasks: usize,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Lifecycle {
    pub live_tasks: usize,
    pub wait_slots: usize,
    pub ready: usize,
    pub joins: usize,
}

#[derive(Default)]
struct Ready {
    stack: Vec<TaskId>,
    queued: Vec<bool>,
    active: Vec<bool>,
    closed: bool,
}
impl Ready {
    fn insert(&mut self, id: TaskId) {
        assert_eq!(id.0, self.active.len());
        self.active.push(true);
        self.queued.push(false);
        self.push(id);
    }
    fn push(&mut self, id: TaskId) {
        if self.closed || !self.active.get(id.0).copied().unwrap_or(false) {
            return;
        }
        if !self.queued[id.0] {
            self.queued[id.0] = true;
            self.stack.push(id);
        }
    }
    fn pop(&mut self) -> Option<TaskId> {
        while let Some(id) = self.stack.pop() {
            self.queued[id.0] = false;
            if self.active[id.0] {
                return Some(id);
            }
        }
        None
    }
}
struct Signal {
    id: TaskId,
    ready: Arc<Mutex<Ready>>,
}
impl Wake for Signal {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.ready.lock().unwrap().push(self.id);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct WaitSlot {
    group: usize,
    slot: usize,
}
struct Node<'run, K, V, L> {
    key: K,
    future: Option<LocalFuture<'run, Result<V, Abort>>>,
    depth: usize,
    run_scoped: bool,
    result: Option<Rc<V>>,
    live_slot: Option<usize>,
    /// Only outstanding slots are dense. Do not scan old join capacities.
    waiting: Map<WaitSlot, usize>,
    dependencies: Vec<(TaskId, WaitSlot, L)>,
    waiters: Map<WaitSlot, ()>,
    groups: Map<usize, ()>,
}
struct Join<V> {
    owner: TaskId,
    targets: Vec<Option<TaskId>>,
    answers: Vec<Option<Rc<V>>>,
    remaining: usize,
    waker: Option<Waker>,
}
struct State<'run, K, V, L> {
    nodes: Vec<Node<'run, K, V, L>>,
    by_key: Map<K, TaskId>,
    live: Vec<TaskId>,
    groups: Map<usize, Join<V>>,
    next_group: usize,
    wait_slots: usize,
    running: Option<TaskId>,
    abort: Option<Abort>,
    metrics: Metrics,
}
struct Shared<'run, K, V, L> {
    state: RefCell<State<'run, K, V, L>>,
    ready: Arc<Mutex<Ready>>,
    memo: Rc<Map<K, Rc<V>>>,
    max_depth: usize,
    policy: &'run dyn Policy<K, V, L>,
    factory: Box<Factory<'run, K, V, L>>,
}

/// A producer may request dependencies only during its own polls. Keep
/// contexts and joins local to that producer. An expired handle cannot
/// start new tasks or deliver answers into a later run. Awaiting one in
/// the closed driver stalls without a live edge (MissingDependency).
pub struct TaskContext<'run, K, V, L = ()> {
    shared: Weak<Shared<'run, K, V, L>>,
    owner: TaskId,
    key: K,
}
impl<K: Copy, V, L> Clone for TaskContext<'_, K, V, L> {
    fn clone(&self) -> Self {
        Self {
            shared: self.shared.clone(),
            owner: self.owner,
            key: self.key,
        }
    }
}
struct Run<'run, K, V, L = ()> {
    shared: Rc<Shared<'run, K, V, L>>,
}
impl<K, V, L> Drop for Run<'_, K, V, L> {
    fn drop(&mut self) {
        let mut ready = self.shared.ready.lock().unwrap();
        ready.closed = true;
        ready.stack = Vec::new();
        ready.queued = Vec::new();
        ready.active = Vec::new();
    }
}
pub struct JoinFuture<'run, K, V, L> {
    shared: Weak<Shared<'run, K, V, L>>,
    group: usize,
}
pub struct Dependency<'run, K, V, L> {
    join: JoinFuture<'run, K, V, L>,
}

impl<K, V, L> State<'_, K, V, L> {
    fn remove_edge(&mut self, owner: TaskId, slot: WaitSlot) {
        let node = &mut self.nodes[owner.0];
        let index = node.waiting.remove(&slot).unwrap();
        self.wait_slots -= 1;
        node.dependencies.swap_remove(index);
        if index < node.dependencies.len() {
            node.waiting.insert(node.dependencies[index].1, index);
        }
    }
    fn add_edge(&mut self, owner: TaskId, target: TaskId, slot: WaitSlot, label: L) {
        let node = &mut self.nodes[owner.0];
        node.waiting.insert(slot, node.dependencies.len());
        node.dependencies.push((target, slot, label));
        self.wait_slots += 1;
    }
    fn remove_group(&mut self, id: usize) -> Option<Join<V>> {
        let group = self.groups.remove(&id)?;
        self.nodes[group.owner.0].groups.remove(&id);
        for (slot, target) in group.targets.iter().enumerate() {
            let waiter = WaitSlot { group: id, slot };
            if let Some(target) = target
                && self.nodes[target.0].waiters.remove(&waiter).is_some()
            {
                self.remove_edge(group.owner, waiter);
            }
        }
        Some(group)
    }
}

impl<K, V, L> Future for JoinFuture<'_, K, V, L> {
    type Output = Vec<Rc<V>>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let Some(shared) = self.shared.upgrade() else {
            return Poll::Pending;
        };
        let mut state = shared.state.borrow_mut();
        if state.running.is_none()
            || state.groups.get(&self.group).map(|g| g.owner) != state.running
        {
            state.abort = Some(Abort::WrongOwner);
            return Poll::Pending;
        }
        let group = state.groups.get_mut(&self.group).unwrap();
        if group.remaining != 0 {
            group.waker = Some(cx.waker().clone());
            return Poll::Pending;
        }
        let group = state.remove_group(self.group).unwrap();
        Poll::Ready(group.answers.into_iter().map(Option::unwrap).collect())
    }
}
impl<K, V, L> Drop for JoinFuture<'_, K, V, L> {
    fn drop(&mut self) {
        if let Some(shared) = self.shared.upgrade() {
            shared.state.borrow_mut().remove_group(self.group);
        }
    }
}
impl<K, V, L> Future for Dependency<'_, K, V, L> {
    type Output = Rc<V>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match Pin::new(&mut self.get_mut().join).poll(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(mut values) => Poll::Ready(values.pop().unwrap()),
        }
    }
}

fn ensure<'run, K: Copy + Eq + Hash + 'run, V: 'run, L: Copy + 'run>(
    shared: &Rc<Shared<'run, K, V, L>>,
    key: K,
    edge: Option<(TaskId, L)>,
) -> TaskId {
    let parent = {
        let mut state = shared.state.borrow_mut();
        if let Some(&id) = state.by_key.get(&key) {
            if state.nodes[id.0].result.is_some() {
                state.metrics.completed_hits += 1;
            }
            return id;
        }
        edge.map(|(owner, _)| (state.nodes[owner.0].key, state.nodes[owner.0].depth))
    };
    // First demand fixes depth. An overflow is necessarily at the limit.
    let depth = parent.map_or(0, |(owner, depth)| {
        depth.saturating_add(shared.policy.cost(&owner, &key) as usize)
    });
    let limited = depth >= shared.max_depth;
    let id = {
        let mut state = shared.state.borrow_mut();
        let id = TaskId(state.nodes.len());
        let live_slot = state.live.len();
        state.nodes.push(Node {
            key,
            future: None,
            depth,
            run_scoped: limited,
            result: None,
            live_slot: Some(live_slot),
            waiting: map(),
            dependencies: Vec::new(),
            waiters: map(),
            groups: map(),
        });
        state.by_key.insert(key, id);
        state.live.push(id);
        state.metrics.unique_tasks += 1;
        state.metrics.peak_live_tasks = state.metrics.peak_live_tasks.max(state.live.len());
        state.metrics.peak_depth = state.metrics.peak_depth.max(depth);
        state.metrics.limits += u64::from(limited);
        id
    };
    shared.ready.lock().unwrap().insert(id);
    let future: LocalFuture<'run, Result<V, Abort>> = if limited {
        let limit = shared
            .policy
            .limit(&key, edge.as_ref().map(|(_, label)| label));
        Box::pin(std::future::ready(Ok(limit)))
    } else {
        (shared.factory)(
            TaskContext {
                shared: Rc::downgrade(shared),
                owner: id,
                key,
            },
            key,
        )
    };
    shared.state.borrow_mut().nodes[id.0].future = Some(future);
    id
}

impl<'run, K: Copy + Eq + Hash + 'run, V: 'run, L: Copy + 'run> TaskContext<'run, K, V, L> {
    /// The producer that owns this continuation, independently of any
    /// semantic environment a dependency helper uses for its request.
    /// Available to cleanup guards even as an aborted run drops its futures.
    pub fn owner_key(&self) -> K {
        self.key
    }

    pub fn get(&self, key: K, label: L) -> Dependency<'run, K, V, L> {
        Dependency {
            join: self.all([(key, label)]),
        }
    }

    /// Each input has a label. Preserve duplicates and source order, even
    /// when the answers arrive in a different order.
    pub fn all(&self, keys: impl IntoIterator<Item = (K, L)>) -> JoinFuture<'run, K, V, L> {
        let inactive = || JoinFuture {
            shared: self.shared.clone(),
            group: usize::MAX,
        };
        let Some(shared) = self.shared.upgrade() else {
            return inactive();
        };
        // Only the polled producer may issue requests. In particular an
        // eager factory cannot recursively start the next producer.
        if shared.state.borrow().running != Some(self.owner) {
            shared.state.borrow_mut().abort = Some(Abort::WrongOwner);
            return inactive();
        }
        let requests: Vec<_> = keys
            .into_iter()
            .map(|(key, label)| {
                let cached = shared.memo.get(&key).cloned();
                let target = cached
                    .is_none()
                    .then(|| ensure(&shared, key, Some((self.owner, label))));
                (target, label, cached)
            })
            .collect();
        let mut state = shared.state.borrow_mut();
        let id = state.next_group;
        state.next_group += 1;
        let mut targets = Vec::with_capacity(requests.len());
        let mut answers = Vec::with_capacity(requests.len());
        let mut remaining = 0;
        for (slot, (target, label, mut answer)) in requests.into_iter().enumerate() {
            targets.push(target);
            if let Some(target) = target {
                answer = state.nodes[target.0].result.clone();
                if answer.is_none() {
                    let waiter = WaitSlot { group: id, slot };
                    state.nodes[target.0].waiters.insert(waiter, ());
                    state.add_edge(self.owner, target, waiter, label);
                    remaining += 1;
                } else if state.nodes[target.0].run_scoped {
                    state.nodes[self.owner.0].run_scoped = true;
                }
            } else {
                state.metrics.completed_hits += 1;
            }
            answers.push(answer);
            state.metrics.requests += 1;
        }
        state.nodes[self.owner.0].groups.insert(id, ());
        state.groups.insert(
            id,
            Join {
                owner: self.owner,
                targets,
                answers,
                remaining,
                waker: None,
            },
        );
        JoinFuture {
            shared: self.shared.clone(),
            group: id,
        }
    }
}

impl<'run, K: Copy + Eq + Hash + 'run, V: 'run, L: Copy + 'run> Run<'run, K, V, L> {
    fn start(
        memo: Rc<Map<K, Rc<V>>>,
        metrics: Metrics,
        max_depth: usize,
        policy: &'run dyn Policy<K, V, L>,
        factory: impl Fn(TaskContext<'run, K, V, L>, K) -> LocalFuture<'run, Result<V, Abort>> + 'run,
    ) -> Self {
        Self {
            shared: Rc::new(Shared {
                state: RefCell::new(State {
                    nodes: Vec::new(),
                    by_key: map(),
                    live: Vec::new(),
                    groups: map(),
                    next_group: 0,
                    wait_slots: 0,
                    running: None,
                    abort: None,
                    metrics,
                }),
                ready: Arc::new(Mutex::new(Ready::default())),
                memo,
                max_depth,
                policy,
                factory: Box::new(factory),
            }),
        }
    }
    fn demand(&self, key: K) -> TaskId {
        ensure(&self.shared, key, None)
    }
    fn result(&self, id: TaskId) -> Option<Rc<V>> {
        self.shared.state.borrow().nodes[id.0].result.clone()
    }
    fn metrics(&self) -> Metrics {
        self.shared.state.borrow().metrics
    }
    fn lifecycle(&self) -> Lifecycle {
        let state = self.shared.state.borrow();
        Lifecycle {
            live_tasks: state.live.len(),
            wait_slots: state.wait_slots,
            ready: self.shared.ready.lock().unwrap().stack.len(),
            joins: state.groups.len(),
        }
    }
    fn wake_handle(&self, id: TaskId) -> Waker {
        Waker::from(Arc::new(Signal {
            id,
            ready: self.shared.ready.clone(),
        }))
    }
    fn poll_one(&mut self) -> bool {
        if self.shared.state.borrow().abort.is_some() {
            return false;
        }
        let Some(id) = self.shared.ready.lock().unwrap().pop() else {
            return false;
        };
        let Some(mut future) = self.shared.state.borrow_mut().nodes[id.0].future.take() else {
            return true; // Retired futures ignore stale notifications.
        };
        {
            let mut state = self.shared.state.borrow_mut();
            assert!(state.running.is_none());
            state.running = Some(id);
            state.metrics.polls += 1;
        }
        let waker = self.wake_handle(id);
        let outcome = future.as_mut().poll(&mut Context::from_waker(&waker));
        self.shared.state.borrow_mut().running = None;
        if self.shared.state.borrow().abort.is_some() {
            return false;
        }
        match outcome {
            Poll::Ready(Err(error)) => {
                self.shared.state.borrow_mut().abort = Some(error);
                return false;
            }
            Poll::Ready(Ok(value)) => {
                self.publish(id, value);
                drop(future);
            }
            Poll::Pending => {
                self.shared.state.borrow_mut().nodes[id.0].future = Some(future);
            }
        }
        true
    }
    fn drain(&mut self) {
        while self.poll_one() {}
    }
    fn publish(&mut self, id: TaskId, value: V) {
        let has_limit = self.shared.policy.has_limit(&value);
        self.shared.ready.lock().unwrap().active[id.0] = false;
        let (future, notifications) = {
            let mut state = self.shared.state.borrow_mut();
            assert!(state.nodes[id.0].result.is_none());
            let value = Rc::new(value);
            state.nodes[id.0].run_scoped |= has_limit;
            let run_scoped = state.nodes[id.0].run_scoped;
            state.nodes[id.0].result = Some(value.clone());
            let future = state.nodes[id.0].future.take();
            let live_slot = state.nodes[id.0].live_slot.take().unwrap();
            state.live.swap_remove(live_slot);
            if live_slot < state.live.len() {
                let moved = state.live[live_slot];
                state.nodes[moved.0].live_slot = Some(live_slot);
            }
            state.metrics.completed_tasks += 1;
            let groups: Vec<_> = state.nodes[id.0].groups.keys().copied().collect();
            for group in groups {
                state.remove_group(group);
            }
            let waiters: Vec<_> = state.nodes[id.0]
                .waiters
                .drain()
                .map(|(slot, ())| slot)
                .collect();
            let mut notifications = Vec::new();
            for waiter in waiters {
                let group = state.groups.get_mut(&waiter.group).unwrap();
                assert!(group.answers[waiter.slot].is_none());
                group.answers[waiter.slot] = Some(value.clone());
                group.remaining -= 1;
                let owner = group.owner;
                if group.remaining == 0
                    && let Some(waker) = group.waker.take()
                {
                    notifications.push(waker);
                }
                state.nodes[owner.0].run_scoped |= run_scoped;
                state.remove_edge(owner, waiter);
                state.metrics.join_slot_updates += 1;
            }
            state.metrics.notifications += notifications.len() as u64;
            (future, notifications)
        };
        // Future destruction may deregister joins; never hold State's borrow here.
        drop(future);
        for waker in notifications {
            waker.wake();
        }
    }

    /// Snapshot only internal edges before any cut can remove wait slots.
    fn component(
        &self,
        live: &[TaskId],
        indices: &[usize],
        group: &[usize],
    ) -> Result<Component<K, L>, Abort> {
        let mut state = self.shared.state.borrow_mut();
        let id =
            u32::try_from(state.metrics.components).map_err(|_| Abort::ComponentIdExhausted)?;
        state.metrics.components += 1;
        let members = indices
            .iter()
            .map(|&i| state.nodes[live[i].0].key)
            .collect();
        let mut edges = Vec::new();
        for &i in indices {
            let node = &state.nodes[live[i].0];
            for &(target, _, label) in &node.dependencies {
                let target = &state.nodes[target.0];
                if group[target.live_slot.ok_or(Abort::MissingDependency)?] == group[i] {
                    edges.push(Edge {
                        requester: node.key,
                        requested: target.key,
                        label,
                    });
                }
            }
        }
        state.metrics.stall_graph_visits += edges.len() as u64;
        Ok(Component { id, members, edges })
    }

    /// A cut can remove a join before its last slot arrives. Propagate run
    /// scope over the outstanding graph before publishing any cut. This
    /// includes coalesced readers and other components waiting on this one.
    fn propagate(&self, live: &[TaskId], adjacency: &[Vec<usize>]) {
        let mut s = self.shared.state.borrow_mut();
        let mut changed: Vec<_> = (0..live.len())
            .filter(|&i| s.nodes[live[i].0].run_scoped)
            .collect();
        s.metrics.stall_graph_visits += live.len() as u64;
        if changed.is_empty() {
            return;
        }
        let mut parents = vec![Vec::new(); live.len()];
        for (i, targets) in adjacency.iter().enumerate() {
            for &target in targets {
                parents[target].push(i);
                s.metrics.stall_graph_visits += 1;
            }
        }
        while let Some(i) = changed.pop() {
            for &p in &parents[i] {
                s.metrics.stall_graph_visits += 1;
                let parent = &mut s.nodes[live[p].0];
                if !parent.run_scoped {
                    parent.run_scoped = true;
                    changed.push(p);
                }
            }
        }
    }

    /// Drain, identify each stalled component, retire selected tasks, and
    /// let blocked callers resume. Each wave costs O(live tasks + live slots).
    fn finish<E: From<Abort>>(
        &mut self,
        mut cycle: impl FnMut(&Component<K, L>) -> Result<Cut<V>, E>,
        mut invariant: impl FnMut(&K) -> Result<V, E>,
    ) -> Result<(), E> {
        loop {
            self.drain();
            let (live, adjacency) = {
                let s = self.shared.state.borrow();
                if let Some(error) = s.abort {
                    return Err(error.into());
                }
                if s.live.is_empty() {
                    break;
                }
                let edges = s
                    .live
                    .iter()
                    .map(|id| {
                        s.nodes[id.0]
                            .dependencies
                            .iter()
                            .map(|(target, _, _)| {
                                s.nodes[target.0].live_slot.expect("live dependency")
                            })
                            .collect()
                    })
                    .collect::<Vec<Vec<usize>>>();
                (s.live.clone(), edges)
            };
            let report = graph::classify(&adjacency);
            {
                let mut s = self.shared.state.borrow_mut();
                s.metrics.stall_passes += 1;
                s.metrics.blocked_tasks_observed += report.blocked.len() as u64;
                s.metrics.stall_graph_visits +=
                    report.visits as u64 + live.len() as u64 + s.wait_slots as u64;
            }
            let mut group = vec![usize::MAX; live.len()];
            for (n, indices) in report.cycles.iter().enumerate() {
                for &i in indices {
                    group[i] = n;
                }
            }
            let mut cuts = Vec::new();
            let result = report
                .cycles
                .iter()
                .try_for_each(|indices| -> Result<(), E> {
                    let component = self.component(&live, indices, &group)?;
                    let (projected, outcomes) = match cycle(&component)? {
                        Cut::Shared(values) => (false, values.into_iter().map(Some).collect()),
                        Cut::Projected {
                            contains_concept,
                            outcomes,
                        } => (contains_concept, outcomes),
                    };
                    if indices.len() != outcomes.len() || outcomes.iter().all(Option::is_none) {
                        return Err(Abort::InvalidCut.into());
                    }
                    for (&index, outcome) in indices.iter().zip(outcomes) {
                        if let Some(value) = outcome {
                            let id = live[index];
                            if projected || self.shared.policy.has_limit(&value) {
                                self.shared.state.borrow_mut().nodes[id.0].run_scoped = true;
                            }
                            cuts.push((id, value));
                        }
                    }
                    Ok(())
                });
            self.propagate(&live, &adjacency);
            for (id, value) in cuts {
                self.publish(id, value);
            }
            result?;
            for index in report.invariant_roots {
                let id = live[index];
                if self.result(id).is_none() {
                    let key = self.shared.state.borrow().nodes[id.0].key;
                    self.publish(id, invariant(&key)?);
                }
            }
        }
        assert_eq!(self.lifecycle(), Lifecycle::default());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    include!("execution/fixture.rs");
    include!("execution/tests.rs");
}

#[cfg(test)]
mod session_tests {
    include!("execution/session_tests.rs");
}
