//! The order-mode driver, the loader, the subprocess adapter and classification, over
//! the fake engine. The oracle checks at the end need `GARNS_ORACLE_REPLAY` and
//! `GARNS_CASE_DIR` (see the Phase 0 record), and fail without them under
//! `GARNS_REQUIRE_ORACLE=1`.

use garns_cases::order::{ORDERS, Order, Passes, Run, classify};
use garns_cases::*;
use garns_conformance::classify::{classify_case, dispositions};
use garns_conformance::oracle::{Replay, oracle_inputs};
use garns_conformance::{Engine, Failure, check_case, check_parallel, fake::Fake, load_dir};
use std::path::{Path, PathBuf};

/// The committed captured corpus: cases, `Independent`, `OracleOrderDependent`.
const COMMITTED: (usize, usize, usize) = (986, 970, 16);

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
        provenance: Provenance::Test { file: "tests/fake.rs".to_owned(), name: aliases.join("_"), session: 0 },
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

fn passes(pairs: &[(Order, bool)]) -> Passes {
    pairs.iter().fold(Passes::default(), |p, &(order, warm)| p.with(order, warm))
}

#[test]
fn order_classes_keep_the_agreeing_passes() {
    use Order::*;
    assert_eq!(captured(&mut Fake, &["A", "B", "A"]).order, OrderClass::Independent);
    let shallow_first = passes(&[(Recorded, false), (Recorded, true), (Reverse, true)]);
    assert_eq!(captured(&mut Fake, &["Shallow", "Deep"]).order, OrderClass::OracleOrderDependent { agreeing: shallow_first });
    let deep_first = passes(&[(Recorded, false), (OneSessionPerQuery, false), (OneSessionPerQuery, true)]);
    assert_eq!(captured(&mut Fake, &["Deep", "Shallow"]).order, OrderClass::OracleOrderDependent { agreeing: deep_first }, "warm differs");
}

/// The fake engine, except that a reverse run cannot place `Deep`: the replay answers
/// a replay fault there, as the oracle's replay does for a step it cannot locate.
struct Faulty;

impl Engine for Faulty {
    fn run(&mut self, case: &Case, order: Order) -> Result<Run, String> {
        let mut run = Fake.run(case, order)?;
        let deep = case.script.iter().position(|s| matches!(s, Step::Query { query, .. } if query.alias.as_deref() == Some("Deep")));
        if let (Order::Reverse, Some(at)) = (order, deep) {
            let fault = DiagnosticView { code: ["E", "_REPLAY_SITE"].concat(), file: String::new(), line: 1, column: 1, related: Vec::new(), message: String::new() };
            for pass in [&mut run.cold, &mut run.warm] {
                pass[at] = Observed { result: Rendered::Error(fault.clone()), class: 0, equivalent_to: Vec::new(), dependent: false };
            }
        }
        Ok(run)
    }
}

/// Safety P3-3: a replay fault stops classification unless a disposition names the
/// case and the fault's code, with a reason.
#[test]
fn a_replay_fault_needs_a_disposition() {
    let case = captured(&mut Fake, &["Shallow", "Deep"]);
    let none = dispositions("").unwrap();
    let error = classify_case(&mut Faulty, &case, &none).unwrap_err();
    assert!(error.contains("no disposition"), "{error}");
    let other = dispositions(&format!("tests/fake.rs Shallow_Deep 0 {} the replay cannot place it\n", ["E", "_REPLAY_ENVIRONMENT"].concat())).unwrap();
    assert!(classify_case(&mut Faulty, &case, &other).is_err(), "a disposition for another code");
    let listed = dispositions(&format!("# reason required\ntests/fake.rs Shallow_Deep 0 {} the replay cannot place it\n", ["E", "_REPLAY_SITE"].concat())).unwrap();
    let (class, faults) = classify_case(&mut Faulty, &case, &listed).unwrap();
    assert_eq!(faults.len(), 2, "reverse cold and warm");
    assert_eq!(class, OrderClass::OracleOrderDependent { agreeing: passes(&[(Order::Recorded, false), (Order::Recorded, true)]) });
    assert!(dispositions("tests/fake.rs Shallow_Deep 0 CODE\n").is_err(), "a disposition without a reason");
    assert_eq!(classify_case(&mut Fake, &case, &none).unwrap().0, case.order, "no fault, no disposition needed");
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
    forced.order = OrderClass::OracleOrderDependent { agreeing: passes(&[(Order::Recorded, false), (Order::Reverse, false)]) };
    let failures = check_case(&mut Fake, &forced);
    assert!(matches!(failures.as_slice(), [Failure::Mismatch { order: Order::Reverse, .. }]), "an agreeing pass is checked");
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

/// The cases under `GARNS_CASE_DIR`: never none, and the committed counts when it is
/// the committed corpus.
fn corpus(dir: &std::ffi::OsStr) -> Vec<(PathBuf, Case)> {
    let cases = load_dir(Path::new(dir)).unwrap();
    assert!(!cases.is_empty(), "no cases under {}", Path::new(dir).display());
    let committed = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/captured");
    if std::fs::canonicalize(dir).ok() == std::fs::canonicalize(&committed).ok() {
        assert_eq!(counts(&cases), COMMITTED, "the committed corpus (cases, independent, order-dependent)");
    }
    cases
}

fn counts(cases: &[(PathBuf, Case)]) -> (usize, usize, usize) {
    let independent = cases.iter().filter(|(_, c)| c.order == OrderClass::Independent).count();
    let dependent = cases.iter().filter(|(_, c)| matches!(c.order, OrderClass::OracleOrderDependent { .. })).count();
    (cases.len(), independent, dependent)
}

#[test]
fn oracle_cases_reproduce() {
    let Some([oracle, dir]) = oracle_inputs("oracle_cases_reproduce", ["GARNS_ORACLE_REPLAY", "GARNS_CASE_DIR"]) else {
        return;
    };
    let cases = corpus(&dir);
    let checked = check_parallel(&cases, || Replay { binary: oracle.clone().into() });
    let failed: Vec<_> = cases.iter().zip(checked).filter(|(_, f)| !f.is_empty()).map(|((p, _), f)| (p, f)).collect();
    let (_, independent, dependent) = counts(&cases);
    println!("{} cases ({independent} independent, {dependent} order-dependent), {} failed", cases.len(), failed.len());
    for (path, failures) in &failed {
        println!("FAILED {}: {failures:?}", path.display());
    }
    assert!(failed.is_empty(), "{} failing cases", failed.len());
}

/// Phase 0 exit (plan §4): the replay binary and the runner classify a fixed sample of
/// cases identically. The sample is every tenth captured case in path order plus every
/// order-dependent one; each is replayed in the three orders through the runner's
/// adapter, classified again, and must keep the class, and the agreeing passes, that
/// classification recorded.
#[test]
fn a_fixed_sample_keeps_its_recorded_class() {
    let Some([oracle, dir]) = oracle_inputs("a_fixed_sample_keeps_its_recorded_class", ["GARNS_ORACLE_REPLAY", "GARNS_CASE_DIR"]) else {
        return;
    };
    let sample: Vec<_> = corpus(&dir)
        .into_iter()
        .enumerate()
        .filter(|(i, (_, c))| i % 10 == 0 || matches!(c.order, OrderClass::OracleOrderDependent { .. }))
        .map(|(_, case)| case)
        .collect();
    let classes = garns_conformance::parallel(&sample, || Replay { binary: oracle.clone().into() }, |engine, case| {
        let runs: Vec<_> = ORDERS.iter().map(|&order| engine.run(case, order).unwrap()).collect();
        let runs: [_; 3] = runs.try_into().unwrap();
        classify(&case.expected(), &runs)
    });
    let differ: Vec<_> = sample.iter().zip(&classes).filter(|((_, c), class)| c.order != **class).map(|((p, _), _)| p).collect();
    println!("sample of {} cases, {} classified differently", sample.len(), differ.len());
    assert!(differ.is_empty(), "classified differently: {differ:?}");
}
