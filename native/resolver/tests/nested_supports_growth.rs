//! Shared rejection proofs and nested support guards. Conformance runs the
//! corresponding growth generators at 256 and 1024.
mod support;

use support::{program, resolve};

#[derive(Clone, Copy)]
enum Outcome {
    Expected,
    Concrete,
    Error(&'static str),
}

struct Case {
    source: String,
    outcome: Outcome,
}

fn check(case: Case) {
    program(&case.source, |session, scope| {
        let expected = match case.outcome {
            Outcome::Expected => Some(resolve(session, scope, "Expected").unwrap()),
            _ => None,
        };
        let (initial_store, initial, _) = session.metrics();
        let cold_result = resolve(session, scope, "Cold");
        match case.outcome {
            Outcome::Expected => assert_eq!(cold_result.as_ref().unwrap(), &expected.unwrap()),
            Outcome::Concrete => {
                assert!(
                    !session
                        .store
                        .contains_dependent(*cold_result.as_ref().unwrap())
                );
            }
            Outcome::Error(code) => assert_eq!(cold_result.as_ref().unwrap_err().code, code),
        }
        let (cold_store, cold, _) = session.metrics();
        assert!(cold.unique_tasks > initial.unique_tasks);
        assert_eq!(cold.limits, initial.limits);
        assert_eq!(
            cold_store.work.ordering_pairs,
            initial_store.work.ordering_pairs
        );
        assert_eq!(cold.stall_passes, initial.stall_passes);
        assert_eq!(cold.stall_graph_visits, initial.stall_graph_visits);
        for name in ["Warm", "Cold"] {
            let warm_result = resolve(session, scope, name);
            match &cold_result {
                Ok(term) => assert_eq!(warm_result.unwrap(), *term),
                Err(error) => assert_eq!(warm_result.unwrap_err().code, error.code),
            }
        }
        let (warm_store, warm, _) = session.metrics();
        assert_eq!(warm_store.work.matcher_steps, cold_store.work.matcher_steps);
        assert_eq!(warm.stall_passes, cold.stall_passes);
        assert_eq!(warm.stall_graph_visits, cold.stall_graph_visits);
        assert_eq!(warm.limits, cold.limits);
    });
}

fn negative_wide(count: usize) -> Case {
    let mut source = String::from("module Child[value N:Integer];\n");
    for index in 0..count {
        source.push_str(&format!(
            "specialize[value K:Integer] module Child[K] requires evaluate(K > {index}) {{}}\n"
        ));
    }
    source.push_str("module Parent[value N:Integer] {public alias Result = Integer}\n");
    for index in 0..count {
        // Different written guards avoid duplicate registration; all request
        // the same child. Every child and parent candidate rejects, so there is
        // no viable-candidate ranking cost to obscure shared proof reuse.
        source.push_str(&format!(
            "specialize[value K:Integer] module Parent[K] requires supports(Child[K + {index} - {index}]) {{}}\n"
        ));
    }
    source.push_str("module Test {public alias Cold = Parent[0].Result; public alias Warm = Parent[0].Result; public alias Expected = Integer}");
    Case {
        source,
        outcome: Outcome::Expected,
    }
}

/// P3-004/P3-005. Registry key `nested/negative_wide`.
#[test]
fn shared_negative_child_proof_is_aggregated_once_for_many_guards() {
    for count in [256, 1024] {
        check(negative_wide(count));
    }
}

fn chain(count: usize, carried: bool, success: bool) -> Case {
    let mut source = String::new();
    let argument = if carried { "K" } else { "1" };
    for index in 0..count {
        let next = index + 1;
        source.push_str(&format!(
            "module F{index}[value N:Integer];\nspecialize[value K:Integer] module F{index}[K] requires supports(F{next}[{argument}]) {{}}\n"
        ));
    }
    let requirement = if carried {
        "N > 0"
    } else if success {
        "true"
    } else {
        "false"
    };
    source.push_str(&format!(
        "module F{count}[value N:Integer] requires evaluate({requirement}) {{}}\nmodule Parent[value N:Integer] {{public alias Result = Integer}}\nspecialize[value K:Integer] module Parent[K] requires supports(F0[{argument}]) {{public alias Result = Text}}\n"
    ));
    let input = if success { 1 } else { -1 };
    let expected = if success { "Text" } else { "Integer" };
    source.push_str(&format!(
        "module Test {{public alias Cold = Parent[{input}].Result; public alias Warm = Parent[{input}].Result; public alias Expected = {expected}}}"
    ));
    Case {
        source,
        outcome: if !carried && !success {
            Outcome::Error("E_TEMPLATE_REQUIREMENT")
        } else {
            Outcome::Expected
        },
    }
}

/// P3-004/P3-005/P3-007. Registry keys `nested/chain:closed_success`,
/// `nested/chain:closed_failure`, `nested/chain:carried_success`, `nested/chain:carried_failure`.
#[test]
fn closed_and_carried_success_and_failure_chains_have_linear_work() {
    for carried in [false, true] {
        for success in [true, false] {
            for count in [256, 1024] {
                check(chain(count, carried, success));
            }
        }
    }
}

fn ambient(count: usize, success: bool) -> Case {
    let flags = (0..count)
        .map(|i| format!("value Flag{i}:Boolean"))
        .collect::<Vec<_>>()
        .join(", ");
    let actuals = vec![if success { "true" } else { "false" }; count].join(", ");
    let mut source = format!("module Outer[{flags}] {{\n");
    for index in 0..count {
        if success {
            source.push_str(&format!(
                "public module F{index}[value N:Integer] requires all evaluate(Flag{index}) {{}}\n"
            ));
        } else {
            // Independent false guards add a distinct captured cause at every
            // level; declaration-only families cannot mask exhaustion by fallback.
            source.push_str(&format!(
                "public module F{index}[value N:Integer];\nspecialize[value K:Integer] module F{index}[K] requires evaluate(Flag{index}) {{}}\n"
            ));
        }
        if index + 1 < count {
            source.push_str(&format!(
                "specialize[value K:Integer] module F{index}[K] requires supports(F{}[K]) {{}}\n",
                index + 1
            ));
        } else if !success {
            source.push_str(&format!(
                "specialize[value K:Integer] module F{index}[K] requires evaluate(K > 0) {{}}\n"
            ));
        }
    }
    let input = if success { 1 } else { -1 };
    source.push_str(&format!(
        "public alias Result = F0[{input}]\n}}\nmodule Test {{public alias Cold = Outer[{actuals}].Result; public alias Warm = Outer[{actuals}].Result}}"
    ));
    Case {
        source,
        outcome: if success {
            Outcome::Concrete
        } else {
            Outcome::Error("E_NO_SPECIALIZATION")
        },
    }
}

/// P3-004/P3-005. Registry key `nested/ambient:success`.
#[test]
fn distinct_captured_success_witnesses_do_not_copy_every_suffix() {
    for count in [256, 1024] {
        check(ambient(count, true));
    }
}

/// Registry key `nested/ambient:rejection`.
#[test]
fn distinct_captured_rejection_witnesses_do_not_copy_every_suffix() {
    for count in [256, 1024] {
        check(ambient(count, false));
    }
}

fn cyclic_fanout(count: usize) {
    let mut source = String::from(
        "module Loop[value N:Integer];\nspecialize[value K:Integer] module Loop[K] requires supports(Loop[K]) {}\nmodule Parent[value N:Integer] {}\n",
    );
    for index in 0..count {
        source.push_str(&format!(
            "specialize[value K:Integer] module Parent[K] requires supports(Loop[K + {index} - {index}]) {{}}\n"
        ));
    }
    source.push_str("module Test {public alias Cold = Parent[1]; public alias Warm = Parent[1]}");
    program(&source, |session, scope| {
        let (initial_store, initial, _) = session.metrics();
        assert_eq!(
            resolve(session, scope, "Cold").unwrap_err().code,
            "E_ALIAS_CYCLE"
        );
        let (cold_store, cold, _) = session.metrics();
        assert!(cold.unique_tasks > initial.unique_tasks);
        assert_eq!(cold.limits, initial.limits);
        assert_eq!(
            cold_store.work.ordering_pairs,
            initial_store.work.ordering_pairs
        );
        assert_eq!(cold.stall_passes, initial.stall_passes + 1);
        assert!(cold.stall_graph_visits > initial.stall_graph_visits);
        for name in ["Warm", "Cold"] {
            assert_eq!(
                resolve(session, scope, name).unwrap_err().code,
                "E_ALIAS_CYCLE"
            );
        }
        let (warm_store, warm, _) = session.metrics();
        assert_eq!(warm_store.work.matcher_steps, cold_store.work.matcher_steps);
        assert_eq!(warm.stall_passes, cold.stall_passes);
        assert_eq!(warm.stall_graph_visits, cold.stall_graph_visits);
        assert_eq!(warm.limits, cold.limits);
    });
}

/// P3-004/P3-007. Registry key `nested/cyclic_fanout`.
/// Check the stall before and after both repeats at the registry sizes.
#[test]
fn simultaneous_waiters_on_one_cyclic_child_have_linear_retirement_work() {
    for count in [4, 16, 256, 1024] {
        cyclic_fanout(count);
    }
}
