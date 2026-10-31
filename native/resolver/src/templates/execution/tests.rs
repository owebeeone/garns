use super::*;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Key {
    operation: usize,
    environment: i64,
}
fn key(operation: usize) -> Key {
    Key {
        operation,
        environment: 0,
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    Number(i64),
    Deferred(u32),
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Failure {
    Rejected,
    Body,
    Resource,
    Ambiguous,
    Cancelled,
    Cycle(Rc<[Key]>),
    Invariant,
}
type Outcome = Result<Value, Failure>;
#[derive(Clone)]
enum Op {
    Number(i64),
    Context,
    Deferred(u32),
    Alias(usize),
    Observe(usize),
    All(Vec<usize>),
    Select(usize, usize, usize),
    Fail(Failure),
    Recover(usize),
    CycleFallback(usize),
    TwoCycles(usize, usize),
    BatchThenCycle(Vec<usize>, usize),
    Never,
    Yield,
}
#[derive(Default)]
struct Host {
    prefixes: Map<Key, usize>,
    completed: Vec<Key>,
    observed: Map<Key, Vec<Rc<Outcome>>>,
}
struct Dropped(Rc<Cell<usize>>);
impl Drop for Dropped {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}
struct Fixture {
    runtime: Runtime<'static, Key, Outcome>,
    host: Rc<RefCell<Host>>,
    drops: Rc<Cell<usize>>,
}
fn terminal(_: &Key, cause: StallCause<Key>) -> Outcome {
    Err(match cause {
        StallCause::Cycle(keys) => Failure::Cycle(keys),
        StallCause::SchedulerInvariant => Failure::Invariant,
    })
}
fn fixture(operations: Vec<Op>) -> Fixture {
    let host = Rc::new(RefCell::new(Host::default()));
    let drops = Rc::new(Cell::new(0));
    let shared_host = host.clone();
    let shared_drops = drops.clone();
    let runtime = Runtime::new(move |context: TaskContext<'_, Key, Outcome>, key: Key| {
        let operation = operations[key.operation].clone();
        let host = shared_host.clone();
        let drops = shared_drops.clone();
        Box::pin(async move {
            let _dropped = Dropped(drops);
            *host.borrow_mut().prefixes.entry(key).or_default() += 1;
            let child = |operation| Key { operation, ..key };
            let result = match operation {
                Op::Number(value) => Ok(Value::Number(value)),
                Op::Context => Ok(Value::Number(key.environment)),
                Op::Deferred(parameter) => Ok(Value::Deferred(parameter)),
                Op::Fail(failure) => Err(failure),
                Op::Alias(operation) => (*context.request(child(operation)).await).clone(),
                Op::Observe(operation) => {
                    let outcome = context.request(child(operation)).await;
                    host.borrow_mut()
                        .observed
                        .insert(key, vec![outcome.clone()]);
                    (*outcome).clone()
                }
                Op::All(operations) => {
                    let outcomes = context.request_all(operations.into_iter().map(child)).await;
                    host.borrow_mut().observed.insert(key, outcomes.clone());
                    let mut result = Ok(Value::Number(0));
                    for outcome in outcomes {
                        match (&mut result, outcome.as_ref()) {
                            (Ok(Value::Number(total)), Ok(Value::Number(value))) => {
                                *total += value;
                            }
                            (Ok(_), Err(failure)) => {
                                result = Err(failure.clone());
                            }
                            _ => {}
                        }
                    }
                    result
                }
                Op::Select(condition, yes, no) => {
                    let condition = context.request(child(condition)).await;
                    let target = if *condition == Ok(Value::Number(0)) {
                        no
                    } else {
                        yes
                    };
                    (*context.request(child(target)).await).clone()
                }
                Op::Recover(operation) => {
                    let outcome = context.request(child(operation)).await;
                    host.borrow_mut()
                        .observed
                        .insert(key, vec![outcome.clone()]);
                    match outcome.as_ref() {
                        Err(Failure::Rejected) => Ok(Value::Number(7)),
                        _ => (*outcome).clone(),
                    }
                }
                Op::CycleFallback(operation) => {
                    let outcome = context.request(child(operation)).await;
                    host.borrow_mut()
                        .observed
                        .insert(key, vec![outcome.clone()]);
                    match outcome.as_ref() {
                        Err(Failure::Cycle(_)) => Ok(Value::Number(99)),
                        _ => (*outcome).clone(),
                    }
                }
                Op::TwoCycles(first, second) => {
                    assert!(matches!(
                        context.request(child(first)).await.as_ref(),
                        Err(Failure::Cycle(_))
                    ));
                    assert!(matches!(
                        context.request(child(second)).await.as_ref(),
                        Err(Failure::Cycle(_))
                    ));
                    Ok(Value::Number(42))
                }
                Op::BatchThenCycle(operations, cycle) => {
                    let total = {
                        let values = context.request_all(operations.into_iter().map(child)).await;
                        values
                            .iter()
                            .map(|value| match value.as_ref() {
                                Ok(Value::Number(value)) => *value,
                                _ => panic!("independent batch fixture requires concrete numbers"),
                            })
                            .sum()
                    };
                    match context.request(child(cycle)).await.as_ref() {
                        Err(Failure::Cycle(_)) => Ok(Value::Number(total)),
                        other => other.clone(),
                    }
                }
                Op::Never => std::future::pending::<Outcome>().await,
                Op::Yield => {
                    let mut yielded = false;
                    std::future::poll_fn(|cx| {
                        if yielded {
                            Poll::Ready(())
                        } else {
                            yielded = true;
                            cx.waker().wake_by_ref();
                            cx.waker().wake_by_ref();
                            Poll::Pending
                        }
                    })
                    .await;
                    Ok(Value::Number(1))
                }
            };
            host.borrow_mut().completed.push(key);
            result
        })
    });
    Fixture {
        runtime,
        host,
        drops,
    }
}
fn assert_retired(fixture: &Fixture) {
    assert_eq!(fixture.runtime.lifecycle(), Lifecycle::default());
    assert_eq!(
        fixture.runtime.metrics().unique_tasks,
        fixture.runtime.metrics().completed_tasks
    );
    assert!(
        fixture
            .host
            .borrow()
            .prefixes
            .values()
            .all(|&count| count == 1)
    );
    assert_eq!(fixture.drops.get(), fixture.host.borrow().prefixes.len());
}

#[test]
fn ready_tasks_use_lifo_order() {
    let mut fixture = fixture(vec![Op::Number(1), Op::Number(2), Op::Number(3)]);
    for operation in 0..3 {
        fixture.runtime.demand(key(operation));
    }
    fixture.runtime.run_closed(terminal);
    assert_eq!(
        fixture.host.borrow().completed,
        vec![key(2), key(1), key(0)]
    );
    assert_retired(&fixture);
}

#[test]
fn deep_chain_retains_each_prefix_and_has_linear_polls() {
    for size in [256, 1024, 4096, 65_536] {
        let mut operations = vec![Op::Number(1)];
        operations.extend((0..size - 1).map(Op::Alias));
        let mut fixture = fixture(operations);
        let root = fixture.runtime.demand(key(size - 1));
        fixture.runtime.run_closed(terminal);
        assert_eq!(
            fixture.runtime.result(root).as_deref(),
            Some(&Ok(Value::Number(1)))
        );
        assert_eq!(fixture.runtime.metrics().unique_tasks, size as u64);
        assert_eq!(fixture.runtime.metrics().polls, (2 * size - 1) as u64);
        assert_eq!(fixture.runtime.metrics().requests, (size - 1) as u64);
        assert_retired(&fixture);
    }
}

#[test]
fn diamond_shares_results_but_contexts_do_not_alias() {
    let mut fixture = fixture(vec![Op::Context, Op::All(vec![0, 0]), Op::All(vec![0, 1])]);
    let first_key = Key {
        operation: 2,
        environment: 3,
    };
    let second_key = Key {
        operation: 2,
        environment: 8,
    };
    let first = fixture.runtime.demand(first_key);
    let second = fixture.runtime.demand(second_key);
    fixture.runtime.run_closed(terminal);
    assert_eq!(
        fixture.runtime.result(first).as_deref(),
        Some(&Ok(Value::Number(9)))
    );
    assert_eq!(
        fixture.runtime.result(second).as_deref(),
        Some(&Ok(Value::Number(24)))
    );
    assert_eq!(fixture.runtime.demand(first_key), first);
    assert_eq!(fixture.runtime.metrics().unique_tasks, 6);
    let host = fixture.host.borrow();
    for environment in [3, 8] {
        let results = &host.observed[&Key {
            operation: 1,
            environment,
        }];
        assert!(Rc::ptr_eq(&results[0], &results[1]));
    }
    drop(host);
    assert_retired(&fixture);
}

#[test]
fn all_known_inputs_are_requested_together_with_linear_completion_work() {
    for size in [256, 1024, 4096] {
        for reverse in [false, true] {
            let mut operations = vec![Op::Number(1); size];
            operations.push(Op::All((0..size).collect()));
            let mut fixture = fixture(operations);
            let root = fixture.runtime.demand(key(size));
            assert!(fixture.runtime.poll_one());
            assert_eq!(
                fixture.runtime.lifecycle(),
                Lifecycle {
                    live_tasks: size + 1,
                    wait_slots: size,
                    ready: size,
                    joins: 1
                }
            );
            if reverse {
                fixture.runtime.shared.ready.lock().unwrap().stack.reverse();
            }
            fixture.runtime.run_closed(terminal);
            assert_eq!(
                fixture.runtime.result(root).as_deref(),
                Some(&Ok(Value::Number(size as i64)))
            );
            let metrics = fixture.runtime.metrics();
            assert_eq!(metrics.polls, (size + 2) as u64);
            assert_eq!(metrics.requests, size as u64);
            assert_eq!(metrics.join_slot_updates, size as u64);
            assert_eq!(metrics.notifications, 1);
            assert_retired(&fixture);
        }
    }
}

#[test]
fn required_sibling_failures_are_collected_in_source_order() {
    for reverse in [false, true] {
        let mut fixture = fixture(vec![
            Op::Fail(Failure::Body),
            Op::Number(2),
            Op::Fail(Failure::Resource),
            Op::All(vec![0, 1, 2]),
        ]);
        let root = fixture.runtime.demand(key(3));
        fixture.runtime.poll_one();
        if reverse {
            fixture.runtime.shared.ready.lock().unwrap().stack.reverse();
        }
        fixture.runtime.poll_one();
        assert!(fixture.runtime.result(root).is_none());
        fixture.runtime.run_closed(terminal);
        let observed: Vec<_> = fixture.host.borrow().observed[&key(3)]
            .iter()
            .map(|result| result.as_ref().clone())
            .collect();
        assert_eq!(
            observed,
            vec![
                Err(Failure::Body),
                Ok(Value::Number(2)),
                Err(Failure::Resource)
            ]
        );
        assert_eq!(
            fixture.runtime.result(root).as_deref(),
            Some(&Err(Failure::Body))
        );
        assert_retired(&fixture);
    }
}

#[test]
fn nested_frames_keep_shared_failure_canonical_while_applying_local_dispositions() {
    for failure in [
        Failure::Rejected,
        Failure::Body,
        Failure::Resource,
        Failure::Ambiguous,
    ] {
        let mut fixture = fixture(vec![
            Op::Fail(failure.clone()),
            Op::Recover(0),
            Op::Observe(0),
            Op::All(vec![1, 2]),
        ]);
        let root = fixture.runtime.demand(key(3));
        fixture.runtime.run_closed(terminal);
        let producer = fixture.runtime.demand(key(0));
        let recovering = fixture.runtime.demand(key(1));
        let canonical = fixture.runtime.result(producer).unwrap();
        assert_eq!(canonical.as_ref(), &Err(failure.clone()));
        assert!(Rc::ptr_eq(
            &canonical,
            &fixture.host.borrow().observed[&key(1)][0]
        ));
        assert!(Rc::ptr_eq(
            &canonical,
            &fixture.host.borrow().observed[&key(2)][0]
        ));
        let expected = if failure == Failure::Rejected {
            Ok(Value::Number(7))
        } else {
            Err(failure.clone())
        };
        assert_eq!(
            fixture.runtime.result(recovering).as_deref(),
            Some(&expected)
        );
        assert_eq!(fixture.runtime.result(root).as_deref(), Some(&Err(failure)));
        assert_eq!(fixture.runtime.metrics().unique_tasks, 4);
        assert_retired(&fixture);
    }
}

#[test]
fn cycle_roots_retire_then_downstream_continuations_resume() {
    let mut fixture = fixture(vec![
        Op::Alias(1),
        Op::Alias(0),
        Op::CycleFallback(0),
        Op::All(vec![2, 4]),
        Op::Number(5),
    ]);
    let root = fixture.runtime.demand(key(3));
    let mut forced = Vec::new();
    fixture.runtime.run_closed(|key, cause| {
        forced.push(*key);
        terminal(key, cause)
    });
    forced.sort_by_key(|key| key.operation);
    assert_eq!(forced, vec![key(0), key(1)]);
    assert_eq!(
        fixture.runtime.result(root).as_deref(),
        Some(&Ok(Value::Number(104)))
    );
    assert!(fixture.host.borrow().completed.contains(&key(2)));
    assert_eq!(fixture.runtime.metrics().stall_passes, 1);
    assert_retired(&fixture);
}

#[test]
fn selective_cycle_cut_resumes_source_ordered_sibling_error_aggregation() {
    for reverse in [false, true] {
        let mut fixture = fixture(vec![
            Op::All(vec![1, 2]),
            Op::Fail(Failure::Body),
            Op::Observe(0),
        ]);
        let root = fixture.runtime.demand(key(0));
        fixture.runtime.poll_one();
        if reverse {
            fixture.runtime.shared.ready.lock().unwrap().stack.reverse();
        }
        fixture.runtime.drain();
        assert_eq!(fixture.host.borrow().completed, vec![key(1)]);
        let mut causes = Vec::new();
        fixture
            .runtime
            .run_closed_selective(|key, cause| {
                let StallCause::Cycle(keys) = &cause else {
                    panic!("fixture has no invariant roots");
                };
                causes.push(keys.clone());
                if key.operation == 2 {
                    Some(terminal(key, cause))
                } else {
                    None
                }
            })
            .unwrap();
        assert_eq!(causes.len(), 2);
        assert!(Rc::ptr_eq(&causes[0], &causes[1]));
        assert_eq!(
            fixture.runtime.result(root).as_deref(),
            Some(&Err(Failure::Body))
        );
        let host = fixture.host.borrow();
        assert_eq!(host.completed, vec![key(1), key(0)]);
        assert_eq!(host.observed[&key(0)][0].as_ref(), &Err(Failure::Body));
        assert!(matches!(
            host.observed[&key(0)][1].as_ref(),
            Err(Failure::Cycle(_))
        ));
        drop(host);
        assert_eq!(fixture.runtime.metrics().stall_passes, 1);
        assert_retired(&fixture);
    }
}

#[test]
fn declining_a_cycle_returns_without_spinning_and_can_be_resumed() {
    let mut fixture = fixture(vec![Op::Alias(0), Op::Observe(0)]);
    let root = fixture.runtime.demand(key(1));
    let error = fixture
        .runtime
        .run_closed_selective(|_, _| None)
        .unwrap_err();
    let UnretiredStall::Cycle(keys) = error else {
        panic!("fixture has a self cycle");
    };
    assert_eq!(keys.as_ref(), &[key(0)]);
    assert_eq!(fixture.runtime.metrics().stall_passes, 1);
    assert_eq!(fixture.runtime.metrics().completed_tasks, 0);
    assert!(fixture.runtime.result(root).is_none());
    fixture.runtime.run_closed(terminal);
    assert!(fixture.host.borrow().completed.contains(&key(1)));
    assert_retired(&fixture);
}

#[test]
fn selective_retirement_requires_a_cut_for_every_scc() {
    let mut fixture = fixture(vec![Op::Alias(0), Op::Alias(1), Op::All(vec![0, 1])]);
    let root = fixture.runtime.demand(key(2));
    let mut declined = None;
    let error = fixture
        .runtime
        .run_closed_selective(|key, cause| {
            if declined.is_none() {
                declined = Some(key.operation);
                Some(terminal(key, cause))
            } else {
                None
            }
        })
        .unwrap_err();
    let UnretiredStall::Cycle(keys) = error else {
        panic!("fixture has two self cycles");
    };
    assert_eq!(keys.len(), 1);
    assert_ne!(keys[0].operation, declined.unwrap());
    assert_eq!(fixture.runtime.metrics().completed_tasks, 1);
    assert_eq!(fixture.runtime.metrics().stall_passes, 1);
    assert!(fixture.runtime.result(root).is_none());
    fixture.runtime.run_closed(terminal);
    assert_retired(&fixture);
}

#[test]
fn declining_an_invariant_root_returns_its_key_and_can_be_resumed() {
    let mut fixture = fixture(vec![Op::Never, Op::Observe(0)]);
    let root = fixture.runtime.demand(key(1));
    let error = fixture
        .runtime
        .run_closed_selective(|_, _| None)
        .unwrap_err();
    let UnretiredStall::SchedulerInvariant(invariant) = error else {
        panic!("fixture has no dependency for its pending leaf");
    };
    assert_eq!(invariant, key(0));
    assert_eq!(fixture.runtime.metrics().stall_passes, 1);
    assert!(fixture.runtime.result(root).is_none());
    fixture.runtime.run_closed(terminal);
    assert_eq!(
        fixture.runtime.result(root).as_deref(),
        Some(&Err(Failure::Invariant))
    );
    assert_retired(&fixture);
}

#[test]
fn a_pending_task_without_dependency_is_invariant_failure_not_cycle() {
    let mut fixture = fixture(vec![Op::Never, Op::Alias(0)]);
    let root = fixture.runtime.demand(key(1));
    let mut forced = Vec::new();
    fixture.runtime.run_closed(|key, cause| {
        assert!(matches!(cause, StallCause::SchedulerInvariant));
        forced.push(*key);
        terminal(key, cause)
    });
    assert_eq!(forced, vec![key(0)]);
    assert_eq!(
        fixture.runtime.result(root).as_deref(),
        Some(&Err(Failure::Invariant))
    );
    assert_retired(&fixture);
}

#[test]
fn semantic_deferred_outcome_is_completed_execution() {
    let mut fixture = fixture(vec![Op::Deferred(9), Op::Alias(0)]);
    let root = fixture.runtime.demand(key(1));
    fixture
        .runtime
        .run_closed(|_, _| panic!("symbolic result must not stall"));
    assert_eq!(
        fixture.runtime.result(root).as_deref(),
        Some(&Ok(Value::Deferred(9)))
    );
    assert_retired(&fixture);
}

#[test]
fn dependencies_discovered_after_await_are_demanded_without_speculative_branches() {
    let mut fixture = fixture(vec![
        Op::Number(1),
        Op::Number(8),
        Op::Fail(Failure::Body),
        Op::Select(0, 1, 2),
    ]);
    let root = fixture.runtime.demand(key(3));
    fixture.runtime.run_closed(terminal);
    assert_eq!(
        fixture.runtime.result(root).as_deref(),
        Some(&Ok(Value::Number(8)))
    );
    assert!(!fixture.host.borrow().prefixes.contains_key(&key(2)));
    assert_retired(&fixture);
}

#[test]
fn wake_during_poll_and_stale_duplicate_wakes_do_not_lose_or_repeat_work() {
    let mut fixture = fixture(vec![Op::Yield]);
    let root = fixture.runtime.demand(key(0));
    let waker = fixture.runtime.wake_handle(root);
    fixture.runtime.run_closed(terminal);
    assert_eq!(fixture.runtime.metrics().polls, 2);
    for _ in 0..100 {
        waker.wake_by_ref();
    }
    assert_eq!(fixture.runtime.lifecycle().ready, 0);
    fixture.runtime.drain();
    assert_eq!(fixture.runtime.metrics().polls, 2);
    assert_retired(&fixture);
}

#[test]
fn dropping_a_stalled_runtime_releases_futures_despite_surviving_waker() {
    let mut fixture = fixture(vec![Op::Alias(0)]);
    let root = fixture.runtime.demand(key(0));
    fixture.runtime.drain();
    let shared = Rc::downgrade(&fixture.runtime.shared);
    let ready = fixture.runtime.shared.ready.clone();
    let waker = fixture.runtime.wake_handle(root);
    assert_eq!(fixture.drops.get(), 0);
    drop(fixture.runtime);
    assert!(shared.upgrade().is_none());
    assert_eq!(fixture.drops.get(), 1);
    waker.wake();
    assert!(ready.lock().unwrap().stack.is_empty());
}

#[test]
fn cancellation_removes_waits_without_cancelling_other_consumers() {
    let mut fixture = fixture(vec![
        Op::Alias(0),
        Op::Number(8),
        Op::All(vec![0, 1]),
        Op::Alias(1),
    ]);
    let cancelled = fixture.runtime.demand(key(2));
    fixture.runtime.poll_one();
    let other = fixture.runtime.demand(key(3));
    fixture.runtime.publish(cancelled, Err(Failure::Cancelled));
    fixture.runtime.run_closed(terminal);
    assert_eq!(
        fixture.runtime.result(cancelled).as_deref(),
        Some(&Err(Failure::Cancelled))
    );
    assert_eq!(
        fixture.runtime.result(other).as_deref(),
        Some(&Ok(Value::Number(8)))
    );
    assert_retired(&fixture);
}

#[test]
fn successive_discovered_cycles_are_counted_as_distinct_stall_passes() {
    let mut fixture = fixture(vec![Op::Alias(0), Op::Alias(1), Op::TwoCycles(0, 1)]);
    let root = fixture.runtime.demand(key(2));
    fixture.runtime.run_closed(terminal);
    assert_eq!(
        fixture.runtime.result(root).as_deref(),
        Some(&Ok(Value::Number(42)))
    );
    assert_eq!(fixture.runtime.metrics().stall_passes, 2);
    assert_retired(&fixture);
}

#[test]
fn borrowed_host_is_available_to_siblings_while_parent_is_suspended() {
    let mut host = 0;
    let shared = Rc::new(RefCell::new(&mut host));
    let factory_host = shared.clone();
    let mut runtime = Runtime::new(move |context: TaskContext<'_, usize, ()>, operation| {
        let host = factory_host.clone();
        Box::pin(async move {
            **host.borrow_mut() += 1;
            if operation == 0 {
                context.request_all([1, 2]).await;
            }
            **host.borrow_mut() += 1;
        })
    });
    runtime.demand(0);
    runtime.poll_one();
    assert_eq!(**shared.borrow(), 1);
    runtime.run_closed(|_, _| panic!("borrowed host fixture must finish"));
    assert_eq!(**shared.borrow(), 6);
    drop(runtime);
    drop(shared);
    assert_eq!(host, 6);
}

#[test]
fn deep_cycle_failure_resumes_and_retires_downstream_chain_without_recursion() {
    let size = 65_536;
    let mut operations: Vec<_> = (1..size).map(Op::Alias).collect();
    operations.push(Op::Alias(size - 1));
    let mut fixture = fixture(operations);
    let root = fixture.runtime.demand(key(0));
    let mut forced = Vec::new();
    fixture.runtime.run_closed(|key, cause| {
        forced.push(*key);
        terminal(key, cause)
    });
    assert_eq!(forced, vec![key(size - 1)]);
    assert!(matches!(
        fixture.runtime.result(root).as_deref(),
        Some(Err(Failure::Cycle(_)))
    ));
    assert_eq!(fixture.runtime.metrics().stall_passes, 1);
    assert_eq!(fixture.runtime.metrics().polls, (2 * size - 1) as u64);
    assert_retired(&fixture);
}

#[test]
fn later_stall_work_depends_on_live_edges_after_a_wide_completed_join() {
    let mut previous_work = None;
    for width in [256, 1024, 4096] {
        let mut operations = vec![Op::Number(1); width];
        operations.push(Op::Alias(width));
        operations.push(Op::BatchThenCycle((0..width).collect(), width));
        let mut fixture = fixture(operations);
        let root = fixture.runtime.demand(key(width + 1));
        fixture.runtime.drain();
        assert_eq!(fixture.runtime.lifecycle().live_tasks, 2);
        assert_eq!(fixture.runtime.lifecycle().wait_slots, 2);
        assert_eq!(fixture.host.borrow().completed.len(), width);
        fixture.runtime.run_closed(terminal);
        assert_eq!(
            fixture.runtime.result(root).as_deref(),
            Some(&Ok(Value::Number(width as i64)))
        );
        let metrics = fixture.runtime.metrics();
        assert_eq!(metrics.unique_tasks, (width + 2) as u64);
        assert_eq!(metrics.stall_passes, 1);
        assert!(metrics.stall_graph_visits <= 64);
        if let Some(previous) = previous_work {
            assert_eq!(metrics.stall_graph_visits, previous);
        }
        previous_work = Some(metrics.stall_graph_visits);
        // These counters cover explicit visits. Avoiding retained hash-table
        // capacity scans also requires the runtime's dense active-edge storage.
        assert_retired(&fixture);
    }
}
