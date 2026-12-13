//! Pending, failure and preflight boundaries of the one-edge supports slice.
mod support;

use support::{program, program_with_depth, resolve};

/// P3-010/P3-191: a pending support outcome cannot enter the possible selected
/// parent body. A later true binding reaches its error; false uses the primary.
#[test]
fn pending_child_does_not_enter_the_possible_selected_parent_body() {
    let source = "module Outer[value Flag:Boolean] {
            public module Child[value N:Integer] requires all evaluate(Flag) {}
            public module Parent[value N:Integer] {public alias Result = Integer}
            specialize[value K:Integer] module Parent[K] requires supports(Child[K]) {public alias Result = MissingBody}
            public alias Result = Parent[1].Result
        }
        module Test {public alias Open = Outer.Result; public alias Yes = Outer[true].Result; public alias No = Outer[false].Result; public alias Expected = Integer}";
    for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
        program(source, |session, scope| {
            let integer = resolve(session, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = resolve(session, scope, name);
                    match name {
                        "Open" => assert!(session.store.contains_dependent(result.unwrap())),
                        "No" => assert_eq!(result.unwrap(), integer),
                        "Yes" => {
                            let error = result.unwrap_err();
                            assert_eq!(error.code, "E_NAME");
                            assert!(error.message.contains("MissingBody"));
                            assert_eq!(error.line, 4);
                        }
                        _ => unreachable!(),
                    }
                }
            }
            support::assert_scheduler_roots(session);
            assert_eq!(session.store.counters.retained_supports, 3);
            assert_eq!(session.store.counters.retained_entry_requirements, 3);
        });
    }
}

/// P3-007/P3-010/P3-191: a parent waiting on a pending child does not abandon an
/// independent required default in another matching parent candidate.
#[test]
fn pending_support_keeps_independent_parent_sibling_validation() {
    let candidates = [
        "specialize[value K:Integer] module Parent[K, K] requires supports(Child[K]) {}",
        "specialize[value K:Integer, value Next:Integer = MissingDefault] module Parent[K, K + 0] {}",
    ];
    for candidate_order in [[0, 1], [1, 0]] {
        let source = format!(
            "module Outer[value Flag:Boolean] {{
                public module Child[value N:Integer] requires all evaluate(Flag) {{}}
                public module Parent[value A:Integer, value B:Integer] {{}}
                {} {}
                public alias Result = Parent[1, 1]
            }}
            module Test {{public alias Open = Outer.Result; public alias Yes = Outer[true].Result; public alias No = Outer[false].Result; public alias Healthy = Integer}}",
            candidates[candidate_order[0]], candidates[candidate_order[1]],
        );
        for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
            program(&source, |session, scope| {
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(session, scope, name).unwrap_err();
                        assert_eq!(error.code, "E_NAME");
                        assert!(error.message.contains("MissingDefault"));
                        resolve(session, scope, "Healthy").unwrap();
                    }
                }
                support::assert_scheduler_roots(session);
                assert_eq!(session.store.counters.retained_supports, 3);
                assert_eq!(session.store.counters.retained_defaults, 3);
            });
        }
    }
}

/// P3-191: a dependent child argument is a completed semantic pending outcome,
/// not a request to run selection on a not-yet-concrete child application.
#[test]
fn dependent_child_argument_waits_without_scheduling_a_child_selection() {
    let source = "module Outer[value Value:Integer] {
            public module Child[value N:Integer] requires evaluate(N > 0) {}
            public module Parent[value N:Integer] {public alias Result = Integer}
            specialize[value K:Integer] module Parent[K] requires supports(Child[Value]) {public alias Result = Text}
            public alias Result = Parent[1].Result
        }
        module Test {public alias Open = Outer.Result; public alias Yes = Outer[1].Result; public alias No = Outer[-1].Result; public alias IntegerType = Integer; public alias TextType = Text}";
    for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
        program(source, |session, scope| {
            let integer = resolve(session, scope, "IntegerType").unwrap();
            let text = resolve(session, scope, "TextType").unwrap();
            for _ in 0..2 {
                for name in order {
                    let before = session.store.counters.retained_child_requests;
                    let result = resolve(session, scope, name).unwrap();
                    match name {
                        "Open" => {
                            assert!(session.store.contains_dependent(result));
                            assert_eq!(session.store.counters.retained_child_requests, before);
                        }
                        "Yes" => assert_eq!(result, text),
                        "No" => assert_eq!(result, integer),
                        _ => unreachable!(),
                    }
                }
            }
            support::assert_scheduler_roots(session);
            assert_eq!(session.store.counters.retained_supports, 3);
            assert_eq!(session.store.counters.retained_child_requests, 2);
            assert_eq!(session.store.counters.retained_fallback_requirements, 2);
        });
    }
}

/// I4 migration of the original I3 exclusion control: both nested support
/// operations now share one driver, and the self-cycle is retained and cached.
/// The source outcomes are unchanged; deeper/resource coverage is separate.
#[test]
fn nested_and_self_support_migrate_to_one_retained_driver() {
    program("module Leaf[value N:Integer] requires evaluate(N > 0) {}
        module Mid[value N:Integer] {}
        specialize[value K:Integer] module Mid[K] requires supports(Leaf[K]) {}
        module Parent[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Parent[K] requires supports(Mid[K]) {public alias Result = Text}
        module Test {public alias First = Parent[1].Result; public alias Second = Parent[1].Result; public alias Expected = Text}", |session, scope| {
        let expected = resolve(session, scope, "Expected").unwrap();
        for name in ["First", "Second", "First"] {
            assert_eq!(resolve(session, scope, name).unwrap(), expected);
        }
        support::assert_scheduler_roots(session);
        assert_eq!(session.store.counters.retained_supports, 2);
        assert_eq!(session.store.counters.retained_child_requests, 2);
    });
    program(
        "module Loop[value N:Integer] {}
        specialize[value K:Integer] module Loop[K] requires supports(Loop[K]) {}
        module Test {public alias Bad = Loop[1]; public alias Healthy = Integer}",
        |session, scope| {
            for _ in 0..2 {
                assert_eq!(
                    resolve(session, scope, "Bad").unwrap_err().code,
                    "E_ALIAS_CYCLE"
                );
                resolve(session, scope, "Healthy").unwrap();
            }
            support::assert_scheduler_roots(session);
            assert_eq!(session.store.counters.retained_supports, 1);
            assert_eq!(session.store.counters.retained_child_requests, 1);
        },
    );
}

/// P3-007/P3-010: an early child producer resource failure remains its own
/// diagnostic, is published once, and does not become a missing-record error.
/// This is a bounded matching-budget control, not nested-support depth coverage.
#[test]
fn early_child_resource_failure_keeps_its_code_and_reuses_the_record() {
    let count = 96;
    let primary = (0..count)
        .map(|index| format!("value N{index}:Integer"))
        .collect::<Vec<_>>()
        .join(", ");
    let captures = (0..count)
        .map(|index| format!("value K{index}:Integer"))
        .collect::<Vec<_>>()
        .join(", ");
    let pattern = (0..count)
        .map(|index| format!("K{index}"))
        .collect::<Vec<_>>()
        .join(", ");
    let arguments = vec!["K"; count].join(", ");
    let source = format!(
        "module Child[{primary}] {{}}\nspecialize[{captures}] module Child[{pattern}] {{}}\nmodule Parent[value N:Integer] {{}}\nspecialize[value K:Integer] module Parent[K] requires supports(Child[{arguments}]) {{}}\nmodule Test {{public alias Result = Parent[1]; public alias Healthy = Integer}}"
    );
    for limit in [64, 4096] {
        program_with_depth(&source, limit, |session, scope| {
            let mut completed: Option<[u64; 10]> = None;
            for _ in 0..2 {
                let result = resolve(session, scope, "Result");
                if limit == 64 {
                    let error = result.unwrap_err();
                    assert_eq!(error.code, "E_ALIAS_LIMIT");
                    assert_eq!(error.line, 4);
                } else {
                    assert!(!session.store.contains_dependent(result.unwrap()));
                }
                resolve(session, scope, "Healthy").unwrap();
                let c = &session.store.counters;
                support::assert_scheduler_roots(session);
                assert_eq!(c.retained_child_requests, 1);
                assert_eq!(c.retained_supports, 1);
                assert_eq!(c.selection_records, 2);
                let work = [
                    c.retained_tasks,
                    c.retained_plan_entries,
                    c.retained_polls,
                    c.retained_requests,
                    c.retained_join_slots,
                    c.retained_defaults,
                    c.retained_admissions,
                    c.retained_replays,
                    c.retained_guards,
                    c.retained_publication_rows,
                ];
                if let Some(first) = completed {
                    for index in [1, 5, 6, 7, 8, 9] {
                        assert_eq!(
                            work[index], first[index],
                            "warm limit={limit}, counter {index}"
                        );
                    }
                } else {
                    completed = Some(work);
                }
            }
        });
    }
}
