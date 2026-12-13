use super::{Abort, Component, Cut, LocalFuture, Policy, Runtime, TaskContext};
use std::cell::Cell;
use std::rc::Rc;

// Synthetic producers. Label identities are distinct from task identities.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Answer {
    Known(u32),
    Pending,
    Limit(u32, Option<u16>),
    Cycle(u32),
}
use Answer::{Cycle, Known, Limit, Pending};

type Cx<'r> = TaskContext<'r, u32, Answer, u16>;
type Task<'r> = LocalFuture<'r, Result<Answer, Abort>>;
type Graph = Component<u32, u16>;
type Resolution = Result<Cut<Answer>, Abort>;
struct Rules(fn(&Graph) -> Resolution);
const ACYCLIC: Rules = Rules(|_| panic!("acyclic test"));

impl Policy<u32, Answer, u16> for Rules {
    fn cost(&self, parent: &u32, child: &u32) -> u32 {
        match (*parent, *child) {
            (20, 21) => 0,
            (21, 22) => u32::MAX,
            (31, 30) => panic!("joining an active producer must be free"),
            _ => 1,
        }
    }
    fn limit(&self, key: &u32, edge: Option<&u16>) -> Answer {
        Limit(*key, edge.copied())
    }
    fn has_limit(&self, value: &Answer) -> bool {
        matches!(value, Limit(..))
    }
    fn cycle(&self, graph: &Graph) -> Resolution {
        self.0(graph)
    }
}

fn chain(cx: Cx<'_>, key: u32) -> Task<'_> {
    Box::pin(async move {
        assert_eq!(cx.owner_key(), key);
        if key == 0 {
            Ok(Known(42))
        } else {
            Ok(*cx.get(key - 1, 16).await)
        }
    })
}

#[test]
fn completed_outcome_is_free_and_limited_roots_retry() {
    let mut runtime = Runtime::default();
    let cold = runtime.run(4, 4, &ACYCLIC, chain).unwrap();
    assert_eq!(*cold, Limit(0, Some(16)));
    assert_eq!(runtime.metrics().evicted, 5);
    assert_eq!(runtime.metrics().limits, 1);
    for key in 0..=4 {
        assert_eq!(runtime.published(&key), None);
    }
    assert_eq!(*runtime.run(0, 1, &ACYCLIC, chain).unwrap(), Known(42));
    let warm = runtime.run(4, 4, &ACYCLIC, chain).unwrap();
    assert_eq!(*warm, Known(42));
    let before = runtime.metrics();
    assert!(std::ptr::eq(runtime.published(&4).unwrap(), warm.as_ref()));
    assert_eq!(runtime.published(&7), None);
    assert_eq!(before.completed_hits, runtime.metrics().completed_hits);
    assert_eq!(before.unique_tasks, runtime.metrics().unique_tasks);
    let cached = runtime.run(4, 0, &ACYCLIC, chain).unwrap();
    assert!(Rc::ptr_eq(&cached, &warm));
    assert_eq!(before.polls, runtime.metrics().polls);
    assert_eq!(*runtime.run(7, 0, &ACYCLIC, chain).unwrap(), Limit(7, None));
}

#[test]
fn a_limit_on_first_use_is_visible_even_to_a_later_shallower_request() {
    let mut runtime = Runtime::default();
    let value = runtime
        .run(0, 2, &ACYCLIC, |cx, key| {
            Box::pin(async move {
                if key == 0 {
                    let both = cx.all([(1, 1), (2, 2)]).await;
                    assert!(both.iter().all(|result| **result == Pending));
                    return Ok(*cx.get(3, 9).await);
                }
                assert!(key == 1 || key == 2);
                // LIFO starts producer 2 first. The other producer reads its answer
                // after completion. Both remain run-scoped even though they defer.
                assert_eq!(*cx.get(3, key as u16).await, Limit(3, Some(2)));
                Ok(Pending)
            })
        })
        .unwrap();
    assert_eq!(*value, Limit(3, Some(2)));
    assert_eq!(runtime.metrics().evicted, 4);
    assert_eq!(runtime.metrics().limits, 1);
    assert_eq!(runtime.metrics().completed_hits, 2);
    assert_eq!(*runtime.run(1, 2, &ACYCLIC, chain).unwrap(), Known(42));
}

#[test]
fn registration_retry_drops_partial_data_but_keeps_unrelated_work() {
    let mut runtime = Runtime::default();
    let attempts = Cell::new(0);
    for expected in [Pending, Known(2), Known(2)] {
        let result = runtime
            .run(0, 10, &ACYCLIC, |cx, key| {
                let attempts = &attempts;
                Box::pin(async move {
                    Ok(match key {
                        0 => {
                            let answers = cx.all([(1, 9), (2, 8)]).await;
                            if *answers[0] == Known(1) {
                                *answers[1]
                            } else {
                                Pending
                            }
                        }
                        1 => {
                            attempts.set(attempts.get() + 1);
                            if attempts.get() == 1 {
                                Limit(1, None)
                            } else {
                                Known(1)
                            }
                        }
                        other => Known(other),
                    })
                })
            })
            .unwrap();
        assert_eq!(*result, expected);
    }
    assert_eq!(attempts.get(), 2);
    assert_eq!(runtime.metrics().unique_tasks, 5);
    assert_eq!(runtime.metrics().evicted, 2);
}

fn labelled(cx: Cx<'_>, key: u32) -> Task<'_> {
    Box::pin(async move {
        Ok(match key {
            0 => *cx.get(1, 99).await,
            1 => {
                let batch = cx.all([(2, 30), (3, 70), (2, 20)]).await;
                assert!(Rc::ptr_eq(&batch[0], &batch[2]));
                assert_eq!(*batch[1], Known(3));
                *batch[0]
            }
            2 => *cx.get(1, 10).await,
            other => Known(other),
        })
    })
}

#[test]
fn projection_sees_all_internal_labels_once_and_a_fresh_id_on_reentry() {
    let policy = Rules(|g| {
        let mut edges: Vec<_> = g
            .edges
            .iter()
            .map(|e| (e.requester, e.requested, e.label))
            .collect();
        edges.sort();
        assert_eq!(edges, [(1, 2, 20), (1, 2, 30), (2, 1, 10)]);
        let outcomes = g
            .members
            .iter()
            .map(|&k| (k == 2).then_some(Cycle(g.id)))
            .collect();
        Ok(Cut::Projected {
            contains_concept: true,
            outcomes,
        })
    });
    let mut runtime = Runtime::default();
    for id in 0..3 {
        assert_eq!(*runtime.run(0, 8, &policy, labelled).unwrap(), Cycle(id));
        assert_eq!(runtime.published(&0), None);
        assert_eq!(runtime.published(&2), None);
        assert_eq!(runtime.published(&3), Some(&Known(3)));
    }
    assert_eq!(runtime.metrics().components, 3);
    assert_eq!(runtime.metrics().evicted, 9);
    assert_eq!(runtime.metrics().unique_tasks, 10);
}

#[test]
fn pure_projection_and_shared_components_can_survive_root_completion() {
    for rules in [
        Rules(|g| Ok(Cut::Shared(vec![Cycle(g.id); g.members.len()]))),
        Rules(|g| {
            Ok(Cut::Projected {
                contains_concept: false,
                outcomes: g
                    .members
                    .iter()
                    .map(|&k| (k == 2).then_some(Cycle(g.id)))
                    .collect(),
            })
        }),
    ] {
        let mut runtime = Runtime::default();
        for key in [0, 1, 2] {
            assert_eq!(*runtime.run(key, 4, &rules, labelled).unwrap(), Cycle(0));
        }
        assert_eq!(runtime.metrics().evicted, 0);
        assert_eq!(runtime.metrics().components, 1);
    }
}

#[test]
fn simultaneous_cuts_propagate_run_scope_before_any_edge_disappears() {
    let policy = Rules(|g| {
        assert_eq!(g.members.len(), 1);
        assert_eq!(g.edges.len(), 1);
        if g.members[0] == 1 {
            Ok(Cut::Shared(vec![Cycle(g.id)]))
        } else {
            Ok(Cut::Projected {
                contains_concept: true,
                outcomes: vec![Some(Cycle(g.id))],
            })
        }
    });
    for reverse in [false, true] {
        let mut runtime = Runtime::default();
        runtime
            .run(0, 4, &policy, |cx, key| {
                Box::pin(async move {
                    let targets = match key {
                        0 if reverse => vec![(2, 12), (1, 13)],
                        0 | 1 => vec![(1, 10), (2, 11)],
                        _ => vec![(2, 14)],
                    };
                    cx.all(targets).await;
                    Ok(Pending)
                })
            })
            .unwrap();
        assert_eq!(runtime.metrics().evicted, 3);
        assert_eq!(runtime.metrics().components, 2);
    }
}

#[test]
fn active_cycle_is_free_and_zero_cost_edges_still_check_depth() {
    let policy = Rules(|g| Ok(Cut::Shared(vec![Cycle(g.id); g.members.len()])));
    let mut runtime = Runtime::default();
    let cycle = runtime
        .run(30, 2, &policy, |cx, key| {
            Box::pin(async move { Ok(*cx.get(if key == 30 { 31 } else { 30 }, 1).await) })
        })
        .unwrap();
    assert_eq!(*cycle, Cycle(0));
    let deep = runtime
        .run(20, 1, &policy, |cx, key| {
            Box::pin(async move { Ok(*cx.get(key + 1, 8).await) })
        })
        .unwrap();
    assert_eq!(*deep, Limit(22, Some(8)));
}

#[test]
fn no_aborted_run_publishes_any_of_its_new_results() {
    let mut runtime = Runtime::default();
    let old = runtime.run(0, 4, &ACYCLIC, chain).unwrap();
    let bad = runtime.run(3, 4, &ACYCLIC, |cx, key| {
        Box::pin(async move {
            if key == 3 {
                cx.get(1, 9).await;
                return Err(Abort::Task);
            }
            Ok(Pending)
        })
    });
    assert_eq!(bad.unwrap_err(), Abort::Task);
    assert_eq!(runtime.published(&0), Some(&Known(42)));
    assert_eq!(runtime.published(&1), None);
    assert_eq!(runtime.published(&3), None);
    let invariant = runtime.run(3, 4, &ACYCLIC, |_, _| Box::pin(std::future::pending()));
    assert_eq!(invariant.unwrap_err(), Abort::MissingDependency);
    let invalid = Rules(|_| Ok(Cut::Shared(vec![])));
    assert_eq!(
        runtime
            .run(3, 4, &invalid, |cx, k| Box::pin(async move {
                Ok(*cx.get(k, 5).await)
            }))
            .unwrap_err(),
        Abort::InvalidCut
    );
    let eager = runtime.run(3, 4, &ACYCLIC, |cx, k| {
        drop(cx.get(k + 1, 0));
        Box::pin(async { Ok(Pending) })
    });
    assert_eq!(eager.unwrap_err(), Abort::WrongOwner);
    assert_eq!(runtime.metrics().aborts, 4);
    assert!(Rc::ptr_eq(
        &old,
        &runtime.run(0, 0, &ACYCLIC, chain).unwrap()
    ));
    assert_eq!(*runtime.run(3, 4, &ACYCLIC, chain).unwrap(), Known(42));
}

#[test]
fn suspended_guards_can_read_their_owner_during_abort_cleanup() {
    struct Guard<'a>(Cx<'a>, &'a Cell<Option<u32>>);
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            self.1.set(Some(self.0.owner_key()));
        }
    }
    let observed = Cell::new(None);
    let mut runtime = Runtime::default();
    let result = runtime.run(0, 8, &ACYCLIC, |cx, key| {
        let observed = &observed;
        Box::pin(async move {
            match key {
                0 => {
                    cx.all([(1, 1), (2, 2)]).await;
                    Ok(Pending)
                }
                1 => Err(Abort::Task),
                _ => {
                    let _guard = Guard(cx.clone(), observed);
                    Ok(*cx.get(2, 3).await)
                }
            }
        })
    });
    assert_eq!(result.unwrap_err(), Abort::Task);
    assert_eq!(observed.get(), Some(2));
}

#[test]
fn an_expired_context_cannot_open_a_dependency_in_another_run() {
    let mut runtime = Runtime::default();
    let saved = Rc::new(Cell::new(None::<Cx<'static>>));
    let handle = saved.clone();
    let failed = runtime.run(0, 8, &ACYCLIC, move |cx, _| {
        let handle = handle.clone();
        Box::pin(async move {
            handle.set(Some(cx));
            Err(Abort::Task)
        })
    });
    assert_eq!(failed.unwrap_err(), Abort::Task);
    let next = runtime.run(1, 8, &ACYCLIC, move |_, _| {
        let old = saved.take().unwrap();
        Box::pin(async move { Ok(*old.get(2, 0).await) })
    });
    assert_eq!(next.unwrap_err(), Abort::MissingDependency);
    assert_eq!(runtime.metrics().unique_tasks, 2);
    assert_eq!(runtime.published(&1), None);
}
