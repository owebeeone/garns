//! Shared synthetic programs mirror tests/test_references.py's consumer contract.
use garns_resolver::application_report::analyze_documents;
use garns_syntax::Parser;
use serde_json::{Value, json};

fn analyze(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "main.garns".to_owned(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid synthetic source: {source}"))
            .0,
    )];
    analyze_documents(&parser, &documents, "main.garns", 128)
}
fn application(body: &str) -> Value {
    analyze(&format!(
        "{body} create App as app build mainBuild {{world app}}"
    ))
}
fn checked(report: &Value) {
    assert_eq!(report["diagnostics"], json!([]), "{report:#}");
    assert_eq!(report["complete"], true, "{report:#}");
    assert_eq!(report["coverage_status"], "checked", "{report:#}");
}
fn findings<'a>(report: &'a Value, code: &str) -> Vec<&'a Value> {
    report["reference_groups"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|group| group["diagnostic"]["code"] == code)
        .collect()
}
#[test]
fn empty_world_has_checked_empty_coverage() {
    let report = application("world App {}");
    checked(&report);
    assert_eq!(report["coverage_complete"], true);
    for field in ["reference_groups", "reference_inventory", "reference_edges"] {
        assert_eq!(report[field], json!([]));
    }
}
#[test]
fn unused_record_warns_without_failing_completeness() {
    let report = application("world App {record UnusedRow {name:Text}}");
    checked(&report);
    assert_eq!(report["coverage_complete"], true);
    let groups = findings(&report, "W_REFERENCE_TYPE");
    assert_eq!(groups.len(), 1, "{report:#}");
    assert_eq!(groups[0]["diagnostic"]["schema"], "garns.diagnostic.v1");
    assert_eq!(groups[0]["diagnostic"]["severity"], "warning");
    assert_eq!(groups[0]["occurrences"][0]["targets"], json!(["mainBuild"]));
    assert_eq!(
        groups[0]["occurrences"][0]["selection"]["name"],
        "UnusedRow"
    );
}
#[test]
fn resource_type_uses_row_without_executable_access() {
    let report = application(
        "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}} world App {create Data as data}",
    );
    checked(&report);
    assert_eq!(report["coverage_complete"], false);
    assert_eq!(findings(&report, "W_REFERENCE_TYPE").len(), 0, "{report:#}");
    assert_eq!(findings(&report, "E_REFERENCE_RELATION").len(), 1);
    let inventory = report["reference_inventory"].as_array().unwrap();
    assert_eq!(inventory.len(), 1);
    assert_eq!(inventory[0]["selection"]["name"], "Rows");
    assert_eq!(inventory[0]["accessed"], false);
    assert_eq!(inventory[0]["accessed_targets"], json!([]));
    assert_eq!(report["reference_edges"], json!([]));
}
#[test]
fn independent_instances_keep_two_occurrences_in_one_group() {
    let report = application(
        "module Data[type T] {public record Row {id:T} public resource Rows of Row {identity(id) supplied}} world App {create Data[Text] as one create Data[Text] as two}",
    );
    checked(&report);
    let groups = findings(&report, "E_REFERENCE_RELATION");
    assert_eq!(groups.len(), 1, "{report:#}");
    let occurrences = groups[0]["occurrences"].as_array().unwrap();
    assert_eq!(occurrences.len(), 2);
    assert_ne!(
        occurrences[0]["selection"]["reference_id"],
        occurrences[1]["selection"]["reference_id"]
    );
    assert_ne!(
        occurrences[0]["selection"]["instance"],
        occurrences[1]["selection"]["instance"]
    );
    assert!(
        occurrences.iter().all(
            |occurrence| occurrence["bindings"][0]["parameter"] == "Data.T"
                && occurrence["bindings"][0]["label"] == "Text"
        )
    );
}
#[test]
fn same_world_merges_target_memberships() {
    let report = analyze(
        "world App {record Row {id:Text} resource Rows of Row {identity(id) supplied}} create App as app build mainBuild {world app} deployment mainDeployment {world app}",
    );
    checked(&report);
    let groups = findings(&report, "E_REFERENCE_RELATION");
    assert_eq!(groups.len(), 1, "{report:#}");
    assert_eq!(groups[0]["occurrences"].as_array().unwrap().len(), 1);
    assert_eq!(
        groups[0]["occurrences"][0]["targets"],
        json!(["mainBuild", "mainDeployment"])
    );
    assert_eq!(
        report["reference_inventory"][0]["targets"],
        json!(["mainBuild", "mainDeployment"])
    );
}
#[test]
fn unselected_templates_are_not_inventoried() {
    let report = application(
        "module Hidden[type T] {record R {value:Missing} resource Rows of R {identity(value) supplied}} world App {}",
    );
    checked(&report);
    assert_eq!(report["reference_groups"], json!([]));
    assert_eq!(report["reference_inventory"], json!([]));
}
#[test]
fn invalid_row_or_signature_blocks_coverage() {
    for body in [
        "world App {source Rows of Integer {key(id)}}",
        "world App {requires pure function invalid(value:Missing):Missing}",
    ] {
        let report = application(body);
        assert_eq!(report["complete"], false, "{report:#}");
        assert_eq!(report["coverage_status"], "blocked_by_incomplete_analysis");
        assert_eq!(report["coverage_complete"], false);
        for field in ["reference_groups", "reference_inventory", "reference_edges"] {
            assert_eq!(report[field], json!([]));
        }
        assert!(
            report["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .all(|diagnostic| diagnostic["code"] != "E_INTERNAL")
        );
    }
}
#[test]
fn unreachable_helper_does_not_wire_required_host() {
    let report = application(
        "world App {requires pure function check(value:Text):Boolean predicate valid(value:Text)=check(value)}",
    );
    checked(&report);
    assert_eq!(report["coverage_complete"], false);
    let groups = findings(&report, "E_REFERENCE_FUNCTION");
    assert_eq!(groups.len(), 1, "{report:#}");
    assert_eq!(
        groups[0]["occurrences"][0]["signature"]["label"],
        "check(value: Text): Boolean"
    );
    assert!(
        report["reference_edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|edge| edge["origin"]["name"] == "valid" && edge["target"]["name"] == "check")
    );
}
#[test]
fn operation_reachability_wires_helper_and_host() {
    let report = application(
        "world App {requires pure function check(value:Text):Boolean predicate valid(value:Text)=check(value) operation run() {returns {valid(\"x\")}}}",
    );
    checked(&report);
    assert_eq!(report["coverage_complete"], true, "{report:#}");
    assert_eq!(findings(&report, "E_REFERENCE_FUNCTION").len(), 0);
    assert!(
        report["reference_edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|edge| edge["origin"]["name"] == "run" && edge["target"]["name"] == "valid")
    );
}

fn role_owner_name(report: &Value, selection: &Value) -> Value {
    selection["role_owner"]
        .as_str()
        .map(|owner| report["relation_references"][owner]["name"].clone())
        .unwrap_or(Value::Null)
}

fn normalized_coverage(report: &Value) -> Value {
    let mut groups = report["reference_groups"].as_array().unwrap().iter().map(|group| {
        let mut occurrences = group["occurrences"].as_array().unwrap().iter().map(|occurrence| {
            json!({"name":occurrence["selection"]["name"],"kind":occurrence["selection"]["kind"],
                "role_owner":role_owner_name(report,&occurrence["selection"]),"targets":occurrence["targets"],"bindings":occurrence["bindings"].as_array().unwrap().iter().map(|binding| json!([binding["parameter"],binding["label"]])).collect::<Vec<_>>(),
                "signature":occurrence["signature"].get("label").cloned().unwrap_or(Value::Null)})
        }).collect::<Vec<_>>();
        occurrences.sort_by_key(Value::to_string);
        json!({"code":group["diagnostic"]["code"],"severity":group["diagnostic"]["severity"],"occurrences":occurrences})
    }).collect::<Vec<_>>();
    groups.sort_by_key(Value::to_string);
    let mut inventory = report["reference_inventory"].as_array().unwrap().iter().map(|item| {
        json!({"name":item["selection"]["name"],"kind":item["selection"]["kind"],"targets":item["targets"],"accessed":item["accessed"],"accessed_targets":item["accessed_targets"]})
    }).collect::<Vec<_>>();
    inventory.sort_by_key(Value::to_string);
    // Local value reads and builtin references do not change usage coverage.
    // Compare every relation/callable edge, preserving source and target kinds.
    let mut edges = report["reference_edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|edge| {
            matches!(
                edge["target"]["kind"].as_str(),
                Some(
                    "host"
                        | "task"
                        | "method"
                        | "predicate"
                        | "policy"
                        | "derived"
                        | "operation"
                        | "query"
                        | "question"
                        | "source"
                        | "view"
                        | "target"
                )
            )
        })
        .map(|edge| {
            json!([
                edge["origin"]["name"],
                edge["origin"]["kind"],
                edge["target"]["name"],
                edge["target"]["kind"],
                role_owner_name(report, &edge["target"]),
                edge["signature"]
                    .get("label")
                    .cloned()
                    .unwrap_or(Value::Null)
            ])
        })
        .collect::<Vec<_>>();
    edges.sort_by_key(Value::to_string);
    json!({"status":report["coverage_status"],"complete":report["coverage_complete"],"groups":groups,"inventory":inventory,"edges":edges})
}

#[test]
fn shared_synthetic_reference_parity_when_interpreter_is_supplied() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(python) = std::env::var("GARNS_REFERENCE_PYTHON") else {
        return;
    };
    let script = r#"
import json, sys
from pathlib import Path
from garns import parser as syntax
from garns.frontend.analysis import analyze
source = sys.stdin.read()
path = Path('/virtual/main.garns')
doc = syntax.tree_document(syntax.parse_text(source, syntax.make_parser()), source, str(path))
print(json.dumps(analyze({path:doc}, path)))
"#;
    let member = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    for body in [
        "world App {}",
        "world App {record UnusedRow {name:Text}}",
        "world App {record Child {name:Text} record Parent {child:Child}}",
        "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}} world App {create Data as data}",
        "module Data[type T] {public record Row {id:T} public resource Rows of Row {identity(id) supplied}} world App {create Data[Text] as one create Data[Text] as two}",
        "world App {requires pure function check(value:Text):Boolean predicate valid(value:Text)=check(value)}",
        "world App {requires pure function check(value:Text):Boolean predicate valid(value:Text)=check(value) operation run() {returns {valid(\"x\")}}}",
        "module Data[type T] {requires pure function check(value:T):Boolean public predicate valid(value:T)=check(value)} world App {create Data[Text] as one create Data[Integer] as two operation run() {returns {one.valid(\"x\")}}}",
        "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} public query read() {select {Rows}}} world App {create Data as data}",
        "module Data {public record Row {id:Text} public source Rows of Row {key(id)} public query read() {select {Rows}}} world App {create Data as data}",
        "world App {signature Clock {function now():Text} requires context usedClock:Clock requires context unusedClock:Clock operation run() {returns {usedClock.now()}}}",
        "world App {signature Clock {function used():Text function unused():Text} requires context provider:Clock operation run() {returns {provider.used()}}}",
        "module Data[type T] {signature Contract {function accept(value:T):T} requires context worker:Contract} world App {create Data[Text] as one create Data[Integer] as two operation run() {returns {one.worker.accept(\"text\")}}}",
        "module Data[type T] {signature Contract {function ping():Boolean function accept(value:T):T} requires context worker:Contract} world App {create Data[Text] as one create Data[Integer] as two operation run() {returns {one.worker.ping()}}}",
        "world App {signature Empty {} requires context provider:Empty}",
        "world App {signature Clock {function now():Text} requires context clock:Clock derived latent=clock.now()}",
        "world App {signature Clock {function now():Text} requires context usedClock:Clock requires context unusedClock:Clock record R {created:Text default usedClock.now()}}",
        "world App {source Rows of Integer {key(id)}}",
        "world App {requires pure function invalid(value:Missing):Missing}",
    ] {
        let source = format!("{body} create App as app build mainBuild {{world app}}");
        let native = analyze(&source);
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
        let reference: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            normalized_coverage(&native),
            normalized_coverage(&reference),
            "program: {source}; native diagnostics: {}",
            native["diagnostics"]
        );
    }
}

#[test]
fn supplied_component_formal_is_inventoried_under_each_consumer_target() {
    let report = analyze(
        "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}} create Data as data world App[component D] {} create App[data] as app build mainBuild {world app} deployment mainDeployment {world app}",
    );
    checked(&report);
    let groups = findings(&report, "E_REFERENCE_RELATION");
    assert_eq!(groups.len(), 1, "{report:#}");
    assert_eq!(groups[0]["occurrences"].as_array().unwrap().len(), 1);
    assert_eq!(
        groups[0]["occurrences"][0]["targets"],
        json!(["mainBuild", "mainDeployment"])
    );
    assert_eq!(report["reference_inventory"].as_array().unwrap().len(), 1);
}

#[test]
fn invalid_supplied_component_blocks_usage_claims() {
    let report = analyze(
        "module Data {record Row {id:Missing} resource Rows of Row {identity(id) supplied}} create Data as data world App[component D] {} create App[data] as app build mainBuild {world app}",
    );
    assert_eq!(report["complete"], false, "{report:#}");
    assert_eq!(report["coverage_status"], "blocked_by_incomplete_analysis");
    assert_eq!(report["reference_groups"], json!([]));
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|diagnostic| diagnostic["code"] == "E_NAME")
    );
}

#[test]
fn shared_provider_reachability_is_scoped_to_consumer_target() {
    let report = analyze(
        "module Data {requires pure function check(value:Text):Boolean public predicate valid(value:Text)=check(value)} create Data as provider world Used[component D] {operation run() {returns {D.valid(\"x\")}}} world Unused[component D] {} create Unused[provider] as unused create Used[provider] as used build mainBuild {world unused} deployment mainDeployment {world used}",
    );
    checked(&report);
    let groups = findings(&report, "E_REFERENCE_FUNCTION");
    assert_eq!(groups.len(), 1, "{report:#}");
    assert_eq!(groups[0]["occurrences"].as_array().unwrap().len(), 1);
    assert_eq!(groups[0]["occurrences"][0]["targets"], json!(["mainBuild"]));
}

#[test]
fn context_method_slots_keep_actual_provider_owner() {
    let report = application(
        "world App {signature Clock {function now():Text} requires context usedClock:Clock requires context unusedClock:Clock operation run() {returns {usedClock.now()}}}",
    );
    checked(&report);
    let groups = findings(&report, "E_REFERENCE_FUNCTION");
    assert_eq!(groups.len(), 1, "{report:#}");
    let occurrences = groups[0]["occurrences"].as_array().unwrap();
    assert_eq!(occurrences.len(), 1);
    assert_eq!(occurrences[0]["selection"]["name"], "now");
    let owner = occurrences[0]["selection"]["role_owner"].as_str().unwrap();
    assert_eq!(report["relation_references"][owner]["name"], "unusedClock");
    assert_eq!(occurrences[0]["signature"]["label"], "now(): Text");
    assert!(
        report["reference_edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|edge| {
                edge["target"]["name"] == "now"
                    && edge["target"]["role_owner"].as_str().is_some_and(|owner| {
                        report["relation_references"][owner]["name"] == "usedClock"
                    })
            })
    );
}

#[test]
fn one_bound_instance_use_leaves_the_other_required_host_unwired() {
    let report = application(
        "module Data[type T] {requires pure function check(value:T):Boolean public predicate valid(value:T)=check(value)} world App {create Data[Text] as one create Data[Integer] as two operation run() {returns {one.valid(\"x\")}}}",
    );
    checked(&report);
    let groups = findings(&report, "E_REFERENCE_FUNCTION");
    assert_eq!(groups.len(), 1, "{report:#}");
    let occurrences = groups[0]["occurrences"].as_array().unwrap();
    assert_eq!(occurrences.len(), 1);
    assert_eq!(
        occurrences[0]["signature"]["label"],
        "check(value: Integer): Boolean"
    );
    assert_eq!(occurrences[0]["bindings"][0]["parameter"], "Data.T");
    assert_eq!(occurrences[0]["bindings"][0]["label"], "Integer");
}

#[test]
fn component_binding_labels_keep_actual_type_arguments() {
    let report = analyze(
        "module Data[type T] {} create Data[Text] as data world App[component D] {record Unused {id:Text}} create App[data] as app build mainBuild {world app}",
    );
    checked(&report);
    let groups = findings(&report, "W_REFERENCE_TYPE");
    assert_eq!(groups.len(), 1, "{report:#}");
    assert_eq!(
        groups[0]["occurrences"][0]["bindings"][0]["parameter"],
        "App.D"
    );
    assert_eq!(
        groups[0]["occurrences"][0]["bindings"][0]["label"],
        "Data<Text>"
    );
}

fn component_world(count: usize) -> String {
    let creations = (0..count)
        .map(|index| format!("create Leaf as child{index} "))
        .collect::<String>();
    format!("module Leaf {{}} world App {{{creations}}}")
}

#[test]
fn per_world_component_closure_rejects_1001_component_references() {
    // The world itself plus 1000 independent created components makes 1001.
    let report = application(&component_world(1000));
    assert_eq!(report["complete"], false, "{report:#}");
    assert_eq!(report["coverage_status"], "blocked_by_incomplete_analysis");
    let limits = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["code"] == "E_ANALYZE_LIMIT")
        .collect::<Vec<_>>();
    assert_eq!(limits.len(), 1, "{report:#}");
    assert_eq!(
        limits[0]["message"],
        "selected component closure exceeds 1000 references"
    );
    assert!(limits[0]["column"].as_u64().unwrap() > 1);
    // The existing threshold admits exactly 1000, including the world root.
    checked(&application(&component_world(999)));
}

#[test]
fn scalar_fields_do_not_count_as_component_references() {
    let fields = (0..1005)
        .map(|index| format!("field{index}:Text "))
        .collect::<String>();
    let report = application(&format!("world App {{record Wide {{{fields}}}}}"));
    checked(&report);
    assert_eq!(report["coverage_complete"], true);
}

#[test]
fn component_limit_is_independent_for_worlds_even_when_total_exceeds_1000() {
    let report = analyze(&format!(
        "{} create App as first create App as second build mainBuild {{world first}} deployment mainDeployment {{world second}}",
        component_world(550)
    ));
    checked(&report);
    assert_eq!(report["coverage_complete"], true);
    assert_eq!(report["analysis_targets"].as_array().unwrap().len(), 2);
}

#[test]
fn default_callback_uses_exact_context_slot_and_field_occurrence() {
    let report = application(
        "world App {signature Clock {function now():Text} requires context usedClock:Clock requires context unusedClock:Clock record R {created:Text default usedClock.now()}}",
    );
    checked(&report);
    let groups = findings(&report, "E_REFERENCE_FUNCTION");
    assert_eq!(groups.len(), 1, "{report:#}");
    let owner = groups[0]["occurrences"][0]["selection"]["role_owner"]
        .as_str()
        .unwrap();
    assert_eq!(report["relation_references"][owner]["name"], "unusedClock");
    let edges = report["reference_edges"].as_array().unwrap();
    let callback = edges
        .iter()
        .find(|edge| {
            edge["origin"]["name"] == "created"
                && edge["target"]["name"] == "now"
                && edge["target"]["role_owner"].is_string()
        })
        .unwrap();
    assert_eq!(
        callback["origin"]["instance"], report["analysis_targets"][0]["worlds"][0]["instance"],
        "{report:#}"
    );
}
