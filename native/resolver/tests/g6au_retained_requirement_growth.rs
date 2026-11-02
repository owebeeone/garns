//! Cost acceptance for the atomic entry and fallback requirement producers.
mod support;

use garns_resolver::templates::Session;
use garns_values::Constant;
use support::{program, resolve};

/// The prefix is semantic producer work. The suffix also counts ordinary lookup
/// and storage work from the distinct source aliases used to consume each result.
const SHARED_PRODUCERS: &[usize] = &[8, 9, 14, 15, 16, 17, 19];

fn measured(session: &Session<'_>) -> Vec<(&'static str, u64)> {
    let c = &session.store.counters;
    vec![
        ("tasks", c.retained_tasks),
        ("polls", c.retained_polls),
        ("requests", c.retained_requests),
        ("join slots", c.retained_join_slots),
        ("notifications", c.retained_notifications),
        ("peak live tasks", c.retained_peak_live_tasks),
        ("stall passes", c.retained_stall_passes),
        ("stall graph visits", c.retained_stall_graph_visits),
        ("entry requirements", c.retained_entry_requirements),
        ("fallback requirements", c.retained_fallback_requirements),
        ("retained markers", c.retained_markers),
        ("retained bindings", c.retained_bindings),
        ("recipe abstractions", c.recipe_abstractions),
        ("recipe instantiations", c.recipe_instantiations),
        ("selection records", c.selection_records),
        ("selection candidates", c.selection_candidates),
        ("selection causes", c.selection_causes),
        ("selection paths", c.selection_paths),
        ("selection projections", c.selection_projections),
        ("ordering pairs", c.ordering_pairs),
        ("terms", c.terms),
        ("environments", c.environments),
        ("instances", c.instances),
        ("bindings", c.bindings),
        ("normalization steps", c.normalization_steps),
        ("resolver frames", c.frames),
        ("semantic environment steps", c.environment_steps.get()),
        ("causal environment steps", session.uses.environment_steps),
        ("evidence steps", session.uses.evidence_steps),
        ("causal value nodes", c.causal_value_nodes),
        ("validity nodes", c.validity_nodes),
    ]
}

fn work(count: usize) -> Vec<(&'static str, u64)> {
    let mut source = String::from(
        "module Need[value N:Integer] requires all evaluate(N >= 0) requires evaluate(N >= 0) {
            public alias Value = N
         }
         module Test {\n",
    );
    for index in 0..count {
        source.push_str(&format!(
            "public alias Cold{index} = Need[{index}].Value\npublic alias Warm{index} = Need[{index}].Value\n"
        ));
    }
    source.push('}');
    let mut result = Vec::new();
    program(&source, |session, scope| {
        let initial = measured(session);
        for index in 0..count {
            let value = resolve(session, scope, &format!("Cold{index}")).unwrap();
            assert_eq!(
                session.constant_value(value),
                Some(&Constant::integer(index))
            );
        }
        let cold = measured(session);
        assert_eq!(cold[8].1 - initial[8].1, count as u64);
        assert_eq!(cold[9].1 - initial[9].1, count as u64);
        assert_eq!(cold[14].1 - initial[14].1, count as u64);
        for index in [0, 1, 2, 3, 4, 5, 10, 12] {
            assert!(
                cold[index].1 > initial[index].1,
                "{} was not exercised",
                cold[index].0
            );
        }
        assert_eq!(cold[6].1, 0, "acyclic requirements needed a stall pass");
        assert_eq!(cold[7].1, 0, "acyclic requirements scanned a stalled graph");
        // Distinct syntax sites must share the same semantic instances. Reverse
        // order also prevents this check depending on the cold traversal order.
        for prefix in ["Warm", "Cold"] {
            for index in (0..count).rev() {
                let value = resolve(session, scope, &format!("{prefix}{index}")).unwrap();
                assert_eq!(
                    session.constant_value(value),
                    Some(&Constant::integer(index))
                );
            }
            let consumed = measured(session);
            for &index in SHARED_PRODUCERS {
                assert_eq!(
                    consumed[index], cold[index],
                    "a caller reran a shared producer"
                );
            }
        }
        result = measured(session)
            .into_iter()
            .zip(initial)
            .map(|((name, after), (_, before))| (name, after - before))
            .collect();
    });
    result
}

/// P3-004/P3-005/P3-007: four times as many distinct primary instances must keep
/// producer, recipe and storage work within the existing 4.5x growth boundary.
#[test]
fn distinct_primary_requirements_scale_and_warm_aliases_do_no_semantic_work() {
    let small = work(256);
    let large = work(1024);
    for ((name, a), (large_name, b)) in small.into_iter().zip(large) {
        assert_eq!(name, large_name);
        eprintln!("256/1024 primary instances: {name} = {a}/{b}");
        assert!(b * 10 <= a * 45, "{name}: {a} -> {b} exceeds 4.5x");
    }
}
