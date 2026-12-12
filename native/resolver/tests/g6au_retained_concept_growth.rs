//! Concept values, validity and scalar expression views. Conformance runs these
//! generators at 256 and 1024, except bounded nested arithmetic at 4 and 16.
mod support;

use support::{program, resolve};

struct Case {
    source: String,
    queries: usize,
    error: Option<&'static str>,
}

fn test_aliases(source: &mut String, expression: &str, expected: &str) {
    source.push_str(&format!(
        "module Test {{public alias Cold0 = {expression}; public alias Warm0 = {expression}; public alias Expected = {expected}}}"
    ));
}

fn check(case: Case) {
    program(&case.source, |session, scope| {
        let expected = resolve(session, scope, "Expected").unwrap();
        let (initial_store, initial_runtime, _) = session.metrics();
        for index in 0..case.queries {
            let actual = resolve(session, scope, &format!("Cold{index}"));
            if let Some(code) = case.error {
                assert_eq!(actual.unwrap_err().code, code);
            } else {
                assert_eq!(actual.unwrap(), expected);
            }
        }
        let (cold_store, cold_runtime, _) = session.metrics();
        assert_eq!(cold_runtime.limits, initial_runtime.limits);
        assert_eq!(cold_runtime.stall_passes, initial_runtime.stall_passes);
        assert_eq!(
            cold_runtime.stall_graph_visits,
            initial_runtime.stall_graph_visits
        );
        assert_eq!(
            cold_store.work.ordering_pairs,
            initial_store.work.ordering_pairs
        );
        for prefix in ["Warm", "Cold"] {
            for index in (0..case.queries).rev() {
                let actual = resolve(session, scope, &format!("{prefix}{index}"));
                if let Some(code) = case.error {
                    assert_eq!(actual.unwrap_err().code, code);
                } else {
                    assert_eq!(actual.unwrap(), expected);
                }
            }
        }
    });
}

fn chain(count: usize, carried: bool, value: bool, mixed: bool) -> Case {
    let mut source = String::new();
    let argument = if carried { "N" } else { "1" };
    for index in 0..count - 1 {
        let next = index + 1;
        if mixed {
            source.push_str(&format!(
                "concept C{index}[value N:Integer] = supports(M{index}[{argument}])\nmodule M{index}[value N:Integer];\nspecialize[value K:Integer] module M{index}[K] requires evaluate(C{next}[K]) {{}}\n"
            ));
        } else {
            source.push_str(&format!(
                "concept C{index}[value N:Integer] = evaluate(C{next}[{argument}])\n"
            ));
        }
    }
    let leaf = if carried {
        "N > 0"
    } else if value {
        "true"
    } else {
        "false"
    };
    source.push_str(&format!(
        "concept C{}[value N:Integer] = evaluate({leaf})\n",
        count - 1
    ));
    let input = if value { 1 } else { -1 };
    test_aliases(
        &mut source,
        &format!("C0[{input}]"),
        if value { "true" } else { "false" },
    );
    Case {
        source,
        queries: 1,
        error: (mixed && !carried && !value).then_some("E_NO_SPECIALIZATION"),
    }
}

/// A valid concept application can produce either Boolean result.
/// Registry keys `concept/chain:closed_false`, `concept/chain:closed_true`,
/// `concept/chain:carried_false`, `concept/chain:carried_true`.
#[test]
fn closed_and_carried_concept_chains_have_linear_work() {
    for carried in [false, true] {
        for value in [false, true] {
            for count in [256, 1024] {
                check(chain(count, carried, value, false));
            }
        }
    }
}

/// Registry keys `concept/chain_mixed:closed_false`, `concept/chain_mixed:closed_true`,
/// `concept/chain_mixed:carried_false`, `concept/chain_mixed:carried_true`.
#[test]
fn alternating_concept_and_module_support_chains_have_linear_work() {
    for carried in [false, true] {
        for value in [false, true] {
            for count in [256, 1024] {
                check(chain(count, carried, value, true));
            }
        }
    }
}

fn shared(count: usize, validity: bool) -> Case {
    let mut source = String::from(
        "concept Shared[value N:Integer] = evaluate(N > 0)\nmodule Parent[value N:Integer] {public alias Result = Integer}\n",
    );
    if validity {
        source.push_str("specialize[value K:Integer] module Parent[K] requires supports(Shared[0]) {public alias Result = Text}\nmodule Test {public alias Expected = Text\n");
        for index in 0..count {
            source.push_str(&format!("public alias Cold{index} = Parent[{index}].Result; public alias Warm{index} = Parent[{index}].Result;\n"));
        }
        source.push('}');
    } else {
        for index in 0..count {
            source.push_str(&format!("specialize[value K:Integer] module Parent[K] requires evaluate(Shared[K + {index} - {index}]) {{public alias Result = Text}}\n"));
        }
        test_aliases(&mut source, "Parent[0].Result", "Integer");
    }
    Case {
        source,
        queries: if validity { count } else { 1 },
        error: None,
    }
}

/// False rejects evaluated guards, but supports(Shared[0]) succeeds because
/// that same false concept application is valid. Both paths share one body job.
/// Registry keys `concept/shared:value` and `concept/shared:validity`.
#[test]
fn many_consumers_share_one_false_concept_without_confusing_value_and_validity() {
    for validity in [false, true] {
        for count in [256, 1024] {
            check(shared(count, validity));
        }
    }
}

fn ambient(count: usize, validity: bool, value: bool) -> Case {
    let flags = (0..count)
        .map(|index| format!("value Flag{index}:Boolean"))
        .collect::<Vec<_>>()
        .join(", ");
    let actuals = vec![if validity || value { "true" } else { "false" }; count].join(", ");
    let mut source = format!("module Outer[{flags}] {{\n");
    for index in 0..count {
        let tail = if index + 1 == count {
            "N > 0".to_owned()
        } else {
            format!("C{}[N]", index + 1)
        };
        if validity {
            source.push_str(&format!("public concept C{index}[value N:Integer] requires all evaluate(Flag{index}) = evaluate({tail})\n"));
        } else {
            let operator = if value { "and" } else { "or" };
            source.push_str(&format!("public concept C{index}[value N:Integer] = evaluate(Flag{index} {operator} ({tail}))\n"));
        }
    }
    source.push_str(&format!(
        "public alias Result = C0[{}]\n}}\n",
        if value { 1 } else { -1 }
    ));
    test_aliases(
        &mut source,
        &format!("Outer[{actuals}].Result"),
        if value { "true" } else { "false" },
    );
    Case {
        source,
        queries: 1,
        error: None,
    }
}

/// Entry clauses contribute distinct validity witnesses; AND(true, tail) and
/// OR(false, tail) require every operand and contribute distinct value witnesses.
/// Registry keys `concept/ambient:value_false`, `concept/ambient:value_true`,
/// `concept/ambient:validity_false`, `concept/ambient:validity_true`.
#[test]
fn distinct_ambient_value_and_validity_witnesses_do_not_copy_every_suffix() {
    for validity in [false, true] {
        for value in [false, true] {
            for count in [256, 1024] {
                check(ambient(count, validity, value));
            }
        }
    }
}

fn arithmetic(count: usize, nested: bool) -> Case {
    let expression = if nested {
        (0..count).fold("1".to_owned(), |tail, _| format!("(1 + {tail})"))
    } else {
        vec!["1"; count + 1].join(" + ")
    };
    let mut source = format!(
        "concept Arithmetic[value N:Integer] = evaluate(({expression}) == {})\n",
        count + 1
    );
    test_aliases(&mut source, "Arithmetic[0]", "true");
    Case {
        source,
        queries: 1,
        error: None,
    }
}

fn scalar_bridge(count: usize) {
    let prefix = vec!["1"; count].join(" + ");
    let mut source = format!(
        "concept Flag[value N:Integer] = evaluate(true)\nconcept Arithmetic[value N:Integer] = evaluate({prefix} + Flag[N])\n"
    );
    test_aliases(&mut source, "Arithmetic[0]", "true");
    check(Case {
        source,
        queries: 1,
        error: Some("E_CONSTANT_OPERAND_TYPE"),
    });
}

/// Registry keys `concept/scalar_bridge`, `concept/arithmetic:flat`, `concept/arithmetic:nested`.
#[test]
fn scalar_bridge_and_pure_numeric_leaves_have_linear_work() {
    for count in [256, 1024] {
        scalar_bridge(count);
        check(arithmetic(count, false));
    }
    for count in [4, 16] {
        check(arithmetic(count, true));
    }
}
