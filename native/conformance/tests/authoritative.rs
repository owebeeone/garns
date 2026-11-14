//! The authoritative cases (plan §3.6) and the ledger (§3.5). The oracle run needs
//! `GARNS_ORACLE_REPLAY` (see the Phase 0 record).

use garns_cases::compare::Mismatch;
use garns_cases::{Case, CaseStatus, Provenance};
use garns_conformance::ledger::{self, Class};
use garns_conformance::oracle::Replay;
use garns_conformance::{Failure, authoring, check_parallel, load_dir};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const HERE: &str = env!("CARGO_MANIFEST_DIR");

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
    let Some(oracle) = Replay::oracle() else {
        println!("skipped: set GARNS_ORACLE_REPLAY to run the authoritative cases against the oracle");
        return;
    };
    let cases = cases();
    let checked = check_parallel(&cases, || Replay { binary: oracle.binary.clone() });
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
    println!("{} cases, {} failed; rows {}/{} pass; probes {passed}/{} pass", cases.len(), failed.len(), rows.0, rows.1, probes.len());
    let (entries, findings) = ledger_file();
    let mut explained: BTreeSet<String> = findings.into_iter().collect();
    explained.extend(entries.iter().filter(|e| e.class == Class::OracleWrong).map(|e| e.case.clone()));
    assert_eq!(failed, explained, "every failing case has an oracle-wrong entry or a finding, and nothing else does");
}

#[test]
fn the_ledger_requires_the_evidence_of_each_class() {
    for (rule, decided) in [("D-25", true), ("D-30", false), ("DR-13", true), ("DR-14", false), ("contract line 7", true),
        ("contract T-L105", true), ("owner ruling 2026-11-15", true), ("R20", false), ("plan §2.8 limits", false)] {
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
