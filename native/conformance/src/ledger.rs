//! The differential ledger (plan §3.5): one entry per difference between an engine and
//! a case, with its class, state and the evidence its class requires.
//!
//! File: `{"format": 1, "entries": [{"id", "class", "state", "case", "rule", "evidence",
//! "filed_by", "closed_by", "decision", "normalisation"}]}`. `class` is `oracle_wrong`,
//! `intended_change`, `representation_only` or `defect`; `state` is `open`, `proposed`
//! or `closed`; `case` is a case file path relative to the case directory. `rule`,
//! `closed_by`, `decision` and `normalisation` may be null.

use garns_cases::{Case, CaseStatus};
use serde_json::Value;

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

/// A decided rule (§3.5): a D-number (D-9 to D-29), an accepted DR row (DR-1 to DR-13),
/// a dated owner ruling (`owner ruling YYYY-MM-DD`) or a sentence of the accepted causal
/// contract (`contract line N` or `contract T-…`). A rule-index gap does not count.
pub fn decided(rule: &str) -> bool {
    let number = |prefix: &str, low: u32, high: u32| {
        rule.strip_prefix(prefix).and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| (low..=high).contains(&n))
    };
    let dated = rule.strip_prefix("owner ruling ").is_some_and(|d| d.len() == 10 && d.as_bytes()[4] == b'-');
    let contract = rule.strip_prefix("contract line ").is_some_and(|n| n.parse::<u32>().is_ok())
        || rule.strip_prefix("contract T-").is_some_and(|row| !row.is_empty());
    number("D-", 9, 29) || number("DR-", 1, 13) || dated || contract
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
