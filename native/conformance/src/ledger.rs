//! The differential ledger (plan §3.5): one entry per difference between an engine and
//! a case, with its class, state and the evidence its class requires.
//!
//! File: `{"format": 1, "entries": [{"id", "class", "state", "case", "rule", "evidence",
//! "filed_by", "closed_by", "decision", "normalisation"}]}`. `class` is `oracle_wrong`,
//! `intended_change`, `representation_only` or `defect`; `state` is `open`, `proposed`
//! or `closed`; `case` is a case file path relative to the case directory. `rule`,
//! `closed_by`, `decision` and `normalisation` may be null.
//!
//! The file also holds `freeze`, `[{"subject", "hash", "change"}]`: the content hashes
//! of the trees whose changes the Phase 0 exit protocol records (`native/oracle` and
//! `native/cases/src`). A change to such a tree fails its check until a record with
//! the new hash, appended here, says what changed.

use garns_cases::{Case, CaseStatus};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    OracleWrong,
    IntendedChange,
    RepresentationOnly,
    Defect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Open,
    Proposed,
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub class: Class,
    pub state: State,
    pub case: String,
    pub rule: Option<String>,
    pub evidence: String,
    pub filed_by: String,
    pub closed_by: Option<String>,
    /// The owner decision of an intended change.
    pub decision: Option<String>,
    /// `message`, `related_order` or `node_id_suffix`, for a representation-only entry.
    pub normalisation: Option<String>,
}

const CLASSES: [(&str, Class); 4] = [
    ("oracle_wrong", Class::OracleWrong),
    ("intended_change", Class::IntendedChange),
    ("representation_only", Class::RepresentationOnly),
    ("defect", Class::Defect),
];
const STATES: [(&str, State); 3] = [("open", State::Open), ("proposed", State::Proposed), ("closed", State::Closed)];
const NORMALISATIONS: [&str; 3] = ["message", "related_order", "node_id_suffix"];

fn pick<T: Copy>(table: &[(&str, T)], v: &Value, key: &str) -> Result<T, String> {
    let text = v.get(key).and_then(Value::as_str).unwrap_or("");
    table.iter().find(|(n, _)| *n == text).map(|(_, t)| *t).ok_or_else(|| format!("`{key}`: unknown `{text}`"))
}

fn optional(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_owned)
}

pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if v.get("format").and_then(Value::as_u64) != Some(1) {
        return Err("unsupported ledger format".to_owned());
    }
    let entries = v.get("entries").and_then(Value::as_array).ok_or("`entries` is missing")?;
    let entry = |e: &Value| -> Result<Entry, String> {
        let required = |key: &str| optional(e, key).ok_or_else(|| format!("`{key}` is missing"));
        Ok(Entry {
            id: required("id")?,
            class: pick(&CLASSES, e, "class")?,
            state: pick(&STATES, e, "state")?,
            case: required("case")?,
            rule: optional(e, "rule"),
            evidence: required("evidence")?,
            filed_by: required("filed_by")?,
            closed_by: optional(e, "closed_by"),
            decision: optional(e, "decision"),
            normalisation: optional(e, "normalisation"),
        })
    };
    entries.iter().map(entry).collect()
}

/// The accepted causal contract, which `contract line N` and `contract T-…` cite.
const CONTRACT: &str = include_str!("../../../dev-docs/history/2026-11-03-pre-gyld/RustResolver-CausalContract.md");

/// A decided rule (§3.5): a D-number (D-9 to D-29), an accepted DR row (DR-1 to DR-13),
/// a dated owner ruling (`owner ruling YYYY-MM-DD`, a calendar date) or a sentence of
/// the accepted causal contract: `contract line N` with N a line of the contract file,
/// or `contract T-…` naming a row of its table. A rule-index gap does not count.
pub fn decided(rule: &str) -> bool {
    let number = |text: Option<&str>, low: usize, high: usize| {
        text.and_then(|n| n.parse::<usize>().ok()).is_some_and(|n| (low..=high).contains(&n))
    };
    let date = rule.strip_prefix("owner ruling ").filter(|d| d.len() == 10 && d.as_bytes()[4] == b'-' && d.as_bytes()[7] == b'-');
    let dated = date.is_some_and(|d| number(Some(&d[..4]), 2000, 9999) && number(d.get(5..7), 1, 12) && number(d.get(8..), 1, 31));
    let line = number(rule.strip_prefix("contract line "), 1, CONTRACT.lines().count());
    let row = rule.strip_prefix("contract T-").is_some_and(|row| !row.is_empty() && CONTRACT.contains(&format!("| T-{row} |")));
    number(rule.strip_prefix("D-"), 9, 29) || number(rule.strip_prefix("DR-"), 1, 13) || dated || line || row
}

/// One freeze record: the content hash of a frozen tree (`tree_hash`) and the change
/// that produced it. The latest record of each subject must equal the tree's hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Freeze {
    /// A directory relative to `garns/`, such as `native/oracle`.
    pub subject: String,
    pub hash: String,
    pub change: String,
}

/// The `freeze` records of a ledger file, in file order.
pub fn freezes(text: &str) -> Result<Vec<Freeze>, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let records = v.get("freeze").and_then(Value::as_array).ok_or("`freeze` is missing")?;
    let record = |r: &Value| -> Result<Freeze, String> {
        let required = |key: &str| optional(r, key).filter(|t| !t.is_empty()).ok_or_else(|| format!("freeze: `{key}` is missing"));
        Ok(Freeze { subject: required("subject")?, hash: required("hash")?, change: required("change")? })
    };
    records.iter().map(record).collect()
}

/// FNV-1a (64 bit) over every file under `dir` except `target/` and `.DS_Store`, in
/// path order: each file's relative path, a zero byte, its length and its bytes.
pub fn tree_hash(dir: &Path) -> Result<String, String> {
    let mut files = Vec::new();
    walk(dir, dir, &mut files).map_err(|e| format!("{}: {e}", dir.display()))?;
    files.sort();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for (rel, path) in files {
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let length = (bytes.len() as u64).to_le_bytes();
        for &b in rel.as_bytes().iter().chain(&[0]).chain(&length).chain(&bytes) {
            hash = (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    Ok(format!("fnv1a64:{hash:016x}"))
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if name == ".DS_Store" || (dir == root && name == "target") {
            continue;
        }
        if path.is_dir() {
            walk(root, &path, out)?;
        } else {
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
            out.push((rel, path));
        }
    }
    Ok(())
}

/// Every way `entries` fails §3.5 against the loaded `cases` (paths relative to the case
/// directory): duplicate ids, unknown cases, and missing evidence for the class or state.
pub fn check(entries: &[Entry], cases: &[(String, Case)]) -> Vec<String> {
    let mut problems = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let mut fault = |what: &str| problems.push(format!("{}: {what}", e.id));
        if entries[..i].iter().any(|other| other.id == e.id) {
            fault("duplicate id");
        }
        let case = cases.iter().find(|(path, _)| *path == e.case).map(|(_, c)| c);
        if case.is_none() {
            fault("no such case");
        }
        if e.evidence.is_empty() || e.filed_by.is_empty() {
            fault("evidence and filer are required");
        }
        if (e.state == State::Closed) != e.closed_by.is_some() {
            fault("`closed_by` is set exactly when the entry is closed");
        }
        match e.class {
            Class::OracleWrong => {
                if !e.rule.as_deref().is_some_and(decided) {
                    fault("an oracle-wrong entry needs a decided rule");
                }
                let authoritative = case.is_some_and(|c| c.status == CaseStatus::Authoritative);
                if !authoritative || case.and_then(|c| c.rule.as_ref()).map(|r| &r.0) != e.rule.as_ref() {
                    fault("an oracle-wrong entry needs an authoritative case under the same rule");
                }
            }
            Class::IntendedChange if e.decision.is_none() => {
                fault("an intended change needs the owner decision");
            }
            Class::RepresentationOnly if !e.normalisation.as_deref().is_some_and(|n| NORMALISATIONS.contains(&n)) => {
                fault("a representation-only entry needs a listed normalisation");
            }
            _ => {}
        }
    }
    problems
}

/// The gate condition (§3.5): the open or proposed entries among the cases that count.
pub fn blocking<'a>(entries: &'a [Entry], counts: impl Fn(&str) -> bool) -> Vec<&'a Entry> {
    entries.iter().filter(|e| e.state != State::Closed && counts(&e.case)).collect()
}
