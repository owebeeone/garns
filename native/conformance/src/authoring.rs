//! Authoritative cases (plan §3.6) built from authoring specs, so each expectation is
//! written once, readably, next to its rule and citation.
//!
//! A spec is `{"group": text, "cases": [entry]}`. Every entry has `name`, `rule` and a
//! `cite` (ignored here, kept for reviewers), and one of three sources:
//! - `program`: one document `/p/main.garns`; `queries` is `[[alias, stated], ...]`, each
//!   alias a declaration of `module Test`, in script order;
//! - `fixture`: a path without extension; the program is `<fixture>.garns` and the
//!   queries are the `alias = stated` lines of `<fixture>.expected`;
//! - `from`: a captured case path without `__<n>.json`, with `sessions: [first, last]`;
//!   documents, session and script are copied, and `expect` maps each alias queried to
//!   its stated outcome, or to a list with one outcome per occurrence. One case per
//!   session, named `<name>__<n>`.
//!
//! Optional: `provenance` (as in a case file; `from` keeps the captured one), `max_depth`
//! and `order` (default `independent`; `from` keeps the captured class). An
//! `oracle_order_dependent` entry names the passes it is checked on in `agreeing`, as a
//! case file does. `basis: "oracle (§0 default)"` marks an entry whose expectation is
//! taken from the oracle under the plan's §0 default rather than from an independent
//! source; it is read by the status report (`basis`), not written to the case.
//! Stated outcomes are the forms of `RENDERING.md`, "Stated expectations".

use garns_cases::{Case, CaseStatus, Observed, OrderClass, Provenance, QueryRef, Rendered, RuleId, SessionParams, Step, json};
use serde_json::Value;
use std::path::Path;

type Result<T> = std::result::Result<T, String>;

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key).and_then(Value::as_str).ok_or_else(|| format!("`{key}` is missing or not text"))
}

fn read(root: &Path, path: &str) -> Result<String> {
    std::fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"))
}

fn stated(text: &str) -> Observed {
    Observed { result: Rendered::Stated(text.to_owned()), class: 0, equivalent_to: Vec::new(), dependent: false }
}

/// The site `support::reference` queries: the first token after `alias NAME =` in
/// `module Test`, 1-based, in a program without comments.
pub(crate) fn site(program: &str, alias: &str) -> Result<QueryRef> {
    let mut from = program.find("module Test").ok_or("no `module Test`")?;
    loop {
        from += program[from..].find("alias ").ok_or_else(|| format!("no alias `{alias}` in `Test`"))? + 6;
        let after = program[from..].trim_start().strip_prefix(alias).map(str::trim_start);
        if let Some(rhs) = after.and_then(|rest| rest.strip_prefix('=')) {
            let at = program.len() - rhs.trim_start().len();
            let line_start = program[..at].rfind('\n').map_or(0, |i| i + 1);
            let line = program[..at].matches('\n').count() + 1;
            let (line, column) = (line as u32, (at - line_start + 1) as u32);
            return Ok(QueryRef { file: "/p/main.garns".to_owned(), line, column, alias: Some(alias.to_owned()) });
        }
    }
}

fn authored(entry: &Value, program: String, queries: Vec<(String, String)>) -> Result<Case> {
    let mut script = Vec::new();
    for (alias, outcome) in &queries {
        script.push(Step::Query { query: site(&program, alias)?, environment: None, expected: stated(outcome) });
    }
    let provenance = match entry.get("provenance") {
        None => Provenance::Authored,
        Some(p) => {
            let session = p.get("session").map_or(Some(0), Value::as_u64).ok_or("bad provenance session")?;
            Provenance::Test { file: text(p, "file")?.to_owned(), name: text(p, "name")?.to_owned(), session: session as u32 }
        }
    };
    let max_depth = entry.get("max_depth").map_or(Some(4096), Value::as_u64).ok_or("`max_depth` is not a count")?;
    let order = match entry.get("order").and_then(Value::as_str) {
        None | Some("independent") => OrderClass::Independent,
        Some("oracle_order_dependent") => {
            let agreeing = entry.get("agreeing").ok_or("an order-dependent entry needs `agreeing`")?;
            OrderClass::OracleOrderDependent { agreeing: json::passes_from_json(agreeing)? }
        }
        Some(other) => return Err(format!("unknown order `{other}`")),
    };
    Ok(Case {
        documents: vec![("/p/main.garns".to_owned(), program)],
        session: SessionParams { max_depth, verify_deferred_composition: false },
        script,
        order,
        provenance,
        rule: None,
        status: CaseStatus::Authoritative,
        complete: true,
    })
}

fn pairs(v: &Value) -> Result<Vec<(String, String)>> {
    let list = v.as_array().ok_or("`queries` is not a list")?;
    let pair = |q: &Value| Some((q.get(0)?.as_str()?.to_owned(), q.get(1)?.as_str()?.to_owned()));
    list.iter().map(|q| pair(q).ok_or_else(|| format!("bad query {q}"))).collect()
}

fn copied(root: &Path, entry: &Value, from: &str, name: &str) -> Result<Vec<(String, Case)>> {
    let range = entry.get("sessions").and_then(Value::as_array).ok_or("`sessions` is missing")?;
    let bound = |i: usize| range.get(i).and_then(Value::as_u64).ok_or("bad `sessions`");
    let expect = entry.get("expect").and_then(Value::as_object).ok_or("`expect` is missing")?;
    let mut out = Vec::new();
    for n in bound(0)?..=bound(1)? {
        let mut case = json::parse_case(&read(root, &format!("{from}__{n}.json"))?)?;
        let mut seen = std::collections::HashMap::new();
        for step in &mut case.script {
            if let Step::Query { query, expected, .. } | Step::Apply { query, expected, .. } = step {
                let alias = query.alias.as_deref().unwrap_or("");
                let count = seen.entry(alias.to_owned()).or_insert(0);
                let outcome = match expect.get(alias) {
                    Some(Value::Array(each)) => each.get(*count).and_then(Value::as_str),
                    other => other.and_then(Value::as_str),
                };
                *count += 1;
                *expected = stated(outcome.ok_or_else(|| format!("{from}__{n}: no stated outcome for `{alias}` #{count}"))?);
            }
        }
        case.status = CaseStatus::Authoritative;
        out.push((format!("{name}__{n}"), case));
    }
    Ok(out)
}

/// The cases of one spec, named within its group, from sources relative to `root`.
pub fn build(spec: &Value, root: &Path) -> Result<Vec<(String, Case)>> {
    let entries = spec.get("cases").and_then(Value::as_array).ok_or("`cases` is missing")?;
    let mut out = Vec::new();
    for entry in entries {
        let (name, rule) = (text(entry, "name")?, text(entry, "rule")?);
        let built = if let Ok(program) = text(entry, "program") {
            vec![(name.to_owned(), authored(entry, program.to_owned(), pairs(entry.get("queries").unwrap_or(&Value::Null))?)?)]
        } else if let Ok(fixture) = text(entry, "fixture") {
            let rows = read(root, &format!("{fixture}.expected"))?;
            let rows = rows.lines().map(|row| row.split_once(" = ").map(|(a, b)| (a.to_owned(), b.to_owned())));
            let rows = rows.collect::<Option<Vec<_>>>().ok_or_else(|| format!("{fixture}: bad row"))?;
            vec![(name.to_owned(), authored(entry, read(root, &format!("{fixture}.garns"))?, rows)?)]
        } else {
            copied(root, entry, text(entry, "from")?, name)?
        };
        for (case_name, mut case) in built {
            case.rule = Some(RuleId(rule.to_owned()));
            out.push((case_name, case));
        }
    }
    Ok(out)
}
