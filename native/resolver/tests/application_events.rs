//! Source occurrence histories remain separate from canonical producer reuse.
use garns_resolver::application_report::check_documents;
use garns_syntax::Parser;
use serde_json::{Value, json};

fn report(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "/virtual/main.garns".to_owned(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid synthetic source: {source}"))
            .0,
    )];
    check_documents(&parser, &documents, 128)
}

#[test]
fn repeated_source_callers_keep_occurrences_after_canonical_selection_warms() {
    let result = report(
        "module Data {\nrecord Box[type T] {value:T}\nrecord Use {\na:Box[Text]\nb:Box[Text]\n}\n}",
    );
    assert_eq!(
        result["diagnostics"],
        json!([]),
        "{}",
        result["diagnostics"]
    );
    let applications = result["template_applications"].as_array().unwrap();
    let calls = applications
        .iter()
        .filter(|entry| {
            entry["template"]
                .as_str()
                .unwrap_or("")
                .ends_with(":record:Box")
        })
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 2, "{applications:?}");
    assert_eq!(calls[0]["line"], 4);
    assert_eq!(calls[1]["line"], 5);
    assert_eq!(
        calls[0]["bindings"][0]["argument"],
        "<builtin>:0:builtin_type:Text"
    );
    assert_eq!(calls[0]["bindings"], calls[1]["bindings"]);
    let mut contexts = std::collections::BTreeMap::<
        String,
        (
            std::collections::BTreeSet<u64>,
            std::collections::BTreeSet<String>,
        ),
    >::new();
    for entry in result["native_source_application_events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| {
            entry["effects"] == true
                && entry["family"]
                    .as_str()
                    .is_some_and(|name| name.ends_with(":record:Box"))
                && entry["bindings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|binding| binding["argument"] == "<builtin>:0:builtin_type:Text")
        })
    {
        let context = contexts
            .entry(entry["caller_environment"].as_str().unwrap().to_owned())
            .or_default();
        context.0.insert(entry["line"].as_u64().unwrap());
        context
            .1
            .insert(entry["application"].as_str().unwrap().to_owned());
    }
    // Whole checking can visit an unselected lexical definition through more
    // than one actual frame. Within every shared frame, the two authored
    // callers must reuse the canonical producer without losing either site.
    assert!(
        contexts
            .values()
            .any(|(lines, _)| lines.contains(&4) && lines.contains(&5)),
        "{contexts:?}"
    );
    for (lines, producers) in contexts.values() {
        if lines.contains(&4) && lines.contains(&5) {
            assert_eq!(producers.len(), 1, "{contexts:?}");
        }
    }
}

#[test]
fn actual_pattern_rejections_and_source_selection_trace_are_reported() {
    let result = report(
        "module Pick[type T] {public type R=T}\nspecialize module Pick[Text] {public type R=Text}\nmodule Use {type A=Pick[Integer].R}",
    );
    let rejected = result["candidate_rejections"].as_array().unwrap();
    assert_eq!(rejected.len(), 1, "{result:#}");
    assert_eq!(rejected[0]["kind"], "pattern");
    assert_eq!(
        rejected[0]["reason"],
        "specialization pattern does not match"
    );
    assert_eq!(rejected[0]["line"], 3);
    let trace = result["selection_trace"].as_array().unwrap();
    assert_eq!(trace.len(), 1, "{trace:?}");
    assert_eq!(trace[0]["family"], trace[0]["selected"]);
    assert_eq!(
        trace[0]["arguments"],
        json!(["<builtin>:0:builtin_type:Integer"])
    );
}

#[test]
fn failed_binding_and_pending_formation_never_fabricate_completed_bindings() {
    let failed = report("module Box[type T] {} module Use {type A=Box[Missing]}");
    assert!(
        failed["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["code"] == "E_NAME")
    );
    assert_eq!(failed["template_applications"], json!([]));
    assert_eq!(failed["candidate_rejections"], json!([]));
    assert!(
        failed["native_source_application_events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["status"] == "failed" && entry["application"].is_null())
    );
    let pending = report("module Box[type T] {record Row {value:optional[T]}}");
    assert!(
        pending["native_source_application_events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["status"] == "pending" && entry["application"].is_string())
    );
    assert_eq!(pending["selection_trace"], json!([]));
    assert_eq!(pending["candidate_rejections"], json!([]));
}

#[test]
fn implicit_nongeneric_producer_application_is_not_a_template_occurrence() {
    let result = report("module Data {record Row {value:Integer}} create Data as data");
    assert_eq!(result["template_applications"], json!([]));
    assert_eq!(result["selection_trace"], json!([]));
}

#[test]
fn concrete_source_history_matches_python_reference_when_supplied() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(python) = std::env::var("GARNS_REFERENCE_PYTHON") else {
        return;
    };
    let member = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let script = r#"
import json,sys
from pathlib import Path
from garns import parser as syntax
from garns.frontend.resolver import Resolver
source=sys.stdin.read(); p=Path('/virtual/main.garns')
d=syntax.tree_document(syntax.parse_text(source,syntax.make_parser()),source,str(p))
r=Resolver({p:d}).run()
print(json.dumps({k:r[k] for k in ('template_applications','selection_trace','candidate_rejections')}))
"#;
    for source in [
        "module Data {\nrecord Box[type T] {value:T}\nrecord Use {\na:Box[Text]\nb:Box[Text]\n}\n}",
        "module Pick[type T] {public type R=T}\nspecialize module Pick[Text] {public type R=Text}\nmodule Use {type A=Pick[Integer].R}",
        "module Box[value N:Integer] {} create Box[123456789012345678901234567890] as data",
        "module Box[type T] {record Row {value:optional[T]}}",
        "module Box[type T] {record Row {value:list[T]}}",
        "module Pick[type T] {public type R=T}\nspecialize module Pick[Text] {public type R=Text}\nmodule Use {type A=Pick[Text].R}",
        "module Box[type T=Text] {}\ncreate Box as data",
        r#"module Box[value N:Text] {} create Box["a'b"] as data"#,
        r#"module Box[value N:Text] {} create Box["\u00a0"] as data"#,
        r#"module Box[value N:Text] {} create Box["\u0301"] as data"#,
        r#"module Box[value N:Text] {} create Box["e\u0301"] as data"#,
        "module Probe[type T] {} module Pick[type T] requires supports(Probe[T]) {public type R=T} module Use {type A=Pick[Integer].R}",
    ] {
        let native = report(source);
        let mut process = Command::new(&python)
            .arg("-c")
            .arg(script)
            .current_dir(member)
            .env("PYTHONPATH", member)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        process
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        let output = process.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let expected: Value = serde_json::from_slice(&output.stdout).unwrap();
        for field in [
            "template_applications",
            "selection_trace",
            "candidate_rejections",
        ] {
            if field == "candidate_rejections" {
                // The recursive reference appends the same source rejection on
                // repeated lookup work. Compare distinct authored occurrences;
                // the native scheduler does not replay cached producers.
                let normalize = |values: &Value| {
                    values
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(Value::to_string)
                        .collect::<std::collections::BTreeSet<_>>()
                };
                assert_eq!(
                    normalize(&native[field]),
                    normalize(&expected[field]),
                    "{field} source: {source}"
                );
            } else {
                assert_eq!(native[field], expected[field], "{field} source: {source}");
            }
        }
    }
}

#[test]
fn failed_guard_rejects_candidate_but_unconditional_guard_error_stays_hard() {
    let prefix = "module Pick[type T] {public type R=T} ";
    let rejected = report(&format!(
        "{prefix} specialize[type U] module Pick[U] requires evaluate(false) {{public type R=Text}} module Use {{type A=Pick[Integer].R}}"
    ));
    assert!(
        rejected["candidate_rejections"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["kind"] == "substitution"
                && entry["reason"] == "candidate requirement is false"),
        "{rejected:#}"
    );
    let hard = report(&format!(
        "{prefix} specialize[type U] module Pick[U] requires evaluate(1 / 0 == 0) {{public type R=Text}} module Use {{type A=Pick[Integer].R}}"
    ));
    assert_eq!(hard["candidate_rejections"], json!([]), "{hard:#}");
    assert!(
        hard["native_source_application_events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["status"] == "failed"
                && entry["candidates"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|candidate| candidate["failure"].is_string())),
        "{hard:#}"
    );
}

#[test]
fn cached_selection_keeps_rejections_at_each_actual_caller_site() {
    let result = report(
        "module Pick[type T] {public type R=T}
specialize module Pick[Text] {public type R=Text}
module Use {
type A=Pick[Integer].R
type B=Pick[Integer].R
}",
    );
    let rejected = result["candidate_rejections"].as_array().unwrap();
    assert_eq!(rejected.len(), 2, "{rejected:?}");
    assert_eq!(rejected[0]["line"], 4);
    assert_eq!(rejected[1]["line"], 5);
    assert_eq!(result["selection_trace"].as_array().unwrap().len(), 2);
}
