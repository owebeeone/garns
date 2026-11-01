//! I5 production growth for concept values, validity and scalar expression views.
//! Synthetic inputs exclude viable-candidate ranking and string concatenation.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

type Work = Vec<(&'static str, u64)>;

fn measured(session: &Session<'_>) -> Work {
    let c = &session.store.counters;
    vec![
        ("runs", c.retained_runs),
        ("tasks", c.retained_tasks),
        ("concept bodies", c.retained_concept_bodies),
        ("concept requests", c.retained_concept_requests),
        ("expression tasks", c.retained_expression_tasks),
        ("scalar operators", c.retained_scalar_operators),
        ("scalar source visits", c.retained_scalar_source_visits),
        ("boolean operands", c.retained_boolean_operands),
        ("operator nodes", c.retained_operator_nodes),
        ("operator lookups", c.retained_operator_lookups),
        ("plans", c.retained_plan_entries),
        ("plan lookups", c.retained_plan_lookups),
        ("child requests", c.retained_child_requests),
        ("context limits", c.retained_context_limits),
        ("retained depth", c.retained_max_depth),
        ("set node visits", c.retained_set_node_visits),
        ("set nodes", c.retained_set_nodes),
        ("set unions", c.retained_set_unions),
        ("set lookups", c.retained_set_lookups),
        ("set iterations", c.retained_set_iterations),
        ("set conversions", c.retained_set_conversions),
        ("supports", c.retained_supports),
        ("support formation slots", c.support_formation_slots),
        ("support rebase slots", c.support_rebase_slots),
        ("support interface visits", c.support_interface_visits),
        ("failure recipe visits", c.retained_failure_recipe_visits),
        ("child publication rows", c.retained_publication_rows),
        ("polls", c.retained_polls),
        ("requests", c.retained_requests),
        ("joins", c.retained_join_slots),
        ("notifications", c.retained_notifications),
        ("peak", c.retained_peak_live_tasks),
        ("stalls", c.retained_stall_passes),
        ("stall scans", c.retained_stall_graph_visits),
        ("defaults", c.retained_defaults),
        ("admissions", c.retained_admissions),
        ("replays", c.retained_replays),
        ("guards", c.retained_guards),
        ("entry requirements", c.retained_entry_requirements),
        ("fallback requirements", c.retained_fallback_requirements),
        ("markers", c.retained_markers),
        ("retained bindings", c.retained_bindings),
        ("abstractions", c.recipe_abstractions),
        ("instantiations", c.recipe_instantiations),
        ("records", c.selection_records),
        ("candidates", c.selection_candidates),
        ("causes", c.selection_causes),
        ("paths", c.selection_paths),
        ("projections", c.selection_projections),
        ("ordering pairs", c.ordering_pairs),
        ("preflight requests", c.retained_preflight_requests),
        ("preflight headers", c.retained_preflight_headers),
        ("preflight edges", c.retained_preflight_edges),
        ("preflight propagations", c.retained_preflight_propagations),
        ("preflight nodes", c.retained_preflight_nodes.get()),
        ("terms", c.terms),
        ("environments", c.environments),
        ("instances", c.instances),
        ("bindings", c.bindings),
        ("frames", c.frames),
        ("pattern steps", c.pattern_steps),
        ("normalization steps", c.normalization_steps),
        ("semantic environment steps", c.environment_steps.get()),
        ("causal environment steps", session.uses.environment_steps),
        ("evidence steps", session.uses.evidence_steps),
        ("pack evidence steps", session.uses.pack_evidence_steps),
        ("pack union steps", session.uses.pack_union_steps),
        ("causal value nodes", c.causal_value_nodes),
        ("validity nodes", c.validity_nodes),
    ]
}

fn amount(work: &[(&str, u64)], name: &str) -> u64 {
    work.iter().find(|item| item.0 == name).unwrap().1
}

struct Case {
    source: String,
    bodies: usize,
    concept_requests: usize,
    runs: usize,
    queries: usize,
    error: Option<&'static str>,
}

fn test_aliases(source: &mut String, expression: &str, expected: &str) {
    source.push_str(&format!(
        "module Test {{public alias Cold0 = {expression}; public alias Warm0 = {expression}; public alias Expected = {expected}}}"
    ));
}

fn work(case: Case) -> Work {
    let mut result = Vec::new();
    program(&case.source, |session, scope| {
        let initial = measured(session);
        let expected = resolve(session, scope, "Expected").unwrap();
        for index in 0..case.queries {
            let actual = resolve(session, scope, &format!("Cold{index}"));
            if let Some(code) = case.error {
                assert_eq!(actual.unwrap_err().code, code);
            } else {
                assert_eq!(actual.unwrap(), expected);
            }
        }
        let cold = measured(session);
        for (name, expected) in [
            ("concept bodies", case.bodies as u64),
            ("concept requests", case.concept_requests as u64),
            ("runs", case.runs as u64),
            ("context limits", 0),
            ("ordering pairs", 0),
            ("stalls", 0),
            ("stall scans", 0),
        ] {
            assert_eq!(
                amount(&cold, name) - amount(&initial, name),
                expected,
                "{name}"
            );
        }
        assert!(amount(&cold, "expression tasks") > amount(&initial, "expression tasks"));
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
        let warm = measured(session);
        for name in [
            "runs",
            "tasks",
            "plans",
            "concept bodies",
            "concept requests",
            "expression tasks",
            "scalar operators",
            "scalar source visits",
            "boolean operands",
            "operator nodes",
            "child requests",
            "supports",
            "defaults",
            "admissions",
            "replays",
            "guards",
            "entry requirements",
            "fallback requirements",
            "records",
            "child publication rows",
            "polls",
            "requests",
            "joins",
            "notifications",
        ] {
            assert_eq!(amount(&warm, name), amount(&cold, name), "warm {name}");
        }
        result = warm
            .into_iter()
            .zip(initial)
            .map(|((name, after), (_, before))| (name, after - before))
            .collect();
    });
    result
}

fn linear(label: &str, sizes: [usize; 2], small: Work, large: Work) {
    for ((name, a), (large_name, b)) in small.iter().zip(&large) {
        assert_eq!(name, large_name);
        eprintln!("{label}, {}/{}: {name} = {a}/{b}", sizes[0], sizes[1]);
    }
    for ((name, a), (_, b)) in small.into_iter().zip(large) {
        assert!(b * 10 <= a * 45, "{label} {name}: {a} -> {b} exceeds 4.5x");
    }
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
        bodies: count,
        concept_requests: count - 1,
        runs: 1,
        queries: 1,
        error: (mixed && !carried && !value).then_some("E_NO_SPECIALIZATION"),
    }
}

/// Concept results are Boolean values: a successfully computed false is not a
/// failed application. Both outcomes must traverse the retained concept graph.
#[test]
fn closed_and_carried_concept_chains_have_linear_work() {
    for carried in [false, true] {
        for value in [false, true] {
            let label = format!("concept chain carried={carried} value={value}");
            linear(
                &label,
                [256, 1024],
                work(chain(256, carried, value, false)),
                work(chain(1024, carried, value, false)),
            );
        }
    }
}

#[test]
fn alternating_concept_and_module_support_chains_have_linear_work() {
    for carried in [false, true] {
        for value in [false, true] {
            let label = format!("mixed chain carried={carried} value={value}");
            linear(
                &label,
                [256, 1024],
                work(chain(256, carried, value, true)),
                work(chain(1024, carried, value, true)),
            );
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
        bodies: 1,
        concept_requests: count,
        runs: if validity { count } else { 1 },
        queries: if validity { count } else { 1 },
        error: None,
    }
}

/// False rejects evaluated guards, but supports(Shared[0]) succeeds because
/// that same false concept application is valid. Both paths share one body job.
#[test]
fn many_consumers_share_one_false_concept_without_confusing_value_and_validity() {
    for validity in [false, true] {
        linear(
            &format!("shared validity={validity}"),
            [256, 1024],
            work(shared(256, validity)),
            work(shared(1024, validity)),
        );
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
        bodies: count,
        concept_requests: count - 1,
        runs: 1,
        queries: 1,
        error: None,
    }
}

/// Entry clauses contribute distinct validity witnesses; AND(true, tail) and
/// OR(false, tail) require every operand and contribute distinct value witnesses.
#[test]
fn distinct_ambient_value_and_validity_witnesses_do_not_copy_every_suffix() {
    for validity in [false, true] {
        for value in [false, true] {
            linear(
                &format!("ambient validity={validity} value={value}"),
                [256, 1024],
                work(ambient(256, validity, value)),
                work(ambient(1024, validity, value)),
            );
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
        bodies: 1,
        concept_requests: 0,
        runs: 1,
        queries: 1,
        error: None,
    }
}

fn scalar_bridge(count: usize) -> Work {
    let prefix = vec!["1"; count].join(" + ");
    let mut source = format!(
        "concept Flag[value N:Integer] = evaluate(true)\nconcept Arithmetic[value N:Integer] = evaluate({prefix} + Flag[N])\n"
    );
    test_aliases(&mut source, "Arithmetic[0]", "true");
    let result = work(Case {
        source,
        bodies: 2,
        concept_requests: 1,
        runs: 1,
        queries: 1,
        error: Some("E_CONSTANT_OPERAND_TYPE"),
    });
    // Numeric prefix operations succeed; the required final Boolean operand
    // fails. This actually enters the migrated scalar bridge, unlike a pure leaf.
    assert_eq!(amount(&result, "scalar operators"), count as u64);
    assert_eq!(amount(&result, "concept requests"), 1);
    assert!(amount(&result, "scalar source visits") >= count as u64);
    result
}

/// Count real scalar bridge construction and evaluation. Numeric-only controls
/// remain synchronous leaves; bounded grouping respects the CST depth ceiling.
#[test]
fn scalar_bridge_and_pure_numeric_leaves_have_linear_work() {
    linear(
        "migrated scalar bridge",
        [256, 1024],
        scalar_bridge(256),
        scalar_bridge(1024),
    );
    linear(
        "pure flat scalar leaf",
        [256, 1024],
        work(arithmetic(256, false)),
        work(arithmetic(1024, false)),
    );
    linear(
        "pure bounded skew scalar leaf",
        [4, 16],
        work(arithmetic(4, true)),
        work(arithmetic(16, true)),
    );
}
