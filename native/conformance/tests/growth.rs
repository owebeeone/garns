//! The growth generators and the growth bound (plan §3.7). Two checks need outside
//! inputs and skip without them (see the Phase 0 record): `GARNS_GROWTH_CAPTURE`, a
//! directory of captured sessions (step 0.3's staging capture), and
//! `GARNS_ORACLE_REPLAY`, the oracle's replay binary. The oracle check fails instead
//! under `GARNS_REQUIRE_ORACLE=1`.

use garns_cases::*;
use garns_conformance::growth::{Generator, Metered, Metrics, Source, check, excess, generators, limit, outcome, parse_sources};
use garns_conformance::oracle::{Replay, oracle_inputs};
use garns_conformance::parallel;
use std::collections::BTreeMap;
use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn registry() -> (Vec<Generator>, BTreeMap<String, Source>, Vec<(String, String, String)>) {
    let (sources, dropped) = parse_sources(&read("cases/growth-generators.txt")).unwrap();
    (generators(), sources, dropped)
}

/// Every generator with its source, both sizes, in registration order.
fn all_cases() -> Vec<(String, Case)> {
    let (generators, sources, _) = registry();
    let mut out = Vec::new();
    for g in &generators {
        for large in [false, true] {
            out.push((format!("{} at {}", g.name, if large { 4 * g.n } else { g.n }), g.case(&sources[&g.name], large).unwrap()));
        }
    }
    out
}

#[test]
fn every_growth_test_has_generators_or_a_drop() {
    let (generators, sources, dropped) = registry();
    let names: Vec<&String> = generators.iter().map(|g| &g.name).collect();
    let data: Vec<String> = read("cases/growth-generators.txt").lines().filter_map(|l| l.split(' ').next().filter(|w| !w.starts_with('#') && *w != "drop").map(str::to_owned)).collect();
    assert_eq!(names, data.iter().collect::<Vec<_>>(), "generators and data lines, in order");
    let mut covered = std::collections::BTreeSet::new();
    let mut sessions = std::collections::BTreeSet::new();
    for source in sources.values() {
        covered.insert((source.file.clone(), source.test.clone()));
        for s in source.sessions {
            assert!(sessions.insert((source.file.clone(), source.test.clone(), s)), "session {s} of {} twice", source.test);
        }
    }
    for (file, test, reason) in &dropped {
        assert!(covered.insert((file.clone(), test.clone())), "{test} both generated and dropped");
        assert!(reason.contains("Db::metrics()"), "{test}: the reason names the metric interface");
    }
    let listed: std::collections::BTreeSet<_> = read("cases/growth-tests.txt")
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| l.split_once(' ').map(|(f, t)| (f.to_owned(), t.to_owned())).unwrap())
        .collect();
    assert_eq!(covered, listed, "the growth tests of step 0.3");
    let cases = all_cases();
    assert!(cases.iter().all(|(_, c)| !c.script.is_empty()));
    println!("{} generators, {} cases, {} tests dropped", generators.len(), cases.len(), dropped.len());
}

fn metrics(pairs: &[(&str, u64)]) -> Metrics {
    pairs.iter().map(|&(n, v)| (n.to_owned(), v)).collect()
}

#[test]
fn the_bound_and_its_exceptions() {
    assert_eq!((limit("work.matcher_steps"), limit("pack.node_visits"), limit("work.ordering_pairs")), ((9, 2), (8, 1), (81, 4)));
    let small = metrics(&[("a.linear", 100), ("a.zero", 0), ("pack.node_visits", 100), ("work.ordering_pairs", 2016)]);
    let large = metrics(&[("a.linear", 450), ("a.zero", 4), ("pack.node_visits", 800), ("work.ordering_pairs", 32640), ("a.new", 5)]);
    assert_eq!(excess(&small, &large), vec!["a.new: 0 -> 5".to_owned()], "64 to 256 ordered pairs is quadratic and allowed");
    let over = metrics(&[("a.linear", 451), ("a.zero", 5), ("pack.node_visits", 801), ("work.ordering_pairs", 40825)]);
    assert_eq!(excess(&small, &over).len(), 4);
}

/// A synthetic engine: `n` is the number of aliases in the document, every query
/// answers a term (or an error when `wrong`), and the metrics are `work(n)`.
struct Synthetic {
    work: fn(u64) -> Vec<(&'static str, u64)>,
    wrong: bool,
}

impl Metered for Synthetic {
    fn measure(&mut self, case: &Case) -> Result<(Vec<Observed>, Metrics), String> {
        let n = case.documents[0].1.matches("alias").count() as u64;
        let result = if self.wrong {
            let d = DiagnosticView { code: "E_SYNTHETIC".into(), file: String::new(), line: 1, column: 1, related: Vec::new(), message: String::new() };
            Rendered::Error(d)
        } else {
            Rendered::Term(String::new())
        };
        let observed = Observed { result, class: 0, equivalent_to: Vec::new(), dependent: false };
        Ok((case.expected().iter().map(|_| observed.clone()).collect(), metrics(&(self.work)(n))))
    }
}

fn synthetic(n: usize) -> Case {
    let text = format!("module Test {{ {} }}", (0..n).map(|i| format!("public alias A{i} = Integer;")).collect::<String>());
    let query = QueryRef { file: "/p/main.garns".into(), line: 1, column: 33, alias: Some("A0".into()) };
    let expected = Observed { result: Rendered::Stated("ok".into()), class: 0, equivalent_to: Vec::new(), dependent: false };
    Case {
        documents: vec![("/p/main.garns".into(), text)],
        session: SessionParams { max_depth: 4096, verify_deferred_composition: false },
        script: vec![Step::Query { query, environment: None, expected }],
        order: OrderClass::Unclassified,
        provenance: Provenance::Authored,
        rule: None,
        status: CaseStatus::Captured,
        complete: true,
    }
}

#[test]
fn the_check_applies_the_bound_after_both_outcomes() {
    let cases = [synthetic(64), synthetic(256)];
    let linear = |n| vec![("work.steps", 3 * n + 5), ("pack.node_visits", 7 * n), ("work.ordering_pairs", n * (n - 1) / 2)];
    assert_eq!(check(&mut Synthetic { work: linear, wrong: false }, &cases), Vec::<String>::new());
    let quadratic = |n| vec![("work.steps", 3 * n + 5), ("work.projection_steps", n * n)];
    assert_eq!(check(&mut Synthetic { work: quadratic, wrong: false }, &cases), vec!["work.projection_steps: 4096 -> 65536".to_owned()]);
    let failed = check(&mut Synthetic { work: quadratic, wrong: true }, &cases);
    assert_eq!(failed.len(), 2, "a wrong outcome at each size, and no bound: {failed:?}");
    assert!(failed.iter().all(|f| f.contains("outcome")));
}

/// Each generated case equals its captured session in documents, session parameters
/// and query sites, and its stated outcomes hold for the captured observations.
#[test]
fn generators_reproduce_their_captured_sessions() {
    let Some(dir) = std::env::var_os("GARNS_GROWTH_CAPTURE") else {
        println!("skipped: GARNS_GROWTH_CAPTURE is not set");
        return;
    };
    let mut failures = Vec::new();
    for (name, case) in all_cases() {
        let Provenance::Test { file, name: test, session } = &case.provenance else { panic!("{name}: provenance") };
        let stem = file.trim_start_matches("tests/").trim_end_matches(".rs");
        let path = Path::new(&dir).join(format!("{stem}__{test}__{session}.json"));
        let captured = json::parse_case(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let sites = |c: &Case| c.script.iter().map(|s| if let Step::Query { query, .. } = s { Some(query.clone()) } else { None }).collect::<Vec<_>>();
        let held = case.expected().iter().zip(captured.expected()).all(|(e, o)| matches!(&e.result, Rendered::Stated(t) if compare::stated(t, &o)));
        if case.documents != captured.documents || case.session != captured.session || sites(&case) != sites(&captured) || !held {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "{} differ: {failures:?}", failures.len());
}

/// The generated cases: 102 generators at two sizes.
const GENERATED: usize = 204;

#[test]
fn generated_cases_have_their_outcomes_against_the_oracle() {
    let Some([oracle]) = oracle_inputs("generated_cases_have_their_outcomes_against_the_oracle", ["GARNS_ORACLE_REPLAY"]) else {
        return;
    };
    let cases = all_cases();
    assert_eq!(cases.len(), GENERATED, "the committed generators");
    let results = parallel(&cases, || Replay { binary: oracle.clone().into() }, |engine, case| outcome(engine, case));
    let failed: Vec<_> = cases.iter().zip(&results).filter(|(_, r)| !matches!(r, Ok(m) if m.is_empty())).map(|((n, _), r)| format!("{n}: {r:?}")).collect();
    println!("{} generated cases against the oracle, {} failed", cases.len(), failed.len());
    assert!(failed.is_empty(), "{failed:#?}");
}
