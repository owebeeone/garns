//! The authoritative cases (plan §3.6) and the ledger (§3.5). The oracle run needs
//! `GARNS_ORACLE_REPLAY` (see the Phase 0 record), and fails without it under
//! `GARNS_REQUIRE_ORACLE=1`.

use garns_cases::compare::{Mismatch, Mode, compare};
use garns_cases::{Case, CaseStatus, Observed, Provenance, Rendered};
use garns_conformance::ledger::{self, Class};
use garns_conformance::oracle::{Replay, oracle_inputs};
use garns_conformance::{Failure, authoring, check_parallel, load_dir};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const HERE: &str = env!("CARGO_MANIFEST_DIR");
/// The committed authoritative cases.
const AUTHORITATIVE: usize = 166;

/// Every authoritative case, keyed by its path relative to `cases/`.
fn cases() -> Vec<(String, Case)> {
    let cases = Path::new(HERE).join("cases");
    let loaded = load_dir(&cases.join("authoritative")).unwrap();
    loaded.into_iter().map(|(p, c)| (p.strip_prefix(&cases).unwrap().to_string_lossy().into_owned(), c)).collect()
}

fn ledger_file() -> (Vec<ledger::Entry>, Vec<String>) {
    let text = std::fs::read_to_string(Path::new(HERE).join("ledger.json")).unwrap();
    let findings: serde_json::Value = serde_json::from_str(&text).unwrap();
    let findings = findings["findings"].as_array().unwrap().iter().map(|f| f["case"].as_str().unwrap().to_owned());
    (ledger::parse(&text).unwrap(), findings.collect())
}

#[test]
fn authoritative_cases_match_their_specs_and_the_ledger_checks() {
    let cases = cases();
    let mut built = Vec::new();
    for spec in ["rows", "probes", "derivations", "cycles_limits"] {
        let text = std::fs::read_to_string(Path::new(HERE).join(format!("authoring/{spec}.json"))).unwrap();
        let spec: serde_json::Value = serde_json::from_str(&text).unwrap();
        for (name, case) in authoring::build(&spec, &Path::new(HERE).join("..")).unwrap() {
            built.push((format!("authoritative/{}/{name}.json", spec["group"].as_str().unwrap()), case));
        }
    }
    built.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(built, cases, "regenerate with author_cases");
    assert!(cases.iter().all(|(_, c)| c.status == CaseStatus::Authoritative && c.rule.is_some()));
    let (entries, findings) = ledger_file();
    assert_eq!(ledger::check(&entries, &cases), Vec::<String>::new());
    let rule = |path: &String| cases.iter().find(|(p, _)| p == path).and_then(|(_, c)| c.rule.clone()).unwrap().0;
    assert!(findings.iter().all(|f| !ledger::decided(&rule(f))), "a finding cites no decided rule");
}

/// The cases of spec entries marked `basis: "oracle (§0 default)"`: their expectations
/// come from the oracle, so status reports count them apart from independent evidence
/// (Safety P3-2).
fn oracle_based() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for spec in ["rows", "probes", "derivations", "cycles_limits"] {
        let spec: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(Path::new(HERE).join(format!("authoring/{spec}.json"))).unwrap()).unwrap();
        let group = spec["group"].as_str().unwrap();
        for entry in spec["cases"].as_array().unwrap().iter().filter(|e| e.get("basis").is_some()) {
            assert_eq!(entry["basis"].as_str(), Some("oracle (§0 default)"), "the one basis marker");
            let name = entry["name"].as_str().unwrap();
            let matching = cases().into_iter().map(|(p, _)| p).filter(|p| {
                p.strip_prefix(&format!("authoritative/{group}/{name}")).is_some_and(|rest| rest == ".json" || rest.starts_with("__"))
            });
            out.extend(matching);
        }
    }
    out
}

#[test]
fn the_limit_case_is_marked_oracle_based() {
    assert_eq!(oracle_based(), BTreeSet::from(["authoritative/cycles_limits/completed_outcome_is_free.json".to_owned()]));
}

fn failing_positions(failures: &[Failure]) -> BTreeSet<usize> {
    let mut out = BTreeSet::new();
    for failure in failures {
        if let Failure::Mismatch { mismatches, .. } = failure {
            for m in mismatches {
                if let Mismatch::Result(i) | Mismatch::Dependent(i) = m {
                    out.insert(*i);
                }
            }
        }
    }
    out
}

#[test]
fn authoritative_cases_against_the_oracle() {
    let Some([oracle]) = oracle_inputs("authoritative_cases_against_the_oracle", ["GARNS_ORACLE_REPLAY"]) else {
        return;
    };
    let cases = cases();
    assert_eq!(cases.len(), AUTHORITATIVE, "the committed authoritative cases");
    let checked = check_parallel(&cases, || Replay { binary: oracle.clone().into() });
    let (mut rows, mut probes) = ((0, 0), BTreeMap::new());
    let mut failed = BTreeSet::new();
    for ((path, case), failures) in cases.iter().zip(&checked) {
        if !failures.is_empty() {
            failed.insert(path.clone());
            println!("FAILED {path} ({}): {failures:?}", case.rule.as_ref().unwrap().0);
        }
        if path.starts_with("authoritative/rows/") {
            rows.0 += case.expected().len() - failing_positions(failures).len();
            rows.1 += case.expected().len();
        }
        if let (true, Provenance::Test { name, .. }) = (path.starts_with("authoritative/probes/"), &case.provenance) {
            *probes.entry(name.clone()).or_insert(true) &= failures.is_empty();
        }
    }
    let passed = probes.values().filter(|&&p| p).count();
    let based = oracle_based();
    let independent = cases.len() - cases.iter().filter(|(p, _)| based.contains(p)).count();
    let (entries, findings) = ledger_file();
    let gate = ledger::blocking(&entries, |_| true).len();
    println!(
        "{} cases ({independent} independent evidence, {} oracle-based under §0), {} failed; rows {}/{} pass; probes {passed}/{} pass; ledger gate: {gate} open or proposed",
        cases.len(),
        cases.len() - independent,
        failed.len(),
        rows.0,
        rows.1,
        probes.len()
    );
    let mut explained: BTreeSet<String> = findings.into_iter().collect();
    explained.extend(entries.iter().filter(|e| e.class == Class::OracleWrong).map(|e| e.case.clone()));
    assert_eq!(failed, explained, "every failing case has an oracle-wrong entry or a finding, and nothing else does");
}

#[test]
fn the_ledger_requires_the_evidence_of_each_class() {
    for (rule, decided) in [("D-25", true), ("D-30", false), ("DR-13", true), ("DR-14", false), ("DR-0", false), ("contract line 7", true),
        ("contract line 322", true), ("contract line 323", false), ("contract line 9999", false), ("contract line 0", false),
        ("contract T-L105", true), ("contract T-L999", false), ("owner ruling 2026-11-15", true), ("owner ruling 2026-13-01", false),
        ("owner ruling 2026-1x-01", false), ("R20", false), ("plan §2.8 limits", false)] {
        assert_eq!(ledger::decided(rule), decided, "{rule}");
    }
    let cases = cases();
    let (path, case) = cases.iter().find(|(_, c)| c.rule.as_ref().is_some_and(|r| r.0 == "DR-7")).unwrap();
    let entry = |class: &str, state: &str, rule: &str, extra: &str| {
        format!(r#"{{"format": 1, "entries": [{{"id": "X", "class": "{class}", "state": "{state}", "case": "{path}", "rule": "{rule}", "evidence": "e", "filed_by": "f"{extra}}}]}}"#)
    };
    let problems = |text: String| ledger::check(&ledger::parse(&text).unwrap(), &cases).len();
    assert_eq!(problems(entry("oracle_wrong", "proposed", &case.rule.as_ref().unwrap().0, "")), 0);
    assert_eq!(problems(entry("oracle_wrong", "proposed", "R20", "")), 2, "undecided rule, and not the case's rule");
    assert_eq!(problems(entry("oracle_wrong", "closed", "DR-7", "")), 1, "closed without a closer");
    assert_eq!(problems(entry("intended_change", "open", "", "")), 1, "no owner decision");
    assert_eq!(problems(entry("representation_only", "open", "", r#", "normalisation": "message""#)), 0);
    assert_eq!(problems(entry("representation_only", "open", "", r#", "normalisation": "anything""#)), 1);
    let blocking = ledger::parse(&entry("defect", "open", "", "")).unwrap();
    assert_eq!(ledger::blocking(&blocking, |c| c == path).len(), 1);
    assert!(ledger::blocking(&blocking, |_| false).is_empty());
}

/// Safety P3-1: the small shared-constructor case keeps the source test's outcome. `A`
/// is `Integer` (the candidate is rejected softly); a run that selects the candidate,
/// `Text`, fails it.
#[test]
fn the_small_shared_constructor_case_rejects_the_candidate() {
    let cases = cases();
    let (_, case) = cases.iter().find(|(p, _)| p == "authoritative/derivations/shared_constructor_small.json").unwrap();
    let builtin = |name: &str| {
        let term = format!(r#"Nominal(symbol=Sym(path="{name}",kind=builtin_type,at=builtin),category=type)"#);
        Observed { result: Rendered::Term(term), class: 0, equivalent_to: Vec::new(), dependent: false }
    };
    let expected = case.expected();
    assert_eq!(compare(&expected, &[builtin("Integer"), builtin("Integer")], Mode::Full), Vec::new());
    assert_eq!(compare(&expected, &[builtin("Text"), builtin("Integer")], Mode::Full), vec![Mismatch::Result(0)]);
}
