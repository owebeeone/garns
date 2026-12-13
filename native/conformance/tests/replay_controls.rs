//! The new adapter can reconstruct a captured context even before the
//! creation query that first produced it in the recorded session.
use garns_cases::{
    Step,
    order::{ORDERS, Passes, check},
};
use garns_conformance::{Engine, load_dir, slice::Slice};
use std::path::Path;

#[test]
fn application_sessions_replay_in_every_order() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/captured/application_graph");
    let cases = load_dir(&dir).unwrap();
    assert!(!cases.is_empty());
    for (file, case) in cases {
        for order in ORDERS {
            let run = Slice.run(&case, order).unwrap();
            let differences = check(&case.expected(), order, &run, Passes::ALL);
            assert!(differences.is_empty(), "{file:?} {order:?} {differences:?}");
        }
    }
}

#[test]
fn reject_apply_with_a_future_receiver() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/captured/application_graph");
    let case = load_dir(&dir)
        .unwrap()
        .into_iter()
        .find_map(|(_, mut case)| {
            case.script.iter_mut().find_map(|step| {
                let Step::Apply { receiver, .. } = step else { return None };
                *receiver = usize::MAX;
                Some(())
            })?;
            Some(case)
        })
        .unwrap();
    for order in ORDERS {
        let failure = Slice.run(&case, order).unwrap_err();
        assert!(failure.contains("missing receiver"));
    }
}
