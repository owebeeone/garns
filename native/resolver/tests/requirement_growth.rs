//! Cold and warm values for entry and fallback requirements.
mod support;

use garns_values::Constant;
use support::{program, resolve};

fn check(count: usize) {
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
    program(&source, |session, scope| {
        let initial = session.metrics().1;
        for index in 0..count {
            let value = resolve(session, scope, &format!("Cold{index}")).unwrap();
            assert_eq!(
                session.constant_value(value),
                Some(&Constant::integer(index))
            );
        }
        let (store, cold, _) = session.metrics();
        assert!(cold.unique_tasks > initial.unique_tasks);
        assert!(cold.polls > initial.polls);
        assert!(cold.requests > initial.requests);
        assert!(cold.join_slot_updates > initial.join_slot_updates);
        assert!(cold.notifications > initial.notifications);
        assert!(cold.peak_live_tasks > initial.peak_live_tasks);
        assert_eq!(cold.stall_passes, 0);
        assert_eq!(cold.stall_graph_visits, 0);

        // Distinct syntax sites must share the same semantic instances. Reverse
        // order also prevents this check depending on the cold traversal order.
        for prefix in ["Warm", "Cold"] {
            let before = session.metrics().1;
            for index in (0..count).rev() {
                let value = resolve(session, scope, &format!("{prefix}{index}")).unwrap();
                assert_eq!(
                    session.constant_value(value),
                    Some(&Constant::integer(index))
                );
            }
            let (consumed, after, _) = session.metrics();
            assert_eq!(consumed.work.ordering_pairs, store.work.ordering_pairs);
            assert_eq!(after.stall_passes, 0);
            assert_eq!(after.stall_graph_visits, 0);
            // Only the second pass over Cold revisits the exact same sites.
            if prefix == "Cold" {
                assert_eq!(after.unique_tasks, before.unique_tasks);
                assert_eq!(after.polls, before.polls);
                assert_eq!(after.requests, before.requests);
            }
        }
    });
}

/// P3-004/P3-005/P3-007. Conformance measures `requirement/work` at 256 and 1024.
#[test]
fn distinct_primary_requirements_scale_and_warm_aliases_do_no_semantic_work() {
    for count in [256, 1024] {
        check(count);
    }
}
