//! Tripwires for the Phase 0 freezes (exit remediation 1, Safety P3-4): the frozen trees
//! against their ledger records, and the probe spec against the probe file it restates.

use garns_conformance::ledger::{freezes, tree_hash};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn garns() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(garns().join(path)).unwrap()
}

/// `native/oracle` (frozen from the Phase 0 exit) and `native/cases/src` (whose every
/// change reruns the oracle checks, P3-21) hash to their latest ledger record.
#[test]
fn frozen_trees_match_their_ledger_records() {
    let records = freezes(&read("native/conformance/ledger.json")).unwrap();
    for subject in ["native/oracle", "native/cases/src"] {
        let hash = tree_hash(&garns().join(subject)).unwrap();
        let latest = records.iter().rev().find(|r| r.subject == subject).map(|r| r.hash.as_str());
        println!("{subject}: {hash}");
        assert_eq!(latest, Some(hash.as_str()), "{subject} changed: append a freeze record with its new hash and the change to ledger.json");
    }
}

/// The string literals of a Rust source slice, in order, with `\"` and `\\` unescaped.
fn literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut literal = String::new();
        while let Some(c) = chars.next() {
            match c {
                '"' => break,
                '\\' => literal.extend(chars.next()),
                _ => literal.push(c),
            }
        }
        out.push(literal);
    }
    out
}

/// The last `&[...]` argument of the call whose arguments start `call`, outside string
/// literals, or an empty slice.
fn array_argument(call: &str) -> &str {
    let b = call.as_bytes();
    let (mut depth, mut i, mut open, mut array) = (0usize, 0, None, (0, 0));
    while i < b.len() {
        match b[i] {
            b'"' => {
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'(' | b'[' => {
                if depth == 0 && b[i] == b'[' && i > 0 && b[i - 1] == b'&' {
                    open = Some(i);
                }
                depth += 1;
            }
            b')' | b']' => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
                if depth == 0 {
                    if let Some(start) = open.take() {
                        array = (start, i + 1);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    &call[array.0..array.1]
}

/// Each test of the probe file, to the `(query, outcome)` arrays of its `check(...)`
/// calls: the call's last argument, `&[("name", "outcome"), ...]`.
fn probe_arrays(source: &str) -> BTreeMap<String, BTreeSet<Vec<(String, String)>>> {
    let mut out = BTreeMap::new();
    for test in source.split("#[test]").skip(1) {
        let name = test.split("fn ").nth(1).and_then(|t| t.split('(').next()).unwrap().trim().to_owned();
        let arrays = out.entry(name).or_insert_with(BTreeSet::new);
        for call in test.split("check(").skip(1) {
            let words = literals(array_argument(call));
            assert!(words.len() % 2 == 0, "pairs: {words:?}");
            if !words.is_empty() {
                arrays.insert(words.chunks(2).map(|p| (p[0].clone(), p[1].clone())).collect());
            }
        }
    }
    out
}

/// The probe spec restates the review's probe file (plan §3.6). Every test of the file
/// has cases, and the queries and outcomes of each test's cases are exactly the arrays
/// of its `check(...)` calls. The two graph-entry probes, which have no `check(...)`
/// call, are filed as session queries and checked at step 5.4.
#[test]
fn the_probe_spec_matches_the_probe_file() {
    let file = "dev-docs/codebase-review-2026-11-14/evidence/gap_probable_defects.rs";
    let arrays = probe_arrays(&read(file));
    let spec: Value = serde_json::from_str(&read("native/conformance/authoring/probes.json")).unwrap();
    let mut specced: BTreeMap<String, BTreeSet<Vec<(String, String)>>> = BTreeMap::new();
    for case in spec["cases"].as_array().unwrap() {
        assert_eq!(case["provenance"]["file"].as_str(), Some(file));
        let pair = |q: &Value| (q[0].as_str().unwrap().to_owned(), q[1].as_str().unwrap().to_owned());
        let queries = case["queries"].as_array().unwrap().iter().map(pair).collect();
        specced.entry(case["provenance"]["name"].as_str().unwrap().to_owned()).or_default().insert(queries);
    }
    assert_eq!(specced.keys().collect::<Vec<_>>(), arrays.keys().collect::<Vec<_>>(), "the tests of the probe file");
    let graph: Vec<&String> = arrays.iter().filter(|(_, a)| a.is_empty()).map(|(name, _)| name).collect();
    assert_eq!(graph.len(), 2, "the graph-entry probes: {graph:?}");
    assert!(graph.iter().all(|name| name.ends_with("through_the_production_graph_entry")));
    for (name, expected) in arrays.iter().filter(|(_, a)| !a.is_empty()) {
        assert_eq!(&specced[name], expected, "{name}");
    }
    println!("probe spec: {} tests, {} with check arrays", arrays.len(), arrays.len() - graph.len());
}
