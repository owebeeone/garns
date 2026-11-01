//! I4 production growth: shared rejection proofs and nested positive supports.
//! Synthetic scalar sources exclude viable-candidate ranking and parser timing.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

type Work = Vec<(&'static str, u64)>;

fn measured(session: &Session<'_>) -> Work {
    let c = &session.store.counters;
    vec![
        ("runs", c.retained_runs),
        ("tasks", c.retained_tasks),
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

#[derive(Clone, Copy)]
enum Outcome {
    Expected,
    Concrete,
    Error(&'static str),
}

struct Case {
    source: String,
    outcome: Outcome,
    supports: usize,
    records: usize,
}

fn work(case: Case) -> Work {
    let mut result = Vec::new();
    program(&case.source, |session, scope| {
        let initial = measured(session);
        let expected = match case.outcome {
            Outcome::Expected => Some(resolve(session, scope, "Expected").unwrap()),
            _ => None,
        };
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
        let cold = measured(session);
        for (name, expected) in [
            ("runs", 1),
            ("supports", case.supports as u64),
            ("child requests", case.supports as u64),
            ("context limits", 0),
            ("records", case.records as u64),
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
        // A different public alias and then the original one reuse completed
        // semantic work. Caller projection may still create use-local evidence.
        for name in ["Warm", "Cold"] {
            let warm_result = resolve(session, scope, name);
            match &cold_result {
                Ok(term) => assert_eq!(warm_result.unwrap(), *term),
                Err(error) => assert_eq!(warm_result.unwrap_err().code, error.code),
            }
        }
        let warm = measured(session);
        for name in [
            "runs",
            "tasks",
            "plans",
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
            "failure recipe visits",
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

fn linear(label: &str, small: Work, large: Work) {
    for ((name, a), (large_name, b)) in small.iter().zip(&large) {
        assert_eq!(name, large_name);
        eprintln!("{label}, 256/1024: {name} = {a}/{b}");
    }
    for ((name, a), (_, b)) in small.into_iter().zip(large) {
        assert!(b * 10 <= a * 45, "{label} {name}: {a} -> {b} exceeds 4.5x");
    }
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
        supports: count,
        records: 2,
    }
}

/// P3-004/P3-005: O(N) child rejection records and O(N) parent consumers must
/// not produce N² projections. The pre-I4 256/1024 counts are 65,536/1,048,576.
#[test]
fn shared_negative_child_proof_is_aggregated_once_for_many_guards() {
    linear(
        "negative wide",
        work(negative_wide(256)),
        work(negative_wide(1024)),
    );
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
        supports: count + 1,
        records: count + 2,
    }
}

/// P3-004/P3-005/P3-007: source selection, causal success and causal rejection
/// travel through the same retained runtime; no recursive legacy substitution.
#[test]
fn closed_and_carried_success_and_failure_chains_have_linear_work() {
    for carried in [false, true] {
        for success in [true, false] {
            let label = format!("chain carried={carried} success={success}");
            linear(
                &label,
                work(chain(256, carried, success)),
                work(chain(1024, carried, success)),
            );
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
        supports: count - 1,
        // The enclosing Outer instance has its own semantic selection record.
        records: count + 1,
    }
}

/// P3-004/P3-005: each suffix adds a different captured Boolean witness.
/// Deduplicating the same carried K alone cannot satisfy this growth control.
#[test]
fn distinct_captured_success_witnesses_do_not_copy_every_suffix() {
    linear(
        "ambient success",
        work(ambient(256, true)),
        work(ambient(1024, true)),
    );
}

#[test]
fn distinct_captured_rejection_witnesses_do_not_copy_every_suffix() {
    linear(
        "ambient rejection",
        work(ambient(256, false)),
        work(ambient(1024, false)),
    );
}

fn cyclic_fanout(count: usize) -> Work {
    let mut source = String::from(
        "module Loop[value N:Integer];\nspecialize[value K:Integer] module Loop[K] requires supports(Loop[K]) {}\nmodule Parent[value N:Integer] {}\n",
    );
    for index in 0..count {
        source.push_str(&format!(
            "specialize[value K:Integer] module Parent[K] requires supports(Loop[K + {index} - {index}]) {{}}\n"
        ));
    }
    source.push_str("module Test {public alias Cold = Parent[1]; public alias Warm = Parent[1]}");
    let mut result = Vec::new();
    program(&source, |session, scope| {
        let initial = measured(session);
        assert_eq!(
            resolve(session, scope, "Cold").unwrap_err().code,
            "E_ALIAS_CYCLE"
        );
        let cold = measured(session);
        for (name, expected) in [
            ("runs", 1),
            ("plans", 2),
            ("records", 2),
            ("supports", count as u64 + 1),
            ("child requests", count as u64 + 1),
            ("stalls", 1),
            ("context limits", 0),
            ("ordering pairs", 0),
        ] {
            assert_eq!(
                amount(&cold, name) - amount(&initial, name),
                expected,
                "{name}"
            );
        }
        assert!(amount(&cold, "stall scans") > amount(&initial, "stall scans"));
        for name in ["Warm", "Cold"] {
            assert_eq!(
                resolve(session, scope, name).unwrap_err().code,
                "E_ALIAS_CYCLE"
            );
        }
        let warm = measured(session);
        for name in [
            "runs",
            "tasks",
            "plans",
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
            "stalls",
            "stall scans",
            "polls",
            "requests",
            "joins",
            "notifications",
            "peak",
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

/// P3-004/P3-007: N cold waiters attach to one active cyclic child. One SCC
/// resolution wakes every waiter in the same driver; this is not N warm roots.
#[test]
fn simultaneous_waiters_on_one_cyclic_child_have_linear_retirement_work() {
    linear("cyclic fanout", cyclic_fanout(256), cyclic_fanout(1024));
}
