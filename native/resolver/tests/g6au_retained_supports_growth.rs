//! Production growth for one-edge parent/support-child selection, excluding
//! viable-candidate ranking and primary-argument default formation.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

fn measured(session: &Session<'_>) -> Vec<(&'static str, u64)> {
    let c = &session.store.counters;
    vec![
        ("runs", c.retained_runs),
        ("tasks", c.retained_tasks),
        ("plans", c.retained_plan_entries),
        ("plan lookups", c.retained_plan_lookups),
        ("child requests", c.retained_child_requests),
        ("supports", c.retained_supports),
        ("support formation slots", c.support_formation_slots),
        ("support rebase slots", c.support_rebase_slots),
        ("set node visits", c.retained_set_node_visits),
        ("set nodes", c.retained_set_nodes),
        ("set unions", c.retained_set_unions),
        ("set lookups", c.retained_set_lookups),
        ("set iterations", c.retained_set_iterations),
        ("set conversions", c.retained_set_conversions),
        ("support interface visits", c.support_interface_visits),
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
        ("paths", c.selection_paths),
        ("projections", c.selection_projections),
        ("ordering pairs", c.ordering_pairs),
        ("preflight requests", c.retained_preflight_requests),
        ("preflight headers", c.retained_preflight_headers),
        ("preflight nodes", c.retained_preflight_nodes.get()),
        ("terms", c.terms),
        ("environments", c.environments),
        ("bindings", c.bindings),
        ("frames", c.frames),
        ("semantic environment steps", c.environment_steps.get()),
        ("causal environment steps", session.uses.environment_steps),
        ("evidence steps", session.uses.evidence_steps),
        ("causal value nodes", c.causal_value_nodes),
        ("validity nodes", c.validity_nodes),
    ]
}

fn amount(work: &[(&str, u64)], name: &str) -> u64 {
    work.iter().find(|item| item.0 == name).unwrap().1
}

fn work(count: usize, one_root: bool) -> Vec<(&'static str, u64)> {
    let defaults = (0..count)
        .map(|index| {
            let previous = if index == 0 {
                "X".to_owned()
            } else {
                format!("D{}", index - 1)
            };
            format!("value D{index}:Integer = {previous} + 1")
        })
        .collect::<Vec<_>>()
        .join(", ");
    let mut source = format!(
        "module Child[value N:Integer];
         specialize[value X:Integer, {defaults}] module Child[X] requires evaluate(X > 0) {{}}
         module Parent[value N:Integer] {{public alias Result = Integer}}\n"
    );
    if one_root {
        // Token-distinct guards avoid duplicate registration. All compute Child[0]
        // from the supplied K, reject softly, and leave no viable ranking work.
        for index in 0..count {
            source.push_str(&format!("specialize[value K:Integer] module Parent[K] requires supports(Child[K + {index} - {index}]) {{}}\n"));
        }
        source.push_str("module Test {public alias Cold = Parent[0].Result; public alias Warm = Parent[0].Result; public alias Expected = Integer}");
    } else {
        source.push_str("specialize[value K:Integer] module Parent[K] requires supports(Child[0]) {}\nmodule Test {public alias ChildFirst = Child[0]\n");
        for index in 0..count {
            source.push_str(&format!("public alias Cold{index} = Parent[{index}].Result\npublic alias Warm{index} = Parent[{index}].Result\n"));
        }
        source.push('}');
    }
    let mut result = Vec::new();
    program(&source, |session, scope| {
        let initial = measured(session);
        if one_root {
            let expected = resolve(session, scope, "Expected").unwrap();
            assert_eq!(resolve(session, scope, "Cold").unwrap(), expected);
        } else {
            assert_eq!(
                resolve(session, scope, "ChildFirst").unwrap_err().code,
                "E_NO_SPECIALIZATION"
            );
            for index in 0..count {
                assert_eq!(
                    resolve(session, scope, &format!("Cold{index}"))
                        .unwrap_err()
                        .code,
                    "E_NO_SPECIALIZATION"
                );
            }
        }
        let cold = measured(session);
        assert_eq!(
            amount(&cold, "defaults") - amount(&initial, "defaults"),
            count as u64
        );
        assert_eq!(
            amount(&cold, "supports") - amount(&initial, "supports"),
            count as u64
        );
        assert_eq!(
            amount(&cold, "child requests") - amount(&initial, "child requests"),
            count as u64
        );
        assert_eq!(
            amount(&cold, "runs") - amount(&initial, "runs"),
            if one_root { 1 } else { count as u64 + 1 }
        );
        assert_eq!(
            amount(&cold, "records") - amount(&initial, "records"),
            if one_root { 2 } else { count as u64 + 1 }
        );
        assert_eq!(amount(&cold, "ordering pairs"), 0);
        assert_eq!(amount(&cold, "stalls"), 0);
        assert_eq!(amount(&cold, "stall scans"), 0);
        if one_root {
            resolve(session, scope, "Warm").unwrap();
            resolve(session, scope, "Cold").unwrap();
        } else {
            for index in (0..count).rev() {
                assert_eq!(
                    resolve(session, scope, &format!("Warm{index}"))
                        .unwrap_err()
                        .code,
                    "E_NO_SPECIALIZATION"
                );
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

/// P3-004/P3-005/P3-007: N parent requests plus N child candidate defaults is
/// O(N) authored input. The shared child forms those defaults once, not N times.
#[test]
fn shared_child_work_scales_for_one_root_and_sequential_precompleted_consumers() {
    for one_root in [true, false] {
        let small = work(256, one_root);
        let large = work(1024, one_root);
        for ((name, a), (large_name, b)) in small.into_iter().zip(large) {
            assert_eq!(name, large_name);
            eprintln!("one_root={one_root}, 256/1024: {name} = {a}/{b}");
            assert!(
                b * 10 <= a * 45,
                "one_root={one_root}, {name}: {a} -> {b} exceeds 4.5x"
            );
        }
    }
}

fn positive_work(count: usize) -> Vec<(&'static str, u64)> {
    let mut source = String::from("module Child[value X:Integer] {}\n");
    for index in 1..=count {
        source.push_str(&format!(
            "specialize[value X:Integer] module Child[X] requires evaluate(X > {index}) {{}}\n"
        ));
    }
    source.push_str("module Parent[value N:Integer] {public alias Result = Integer}\nspecialize[value K:Integer] module Parent[K] requires supports(Child[0]) {public alias Result = Text}\nmodule Test {public alias Expected = Text\n");
    for index in 0..count {
        source.push_str(&format!("public alias Cold{index} = Parent[{index}].Result\npublic alias Warm{index} = Parent[{index}].Result\n"));
    }
    source.push('}');
    let mut result = Vec::new();
    program(&source, |session, scope| {
        let initial = measured(session);
        let expected = resolve(session, scope, "Expected").unwrap();
        for index in 0..count {
            assert_eq!(
                resolve(session, scope, &format!("Cold{index}")).unwrap(),
                expected
            );
        }
        let cold = measured(session);
        for (name, expected) in [
            ("runs", count as u64),
            ("plans", count as u64 + 1),
            ("supports", count as u64),
            ("child requests", count as u64),
            ("support formation slots", count as u64),
            ("support interface visits", count as u64 + 2),
            ("child publication rows", count as u64),
            // I4 checks six facets of the one child formal per consumer,
            // rebasing the aggregate set without flattening it.
            ("support rebase slots", count as u64 * 6),
            ("instantiations", 0),
            ("projections", 0),
            ("records", count as u64 + 1),
            ("ordering pairs", 0),
        ] {
            assert_eq!(
                amount(&cold, name) - amount(&initial, name),
                expected,
                "{name}"
            );
        }
        assert!(amount(&cold, "set node visits") > amount(&initial, "set node visits"));
        for index in (0..count).rev() {
            assert_eq!(
                resolve(session, scope, &format!("Warm{index}")).unwrap(),
                expected
            );
        }
        let warm = measured(session);
        for name in [
            "runs",
            "tasks",
            "plans",
            "supports",
            "child requests",
            "defaults",
            "guards",
            "records",
            "support interface visits",
            "child publication rows",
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

/// P3-004/P3-005: a successful child's N rejection records are aggregated once,
/// not scanned or copied again by each of N parent support consumers.
#[test]
fn successful_child_interface_proof_is_aggregated_once_for_many_parents() {
    let small = positive_work(256);
    let large = positive_work(1024);
    for ((name, a), (large_name, b)) in small.into_iter().zip(large) {
        assert_eq!(name, large_name);
        eprintln!("positive child, 256/1024: {name} = {a}/{b}");
        assert!(
            b * 10 <= a * 45,
            "positive child {name}: {a} -> {b} exceeds 4.5x"
        );
    }
}
