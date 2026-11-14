//! Authored field policies are checked under the actual containing environment.
use garns_resolver::application_report::{analyze_documents, check_documents};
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
fn simple_modifiers_and_runtime_defaults_are_checked_without_extra_type_rules() {
    for source in [
        "module M {record R {id:Integer optional key immutable default 1}}",
        "module M {record R {id:Integer default true}}",
        "module M {record R {id:Integer default 1 other:Integer default id}}",
        "module M[type T] {record R {id:T default 1}}",
        "module M {record R {id:Integer assigned 1 on create,change}}",
        "module M {record R {id:Integer deletion cascade inverse declaredEnd}}",
        "module M {record R {id:Integer link id {default 1}}}",
        "module M {record R {id:Integer repair {id=1}}}",
        "module M {record R {use Text as label requires true}}",
    ] {
        let result = report(source);
        assert_eq!(
            result["diagnostics"],
            json!([]),
            "source={source}\n{result}"
        );
        assert_eq!(result["complete"], true, "source={source}\n{result}");
    }
}
#[test]
fn invalid_default_policy_and_repair_references_are_real_diagnostics() {
    for (source, code) in [
        ("module M {record R {id:Integer default Missing}}", "E_NAME"),
        (
            "module M {record R {id:Integer assigned Missing on create}}",
            "E_NAME",
        ),
        (
            "module M {record R {id:Integer deletion unknown}}",
            "E_DELETE_POLICY",
        ),
        (
            "module M {record R {id:Integer repair {missing=1}}}",
            "E_MEMBER",
        ),
        (
            "module M {record R {id:Integer repair {id=Missing}}}",
            "E_NAME",
        ),
        ("module M {record R {id:M}}", "E_SCHEMA_TYPE"),
        (
            "module M {record R {use Text as label requires Missing}}",
            "E_NAME",
        ),
    ] {
        let result = report(source);
        assert_eq!(result["complete"], false, "{result}");
        assert!(
            result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == code),
            "source={source}\n{result}"
        );
        assert!(
            !result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_NATIVE_REPORT_UNSUPPORTED"),
            "source={source}\n{result}"
        );
    }
}
#[test]
fn field_contracts_match_reference_when_supplied() {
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
source=sys.stdin.read();p=Path('/virtual/main.garns')
d=syntax.tree_document(syntax.parse_text(source,syntax.make_parser()),source,str(p))
r=Resolver({p:d}).run()
print(json.dumps({'passed':r['passed'],'complete':r['complete'],'diagnostics':[[d['code'],d['line'],d['column']] for d in r['diagnostics']]}))
"#;
    for source in [
        "module M {record R {id:Integer optional key immutable default 1}}",
        "module M {record R {id:Integer default true}}",
        "module M {record R {id:Integer default Missing}}",
        "module M {record R {id:Integer assigned Missing on create}}",
        "module M {record R {id:Integer deletion unknown}}",
        "module M {record R {id:Integer inverse declaredEnd}}",
        "module M {record R {id:Integer repair {id=Missing}}}",
        "module M {record R {id:Integer link id {default Missing}}}",
        "module M[type T] {record R {id:T default 1}}",
        "module M {record R {use Text as label requires true}}",
        "module M {record R {use Text as label requires Missing}}",
        "module M {record R {id:Integer repair {missing=1}}}",
    ] {
        let native = report(source);
        let mut child = Command::new(&python)
            .args(["-c", script])
            .current_dir(member)
            .env("PYTHONPATH", member)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let reference: Value = serde_json::from_slice(&output.stdout).unwrap();
        let diagnostics: Vec<_> = native["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| json!([d["code"], d["line"], d["column"]]))
            .collect();
        assert_eq!(
            json!({"passed":native["passed"],"complete":native["complete"],"diagnostics":diagnostics}),
            reference,
            "source={source}"
        );
    }
}

#[test]
fn default_context_call_is_an_actual_callback_usage_root() {
    let source = "module Data {signature Clock {function now():Text} requires context usedClock:Clock requires context unusedClock:Clock public record R {created:Text default usedClock.now()}} world App {create Data as data} create App as app build mainBuild {world app}";
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "/virtual/main.garns".to_owned(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid synthetic source"))
            .0,
    )];
    let result = analyze_documents(&parser, &documents, "/virtual/main.garns", 128);
    assert_eq!(result["diagnostics"], json!([]), "{result}");
    let groups = result["reference_groups"].as_array().unwrap();
    let missing: Vec<_> = groups
        .iter()
        .filter(|group| group["diagnostic"]["code"] == "E_REFERENCE_FUNCTION")
        .collect();
    assert_eq!(missing.len(), 1, "{result}");
    let owner = missing[0]["occurrences"][0]["selection"]["role_owner"]
        .as_str()
        .unwrap();
    assert_eq!(
        result["relation_references"][owner]["name"], "unusedClock",
        "{result}"
    );
}

#[test]
fn enum_field_defaults_and_assignments_use_the_actual_declared_enum_context() {
    for source in [
        "module M {enum Color {Red,Blue} record R {color:Color default Red}}",
        "module M {enum Color {Red,Blue} record R {color:Color default Color.Red}}",
        "module M {enum Color {Red,Blue} record R {color:Color assigned Red on create}}",
    ] {
        let result = report(source);
        assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
        assert_eq!(result["complete"], true);
    }
    let invalid = report("module M {enum Color {Red,Blue} record R {color:Color default Missing}}");
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{invalid}"
    );
}
