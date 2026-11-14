//! The order-mode driver, the loader and the subprocess adapter, over the fake engine.
//! The oracle check at the end needs `GARNS_ORACLE_REPLAY` (see the Phase 0 record).

use garns_cases::order::{ORDERS, Order, classify};
use garns_cases::*;
use garns_conformance::oracle::Replay;
use garns_conformance::{Engine, Failure, check_case, check_parallel, fake::Fake, load_dir};

fn query(alias: &str) -> Step {
    let query = QueryRef { file: "/p/main.garns".to_owned(), line: 1, column: 1, alias: Some(alias.to_owned()) };
    let expected = Observed { result: Rendered::Term(String::new()), class: 0, equivalent_to: Vec::new(), dependent: false };
    Step::Query { query, environment: None, expected }
}

/// A case whose expectations are the fake engine's recorded-order cold run, classified
/// by the shared rule, as the capture and replay will produce them.
fn captured(engine: &mut dyn Engine, aliases: &[&str]) -> Case {
    let mut case = Case {
        documents: Vec::new(),
        session: SessionParams { max_depth: 64, verify_deferred_composition: false },
        script: aliases.iter().map(|a| query(a)).collect(),
        order: OrderClass::Unclassified,
        provenance: Provenance::Authored,
        rule: Some(RuleId("R1".to_owned())),
        status: CaseStatus::Authoritative,
        complete: true,
    };
    let recorded = engine.run(&case, Order::Recorded).unwrap().cold;
    for (step, observed) in case.script.iter_mut().zip(recorded) {
        if let Step::Query { expected, .. } = step {
            *expected = observed;
        }
    }
    let runs = ORDERS.map(|order| engine.run(&case, order).unwrap());
    case.order = classify(&case.expected(), &runs);
    case
}

#[test]
fn order_classes_follow_all_three_orders() {
    assert_eq!(captured(&mut Fake, &["A", "B", "A"]).order, OrderClass::Independent);
    assert_eq!(captured(&mut Fake, &["Shallow", "Deep"]).order, OrderClass::OracleOrderDependent);
    assert_eq!(captured(&mut Fake, &["Deep", "Shallow"]).order, OrderClass::OracleOrderDependent, "warm differs");
}

#[test]
fn the_driver_checks_each_class_in_its_orders() {
    for aliases in [&["A", "B", "A"][..], &["Shallow", "Deep"], &["Deep", "Shallow"]] {
        assert_eq!(check_case(&mut Fake, &captured(&mut Fake, aliases)), Vec::new(), "{aliases:?}");
    }
    let mut forced = captured(&mut Fake, &["Shallow", "Deep"]);
    forced.order = OrderClass::Independent;
    let failures = check_case(&mut Fake, &forced);
    assert!(matches!(failures.as_slice(), [Failure::Mismatch { order: Order::Reverse, .. }, Failure::Mismatch { order: Order::OneSessionPerQuery, .. }]));
    let mut unknown = captured(&mut Fake, &["A"]);
    unknown.order = OrderClass::Unclassified;
    assert_eq!(check_case(&mut Fake, &unknown), vec![Failure::Unclassified]);
    unknown.complete = false;
    assert_eq!(check_case(&mut Fake, &unknown), vec![Failure::Incomplete]);
}

#[test]
fn cases_load_from_a_directory_tree() {
    let dir = std::env::temp_dir().join(format!("garns-cases-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("nested")).unwrap();
    let case = captured(&mut Fake, &["A", "B"]);
    std::fs::write(dir.join("nested/b.json"), json::case_to_json(&case).to_string()).unwrap();
    std::fs::write(dir.join("a.json"), json::case_to_json(&case).to_string()).unwrap();
    std::fs::write(dir.join("notes.txt"), "not a case").unwrap();
    let loaded = load_dir(&dir).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let names: Vec<_> = loaded.iter().map(|(p, _)| p.strip_prefix(&dir).unwrap().to_owned()).collect();
    assert_eq!(names, ["a.json", "nested/b.json"].map(std::path::PathBuf::from));
    assert!(loaded.iter().all(|(_, c)| *c == case));
}

#[test]
fn the_subprocess_adapter_speaks_the_replay_protocol() {
    let mut process = Replay { binary: env!("CARGO_BIN_EXE_fake_replay").into() };
    for aliases in [&["A", "B", "A"][..], &["Shallow", "Deep"]] {
        let case = captured(&mut Fake, aliases);
        assert_eq!(captured(&mut process, aliases), case);
        assert_eq!(check_case(&mut process, &case), Vec::new());
    }
}

#[test]
fn oracle_cases_reproduce() {
    let (Some(oracle), Some(dir)) = (Replay::oracle(), std::env::var_os("GARNS_CASE_DIR")) else {
        println!("skipped: set GARNS_ORACLE_REPLAY and GARNS_CASE_DIR to run the cases against the oracle");
        return;
    };
    let cases = load_dir(std::path::Path::new(&dir)).unwrap();
    let checked = check_parallel(&cases, || Replay { binary: oracle.binary.clone() });
    let failed: Vec<_> = cases.iter().zip(checked).filter(|(_, f)| !f.is_empty()).map(|((p, _), f)| (p, f)).collect();
    let count = |class| cases.iter().filter(|(_, c)| c.order == class).count();
    let (independent, dependent) = (count(OrderClass::Independent), count(OrderClass::OracleOrderDependent));
    println!("{} cases ({independent} independent, {dependent} order-dependent), {} failed", cases.len(), failed.len());
    for (path, failures) in &failed {
        println!("FAILED {}: {failures:?}", path.display());
    }
    assert!(failed.is_empty(), "{} failing cases", failed.len());
}

/// Phase 0 exit (plan §4): the replay binary and the runner classify a fixed sample of
/// cases identically. The sample is every tenth captured case in path order plus every
/// order-dependent one; each is replayed in the three orders through the runner's
/// adapter, classified again, and must keep the class step 0.3 recorded.
#[test]
fn a_fixed_sample_keeps_its_recorded_class() {
    let (Some(oracle), Some(dir)) = (Replay::oracle(), std::env::var_os("GARNS_CASE_DIR")) else {
        println!("skipped: set GARNS_ORACLE_REPLAY and GARNS_CASE_DIR to classify the sample against the oracle");
        return;
    };
    let cases = load_dir(std::path::Path::new(&dir)).unwrap();
    let sample: Vec<_> = cases
        .into_iter()
        .enumerate()
        .filter(|(i, (_, c))| i % 10 == 0 || c.order == OrderClass::OracleOrderDependent)
        .map(|(_, case)| case)
        .collect();
    let classes = garns_conformance::parallel(&sample, || Replay { binary: oracle.binary.clone() }, |engine, case| {
        let runs: Vec<_> = ORDERS.iter().map(|&order| engine.run(case, order).unwrap()).collect();
        let runs: [_; 3] = runs.try_into().unwrap();
        classify(&case.expected(), &runs)
    });
    let differ: Vec<_> = sample.iter().zip(&classes).filter(|((_, c), class)| c.order != **class).map(|((p, _), _)| p).collect();
    println!("sample of {} cases, {} classified differently", sample.len(), differ.len());
    assert!(differ.is_empty(), "classified differently: {differ:?}");
}
