//! Scheduler termination, demand boundaries and structured dependency checks.
mod support;

use garns_resolver::templates::Session;
use support::{program, program_with_depth, resolve};

fn work(s: &Session<'_>) -> [u64; 10] {
    let c = &s.store.counters;
    [
        c.retained_runs,
        c.retained_tasks,
        c.retained_child_requests,
        c.retained_supports,
        c.retained_defaults,
        c.retained_admissions,
        c.retained_guards,
        c.retained_polls,
        c.selection_records,
        c.retained_stall_passes,
    ]
}

/// P3-007/P3-010: definite rejection does not demand an unreachable recursive
/// guard. The three variants reject at pattern, capture admission and replay.
#[test]
fn rejected_candidates_do_not_request_unreachable_recursive_guards() {
    for (formals, pattern, actual) in [
        ("", "0", "1"),
        ("value K:Integer", "K", "\"text\""),
        ("value K:Integer", "K,K+1", "1,3"),
    ] {
        let primary = if pattern.contains(',') {
            "value A,value B"
        } else {
            "value A"
        };
        let recursive = if pattern.contains(',') {
            "K,K+1"
        } else if formals.is_empty() {
            "0"
        } else {
            "K"
        };
        let declaration = if formals.is_empty() {
            "specialize".to_owned()
        } else {
            format!("specialize[{formals}]")
        };
        let source = format!("module Loop[{primary}] {{public alias Result = Integer}}
            {declaration} module Loop[{pattern}] requires supports(Loop[{recursive}]) {{public alias Result = Text}}
            module Test {{public alias Actual = Loop[{actual}].Result; public alias Expected = Integer}}"
        );
        program(&source, |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            let runs = s.store.counters.retained_runs;
            assert_eq!(resolve(s, scope, "Actual").unwrap(), expected);
            let cold = work(s);
            assert_eq!(resolve(s, scope, "Actual").unwrap(), expected);
            assert_eq!(work(s), cold);
            assert_eq!(s.store.counters.retained_runs, runs + 1);
            assert_eq!(s.store.counters.retained_supports, 0);
            assert_eq!(s.store.counters.retained_child_requests, 0);
            assert_eq!(s.store.counters.retained_stall_passes, 0);
        });
    }
}

/// P3-007/P3-010: a cycle is hard even beside a viable candidate; it retires
/// cleanly and does not poison a later independent migrated family.
#[test]
fn self_and_mutual_cycles_are_hard_and_leave_healthy_queries_usable() {
    for mutual in [false, true] {
        for cycle_first in [true, false] {
            let target = if mutual { "Other" } else { "Loop" };
            let cycle = format!(
                "specialize[value K:Integer] module Loop[K] requires supports({target}[K]) {{}}"
            );
            let viable = "specialize[value K:Integer] module Loop[K] requires evaluate(K > 0) {}";
            let candidates = if cycle_first {
                format!("{cycle}\n{viable}")
            } else {
                format!("{viable}\n{cycle}")
            };
            let other = if mutual {
                "module Other[value N:Integer]; specialize[value K:Integer] module Other[K] requires supports(Loop[K]) {}"
            } else {
                ""
            };
            let source = format!("module Loop[value N:Integer] {{}}
                {candidates}
                {other}
                module Leaf[value N:Integer] requires evaluate(N > 0) {{}}
                module Healthy[value N:Integer];
                specialize[value K:Integer] module Healthy[K] requires supports(Leaf[K]) {{}}
                module Test {{public alias Bad = Loop[1]; public alias BadAgain = Loop[1]; public alias Good = Healthy[1]}}"
            );
            program(&source, |s, scope| {
                assert_eq!(resolve(s, scope, "Bad").unwrap_err().code, "E_ALIAS_CYCLE");
                let cold = work(s);
                assert_eq!(
                    resolve(s, scope, "BadAgain").unwrap_err().code,
                    "E_ALIAS_CYCLE"
                );
                let warm = work(s);
                // BadAgain is a distinct authored alias, so it needs its own
                // root continuation. The shared cyclic selection must not rerun.
                for index in [2, 3, 4, 5, 6, 8, 9] {
                    assert_eq!(
                        warm[index], cold[index],
                        "warm cycle repeated semantic work at counter {index}"
                    );
                }
                let runs = s.store.counters.retained_runs;
                let good = resolve(s, scope, "Good").unwrap();
                assert!(!s.store.contains_dependent(good));
                assert_eq!(s.store.counters.retained_runs, runs + 1);
                assert_eq!(
                    s.store.counters.retained_supports,
                    if mutual { 3 } else { 2 }
                );
                assert_eq!(s.store.counters.retained_stall_passes, 1);
            });
        }
    }
}

/// P3-007: SCC publication must not erase an earlier authored hard outcome.
#[test]
fn cycle_diagnostics_preserve_authored_candidate_order() {
    let guards = ["evaluate(Missing)", "supports(Loop[K])"];
    for order in [[0, 1], [1, 0]] {
        let source = format!(
            "module Loop[value N:Integer] {{}}
            specialize[value K:Integer] module Loop[K] requires {} {{}}
            specialize[value K:Integer] module Loop[K] requires {} {{}}
            module Test {{public alias Bad = Loop[1]}}",
            guards[order[0]], guards[order[1]]
        );
        program(&source, |s, scope| {
            for _ in 0..2 {
                let error = resolve(s, scope, "Bad").unwrap_err();
                assert_eq!(
                    error.code,
                    if order[0] == 0 {
                        "E_NAME"
                    } else {
                        "E_ALIAS_CYCLE"
                    }
                );
            }
            assert_eq!(s.store.counters.retained_runs, 1);
            assert_eq!(s.store.counters.retained_supports, 1);
            assert_eq!(s.store.counters.retained_stall_passes, 1);
        });
    }
}

/// A structured outgoing edge remains in the scheduler's cyclic dependency
/// closure. Alternate entries must observe the same cycle without a legacy route.
#[test]
fn structured_edge_keeps_the_whole_cyclic_dependency_closure() {
    let source = "module A[value N:Integer] {}
        specialize[value K:Integer] module A[K] requires supports(B[K]) {}
        module B[value N:Integer] {}
        specialize[value K:Integer] module B[K] requires supports(A[K]) {}
        specialize[value K:Integer] module B[K] requires supports(Unsupported[[K]]) {}
        module Unsupported[value Items:list[Integer]] {}
        module Test {public alias First=A[1]; public alias Second=B[1]}";
    for order in [["First", "Second"], ["Second", "First"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    assert_eq!(resolve(s, scope, name).unwrap_err().code, "E_ALIAS_CYCLE");
                }
            }
            assert!(s.store.counters.retained_runs > 0);
            assert!(s.store.counters.retained_tasks > 0);
            assert!(s.store.counters.retained_supports > 0);
            assert!(s.store.counters.retained_child_requests > 0);
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        });
    }
}

fn countdown() -> &'static str {
    "module Loop[value N:Integer,value More:Boolean];
    specialize[value K:Integer] module Loop[K,false] {}
    specialize[value K:Integer] module Loop[K,true] requires supports(Loop[K-1,K>1]) {}
    module Outer[value N:Integer] {
        public module Pending[value X:Integer];
        specialize[value K:Integer] module Pending[K] requires supports(Loop[N,true]) {}
        public alias Result = Pending[1]
    }
    module Test {public alias Deep=Loop[96,true]; public alias Shallow=Loop[48,true]; public alias Open=Outer.Result}"
}

/// P3-010/P3-191: distinct instances terminate at the actual base pattern. An
/// open application stays symbolic instead of expanding an infinite key series.
#[test]
fn finite_distinct_instance_recursion_and_symbolic_input_terminate() {
    program(countdown(), |s, scope| {
        let deep = resolve(s, scope, "Deep").unwrap();
        assert!(!s.store.contains_dependent(deep));
        assert_eq!(s.store.counters.retained_runs, 1);
        assert_eq!(s.store.counters.retained_child_requests, 96);
        assert_eq!(s.store.counters.selection_records, 97);
        let cold = work(s);
        assert_eq!(resolve(s, scope, "Deep").unwrap(), deep);
        assert_eq!(work(s), cold);
        let requests = s.store.counters.retained_child_requests;
        let open = resolve(s, scope, "Open").unwrap();
        assert!(s.store.contains_dependent(open));
        assert_eq!(s.store.counters.retained_child_requests, requests);
    });
}

/// Contextual work-depth failure cannot poison a descendant whose shallow use
/// fits the same budget. A completed suffix may legitimately make Deep succeed.
#[test]
fn contextual_depth_failure_does_not_poison_a_shallow_suffix() {
    program_with_depth(countdown(), 64, |s, scope| {
        assert_eq!(resolve(s, scope, "Deep").unwrap_err().code, "E_ALIAS_LIMIT");
        let shallow = resolve(s, scope, "Shallow").unwrap();
        assert!(!s.store.contains_dependent(shallow));
        let cold = work(s);
        assert_eq!(resolve(s, scope, "Shallow").unwrap(), shallow);
        assert_eq!(work(s), cold);
        let deep = resolve(s, scope, "Deep").unwrap();
        assert!(!s.store.contains_dependent(deep));
        let completed = work(s);
        assert_eq!(resolve(s, scope, "Deep").unwrap(), deep);
        assert_eq!(work(s), completed);
    });
    program_with_depth(countdown(), 64, |s, scope| {
        resolve(s, scope, "Shallow").unwrap();
        resolve(s, scope, "Deep").unwrap();
        assert_eq!(s.store.counters.retained_stall_passes, 0);
    });
}

/// Distinct keys never form an SCC: the configured work-depth budget must stop
/// this expansion and retire it without preventing a healthy subsequent query.
#[test]
fn unbounded_distinct_instance_recursion_is_a_hard_resource_failure() {
    let source = "module Loop[value N:Integer];
        specialize[value K:Integer] module Loop[K] requires supports(Loop[K-1]) {}
        module Leaf[value N:Integer] requires evaluate(N > 0) {}
        module Healthy[value N:Integer];
        specialize[value K:Integer] module Healthy[K] requires supports(Leaf[K]) {}
        module Test {public alias Bad=Loop[1]; public alias Good=Healthy[1]}";
    program_with_depth(source, 64, |s, scope| {
        for _ in 0..2 {
            let before = s.store.counters.retained_child_requests;
            assert_eq!(resolve(s, scope, "Bad").unwrap_err().code, "E_ALIAS_LIMIT");
            let requested = s.store.counters.retained_child_requests - before;
            assert!(requested > 0 && requested <= 64);
            let good = resolve(s, scope, "Good").unwrap();
            assert!(!s.store.contains_dependent(good));
        }
        assert_eq!(s.store.counters.retained_stall_passes, 0);
        assert_eq!(s.store.counters.retained_context_limits, 2);
    });
}

/// A child's lexical owner still carries its enclosing structured value;
/// scheduler dependencies must preserve that bound environment.
#[test]
fn child_keeps_its_structured_lexical_owner_in_the_scheduler() {
    let source = "module Outer[value xs:list[Integer]] {
        public module Child[value N:Integer] {}
        specialize[value K:Integer,value Next=xs] module Child[K] {public alias Item=Next[1]}
        public module Parent[value N:Integer] {public alias Result=Integer}
        specialize[value K:Integer] module Parent[K] requires supports(Child[K]) {public alias Result=Text}
        public alias Result=Parent[1].Result
        public alias Item=Child[1].Item
    }
    module Test {public alias Result=Outer[[1,2]].Result; public alias Item=Outer[[1,2]].Item; public alias Expected=Text; public alias Two=2}";
    for order in [["Result", "Item"], ["Item", "Result"]] {
        program(source, |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            let two = resolve(s, scope, "Two").unwrap();
            for _ in 0..2 {
                for name in order {
                    let actual = resolve(s, scope, name).unwrap();
                    if name == "Result" {
                        assert_eq!(actual, expected);
                    } else {
                        assert_eq!(s.constant_value(actual), s.constant_value(two));
                    }
                }
            }
            assert!(s.store.counters.retained_runs > 0);
            assert!(s.store.counters.retained_tasks > 0);
            assert!(s.store.counters.retained_child_requests > 0);
            assert!(s.route_audit.root.is_empty());
            assert!(s.route_audit.in_task.is_empty());
        });
    }
}
