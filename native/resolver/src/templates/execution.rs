//! Retained, local futures for closed resolver runs.
//!
//! Keys and outcomes belong to the semantic adapter. They must contain immutable
//! operation/context identities and canonical causes, never caller permission
//! tokens. A semantic deferred result is a completed outcome, not `Poll::Pending`.
//! Factories only construct futures; evaluation starts when the LIFO driver polls.
//! Host/session borrows must end before an await. Dependency producers are separate
//! tasks, so awaiting a deep chain never recursively polls that chain.
mod graph;

use crate::intern::{Map, map};
use std::cell::RefCell;
use std::future::Future;
use std::hash::Hash;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

pub(super) type LocalFuture<'run, V> = Pin<Box<dyn Future<Output = V> + 'run>>;
type Factory<'run, K, V> = dyn Fn(TaskContext<'run, K, V>, K) -> LocalFuture<'run, V> + 'run;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct TaskId(usize);

/// Cycles describe a graph cause, not a unique failing leaf. Members are an
/// unordered set of semantic keys; their storage order must not select a public
/// diagnostic or failure policy.
#[derive(Clone, Debug)]
pub(super) enum StallCause<K> {
    Cycle(Rc<[K]>),
    SchedulerInvariant,
}

/// A selective retirement policy declined a required cut. Completed work stays
/// available, and the caller may resume the run with a different policy.
#[derive(Clone, Debug)]
pub(super) enum UnretiredStall<K> {
    Cycle(Rc<[K]>),
    SchedulerInvariant(K),
}

#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Metrics {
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
pub(super) struct Lifecycle {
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
struct Node<'run, K, V> {
    key: K,
    future: Option<LocalFuture<'run, V>>,
    result: Option<Rc<V>>,
    live_slot: Option<usize>,
    /// Target -> dense dependency index; iteration uses `dependencies`, since a
    /// hash map can retain the capacity of an earlier, much wider join.
    waiting: Map<TaskId, usize>,
    dependencies: Vec<(TaskId, usize)>,
    waiters: Map<WaitSlot, ()>,
    groups: Map<usize, ()>,
}
struct Join<V> {
    owner: TaskId,
    targets: Vec<TaskId>,
    answers: Vec<Option<Rc<V>>>,
    remaining: usize,
    waker: Option<Waker>,
}
struct State<'run, K, V> {
    nodes: Vec<Node<'run, K, V>>,
    by_key: Map<K, TaskId>,
    live: Vec<TaskId>,
    groups: Map<usize, Join<V>>,
    next_group: usize,
    wait_slots: usize,
    running: Option<TaskId>,
    metrics: Metrics,
}
struct Shared<'run, K, V> {
    state: RefCell<State<'run, K, V>>,
    ready: Arc<Mutex<Ready>>,
    factory: Box<Factory<'run, K, V>>,
}

pub(super) struct TaskContext<'run, K, V> {
    shared: Weak<Shared<'run, K, V>>,
    owner: TaskId,
}
impl<K, V> Clone for TaskContext<'_, K, V> {
    fn clone(&self) -> Self {
        Self {
            shared: self.shared.clone(),
            owner: self.owner,
        }
    }
}
pub(super) struct Runtime<'run, K, V> {
    shared: Rc<Shared<'run, K, V>>,
}
impl<K, V> Drop for Runtime<'_, K, V> {
    fn drop(&mut self) {
        let mut ready = self.shared.ready.lock().unwrap();
        ready.closed = true;
        ready.stack = Vec::new();
        ready.queued = Vec::new();
        ready.active = Vec::new();
    }
}
pub(super) struct JoinFuture<'run, K, V> {
    shared: Weak<Shared<'run, K, V>>,
    group: usize,
}
pub(super) struct Dependency<'run, K, V> {
    join: JoinFuture<'run, K, V>,
}

impl<K, V> State<'_, K, V> {
    fn remove_edge(&mut self, owner: TaskId, target: TaskId) {
        let node = &mut self.nodes[owner.0];
        let index = node.waiting[&target];
        node.dependencies[index].1 -= 1;
        self.wait_slots -= 1;
        if node.dependencies[index].1 == 0 {
            node.dependencies.swap_remove(index);
            node.waiting.remove(&target);
            if index < node.dependencies.len() {
                let moved = node.dependencies[index].0;
                node.waiting.insert(moved, index);
            }
        }
    }
    fn add_edge(&mut self, owner: TaskId, target: TaskId) {
        let node = &mut self.nodes[owner.0];
        if let Some(&index) = node.waiting.get(&target) {
            node.dependencies[index].1 += 1;
        } else {
            node.waiting.insert(target, node.dependencies.len());
            node.dependencies.push((target, 1));
        }
        self.wait_slots += 1;
    }
    fn remove_group(&mut self, id: usize) -> Option<Join<V>> {
        let group = self.groups.remove(&id)?;
        self.nodes[group.owner.0].groups.remove(&id);
        for (slot, target) in group.targets.iter().enumerate() {
            if self.nodes[target.0]
                .waiters
                .remove(&WaitSlot { group: id, slot })
                .is_some()
            {
                self.remove_edge(group.owner, *target);
            }
        }
        Some(group)
    }
}

impl<K, V> Future for JoinFuture<'_, K, V> {
    type Output = Vec<Rc<V>>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let shared = self.shared.upgrade().expect("runtime outlives its polls");
        let mut state = shared.state.borrow_mut();
        let group = state.groups.get_mut(&self.group).unwrap();
        if group.remaining != 0 {
            group.waker = Some(cx.waker().clone());
            return Poll::Pending;
        }
        let group = state.remove_group(self.group).unwrap();
        Poll::Ready(group.answers.into_iter().map(Option::unwrap).collect())
    }
}
impl<K, V> Drop for JoinFuture<'_, K, V> {
    fn drop(&mut self) {
        if let Some(shared) = self.shared.upgrade() {
            shared.state.borrow_mut().remove_group(self.group);
        }
    }
}
impl<K, V> Future for Dependency<'_, K, V> {
    type Output = Rc<V>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match Pin::new(&mut self.get_mut().join).poll(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(mut values) => Poll::Ready(values.pop().unwrap()),
        }
    }
}

fn ensure<'run, K: Clone + Eq + Hash + 'run, V: 'run>(
    shared: &Rc<Shared<'run, K, V>>,
    key: K,
) -> TaskId {
    let id = {
        let mut state = shared.state.borrow_mut();
        if let Some(&id) = state.by_key.get(&key) {
            return id;
        }
        let id = TaskId(state.nodes.len());
        let live_slot = state.live.len();
        state.nodes.push(Node {
            key: key.clone(),
            future: None,
            result: None,
            live_slot: Some(live_slot),
            waiting: map(),
            dependencies: Vec::new(),
            waiters: map(),
            groups: map(),
        });
        state.by_key.insert(key.clone(), id);
        state.live.push(id);
        state.metrics.unique_tasks += 1;
        state.metrics.peak_live_tasks = state.metrics.peak_live_tasks.max(state.live.len());
        id
    };
    shared.ready.lock().unwrap().insert(id);
    // A factory constructs a future only. No shared-state borrow crosses user code.
    let future = (shared.factory)(
        TaskContext {
            shared: Rc::downgrade(shared),
            owner: id,
        },
        key,
    );
    shared.state.borrow_mut().nodes[id.0].future = Some(future);
    id
}

impl<'run, K: Clone + Eq + Hash + 'run, V: 'run> TaskContext<'run, K, V> {
    /// The producer that owns this continuation, independently of any
    /// semantic environment a dependency helper uses for its request.
    pub(super) fn owner_key(&self) -> K {
        let shared = self.shared.upgrade().expect("running task has a runtime");
        let state = shared.state.borrow();
        state.nodes[self.owner.0].key.clone()
    }

    pub(super) fn request(&self, key: K) -> Dependency<'run, K, V> {
        Dependency {
            join: self.request_all([key]),
        }
    }
    /// Demand every already-required independent input before any await. Outcomes
    /// retain source order and are all collected, including failures.
    pub(super) fn request_all(&self, keys: impl IntoIterator<Item = K>) -> JoinFuture<'run, K, V> {
        let shared = self.shared.upgrade().expect("runtime outlives its polls");
        let targets: Vec<_> = keys.into_iter().map(|key| ensure(&shared, key)).collect();
        let mut state = shared.state.borrow_mut();
        let id = state.next_group;
        state.next_group += 1;
        let mut answers = Vec::with_capacity(targets.len());
        let mut remaining = 0;
        for (slot, &target) in targets.iter().enumerate() {
            let answer = state.nodes[target.0].result.clone();
            if answer.is_none() {
                state.nodes[target.0]
                    .waiters
                    .insert(WaitSlot { group: id, slot }, ());
                state.add_edge(self.owner, target);
                remaining += 1;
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

impl<'run, K: Clone + Eq + Hash + 'run, V: 'run> Runtime<'run, K, V> {
    pub(super) fn new(
        factory: impl Fn(TaskContext<'run, K, V>, K) -> LocalFuture<'run, V> + 'run,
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
                    metrics: Metrics::default(),
                }),
                ready: Arc::new(Mutex::new(Ready::default())),
                factory: Box::new(factory),
            }),
        }
    }
    pub(super) fn demand(&self, key: K) -> TaskId {
        ensure(&self.shared, key)
    }
    pub(super) fn result(&self, id: TaskId) -> Option<Rc<V>> {
        self.shared.state.borrow().nodes[id.0].result.clone()
    }
    pub(super) fn metrics(&self) -> Metrics {
        self.shared.state.borrow().metrics
    }
    pub(super) fn lifecycle(&self) -> Lifecycle {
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
    pub(super) fn poll_one(&mut self) -> bool {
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
        match outcome {
            Poll::Ready(value) => {
                self.publish(id, value);
                drop(future);
            }
            Poll::Pending => {
                self.shared.state.borrow_mut().nodes[id.0].future = Some(future);
            }
        }
        true
    }
    pub(super) fn drain(&mut self) {
        while self.poll_one() {}
    }
    fn publish(&mut self, id: TaskId, value: V) {
        self.shared.ready.lock().unwrap().active[id.0] = false;
        let (future, notifications) = {
            let mut state = self.shared.state.borrow_mut();
            assert!(state.nodes[id.0].result.is_none());
            let value = Rc::new(value);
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
                if group.remaining == 0 {
                    if let Some(waker) = group.waker.take() {
                        notifications.push(waker);
                    }
                }
                state.remove_edge(owner, id);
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
    /// Finish a closed run. Fail only cyclic SCCs/invariant roots, then let their
    /// dependents resume and apply ordinary semantic error handling. Each stall
    /// graph snapshot/classification is O(live tasks + live edges); retirement
    /// cleanup is charged to previously registered slots. Multiple discovered
    /// stall waves are counted separately, not claimed to be globally linear.
    pub(super) fn run_closed(&mut self, mut terminal: impl FnMut(&K, StallCause<K>) -> V) {
        let result = self.run_closed_selective(|key, cause| Some(terminal(key, cause)));
        assert!(result.is_ok(), "all-root retirement must make progress");
    }

    /// Retire selected cyclic tasks, allowing other members of the same SCC to
    /// resume their ordinary continuations. A policy must select at least one
    /// member of every SCC and every invariant root not already retired. Cutting
    /// only part of an SCC can leave smaller cycles; subsequent stall passes are
    /// counted normally. The runtime never chooses a semantic fallback itself.
    ///
    /// A declined SCC/root returns immediately, without polling again. Earlier
    /// SCCs may already have been retired; those results and queued continuations
    /// remain intact for a later call. SCC keys are shared and unordered.
    pub(super) fn run_closed_selective(
        &mut self,
        mut terminal: impl FnMut(&K, StallCause<K>) -> Option<V>,
    ) -> Result<(), UnretiredStall<K>> {
        loop {
            self.drain();
            let (live, adjacency) = {
                let state = self.shared.state.borrow();
                if state.live.is_empty() {
                    break;
                }
                let live = state.live.clone();
                let adjacency = live
                    .iter()
                    .map(|id| {
                        state.nodes[id.0]
                            .dependencies
                            .iter()
                            .map(|(target, _)| {
                                state.nodes[target.0].live_slot.unwrap_or(usize::MAX)
                            })
                            .collect()
                    })
                    .collect::<Vec<Vec<usize>>>();
                (live, adjacency)
            };
            let report = graph::classify(&adjacency);
            {
                let mut state = self.shared.state.borrow_mut();
                state.metrics.stall_passes += 1;
                state.metrics.blocked_tasks_observed += report.blocked.len() as u64;
                state.metrics.stall_graph_visits += report.visits as u64
                    + live.len() as u64
                    + adjacency.iter().map(Vec::len).sum::<usize>() as u64;
            }
            assert!(!report.cycles.is_empty() || !report.invariant_roots.is_empty());
            for cycle in report.cycles {
                let keys: Rc<[K]> = cycle
                    .iter()
                    .map(|&index| self.shared.state.borrow().nodes[live[index].0].key.clone())
                    .collect();
                let mut retired = false;
                for index in cycle {
                    let id = live[index];
                    let key = self.shared.state.borrow().nodes[id.0].key.clone();
                    if let Some(value) = terminal(&key, StallCause::Cycle(keys.clone())) {
                        self.publish(id, value);
                        retired = true;
                    }
                }
                if !retired {
                    return Err(UnretiredStall::Cycle(keys));
                }
            }
            for index in report.invariant_roots {
                let id = live[index];
                if self.result(id).is_none() {
                    let key = self.shared.state.borrow().nodes[id.0].key.clone();
                    let Some(value) = terminal(&key, StallCause::SchedulerInvariant) else {
                        return Err(UnretiredStall::SchedulerInvariant(key));
                    };
                    self.publish(id, value);
                }
            }
        }
        assert_eq!(self.lifecycle(), Lifecycle::default());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    include!("execution/tests.rs");
}
