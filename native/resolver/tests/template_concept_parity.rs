//! Observer controls for the pinned concept sources. Semantic cause rules are
//! checked independently by the source model; these checks cover observation
//! completeness, canonical contexts, projection and absence of producer work.
use garns_resolver::templates::replay_plain;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const CONCEPT_COUNTERS: [&str; 8] = [
    "bodies",
    "requests",
    "expression_tasks",
    "scalar_operators",
    "scalar_source_visits",
    "boolean_operands",
    "operator_nodes",
    "operator_lookups",
];

fn cases() -> Value {
    serde_json::from_str(include_str!(
        "../../../tests/fixtures/template_concept_cases.json"
    ))
    .unwrap()
}

fn observe(case: &Value, order_number: usize) -> (String, Vec<Value>) {
    let source = case["source"].as_str().unwrap();
    let name = case["name"].as_str().unwrap();
    let file = format!("<concept-observer>/{name}-{order_number}.garns");
    let queries: Vec<_> = case["orders"][order_number]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, alias)| {
            let alias = alias.as_str().unwrap();
            let offset = source.find(&format!("alias {alias}=")).unwrap();
            json!({"index": index, "file": file,
                "entry_alias": format!("{file}:{offset}:name_alias:{alias}")})
        })
        .collect();
    let rows = replay_plain(&json!({"observe_selection_decisions": true, "programs": [{
        "files": [{"path": file, "stable": file, "source": source}], "queries": queries
    }]}))
    .unwrap();
    (file, rows)
}

fn concepts(row: &Value) -> &[Value] {
    row["observation"]["retained"]["concepts"]
        .as_array()
        .unwrap()
}

fn source_fragment<'a>(anchor: &Value, source: &'a str, file: &str) -> &'a str {
    assert_eq!(anchor["file"], file);
    let node = anchor["node"].as_array().unwrap();
    assert_eq!(node.len(), 3);
    assert!(node[0].is_string());
    let start = node[1].as_u64().unwrap() as usize;
    let end = node[2].as_u64().unwrap() as usize;
    assert!(start < end && end <= source.len());
    &source[start..end]
}

fn complete_concept(row: &Value, record: &Value, source: &str, file: &str) {
    assert!(record["primary"].as_str().unwrap().contains(":concept:"));
    assert_eq!(record["body"]["reached"], true);
    let context = &record["body"]["context"];
    let body = source_fragment(&context["source"], source, file);
    assert!(body.starts_with("evaluate(") || body.starts_with("supports("));
    assert_eq!(context["source"]["node"][0], "boolean_sequence");
    assert_eq!(context["scope"]["owner"], record["selected_symbol"]);
    assert_eq!(
        context["scope"]["lineage"][0]["owner"],
        record["selected_symbol"]
    );
    assert_eq!(context["environment"], record["selected_environment"]);
    assert_eq!(context["environment_layer_order"], "inner-to-outer");
    assert!(!context["environment_layers"].as_array().unwrap().is_empty());
    source_fragment(&record["first_demand"]["source"], source, file);
    assert!(
        !record["first_demand"]["scope_lineage"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        record["first_demand"]["scope"],
        "first-demand coordinates; current caller diagnostics are projected separately"
    );
    assert_eq!(record["selection_availability"], "retained");
    let selection = record["selection_index"].as_u64().unwrap() as usize;
    assert_eq!(
        row["observation"]["retained"]["applications"][selection]["application"],
        record["application"]
    );
    let value = &record["value"];
    assert_eq!(value["execution_complete"], true);
    assert_eq!(value["reusable"], true);
    assert_eq!(value["contextual_limit"], false);
    assert_eq!(value["contextual_cycle"], false);
    let recipes = row["observation"]["retained"]["recipes"]
        .as_array()
        .unwrap();
    assert!((record["interface_cause"].as_u64().unwrap() as usize) < recipes.len());
    let facets = value["facets"].as_array().unwrap();
    assert_eq!(facets.len(), 6);
    for facet in facets {
        assert!((facet.as_u64().unwrap() as usize) < recipes.len());
    }
    match value["outcome"].as_str().unwrap() {
        "constant" => {
            assert_eq!(value["constant"]["kind"], "boolean");
            assert!(value["constant"]["value"].is_boolean());
            assert_eq!(value["type"], json!({"lists": 0, "leaf": "boolean"}));
            assert!(value["failure"].is_null());
            assert!(value["obligations"].as_array().unwrap().is_empty());
        }
        "pending" => {
            assert!(value["constant"].is_null());
            assert!(value["failure"].is_null());
            assert!(!value["obligations"].as_array().unwrap().is_empty());
        }
        "hard" => {
            assert!(value["constant"].is_null());
            assert_eq!(value["failure"]["code"], "E_CONSTANT_OPERAND_TYPE");
            assert_eq!(value["failure"]["origin"], "authored");
            assert_eq!(value["failure"]["line"], 1);
            assert_eq!(
                source_fragment(&value["failure"]["source"], source, file),
                "N + 1 > 0"
            );
        }
        unexpected => panic!("unrecognized concept result {unexpected}"),
    }
}

fn unchanged_producers(before: &Value, after: &Value) {
    for field in [
        "tasks",
        "polls",
        "defaults",
        "admissions",
        "replays",
        "guards",
        "entry_requirements",
        "fallback_requirements",
        "retained_runs",
        "retained_plan_entries",
        "retained_child_requests",
        "retained_supports",
        "concepts",
        "scheduler",
    ] {
        assert_eq!(
            before["observation"]["work"][field], after["observation"]["work"][field],
            "warm query performed producer work: {field}"
        );
    }
    assert_eq!(
        before["observation"]["records_after"],
        after["observation"]["records_after"]
    );
    assert_eq!(concepts(before), concepts(after));
}

#[test]
fn all_authored_concept_queries_have_complete_read_only_snapshots_and_warm_reuse() {
    let cases = cases();
    let mut observations = 0;
    for case in cases.as_array().unwrap() {
        let source = case["source"].as_str().unwrap();
        let expected_bodies = case["causal_controls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|control| control["kind"] == "warm-reuse")
            .unwrap()["expected_demanded_concept_bodies"]
            .as_u64()
            .unwrap();
        for order_number in 0..2 {
            let (file, rows) = observe(case, order_number);
            let order = case["orders"][order_number].as_array().unwrap();
            assert_eq!(rows.len(), order.len());
            let mut previous = BTreeSet::new();
            for (index, row) in rows.iter().enumerate() {
                observations += 1;
                assert_eq!(row["index"], index);
                let observation = &row["observation"];
                assert_eq!(observation["observer_work_unchanged"], true);
                let counters = observation["work"]["concepts"].as_object().unwrap();
                assert_eq!(counters.len(), CONCEPT_COUNTERS.len());
                for counter in CONCEPT_COUNTERS {
                    assert!(counters[counter].as_u64().is_some(), "{counter}");
                }
                assert_eq!(
                    counters["bodies"].as_u64().unwrap() as usize,
                    concepts(row).len()
                );
                let identities: BTreeSet<_> = concepts(row)
                    .iter()
                    .map(|record| record["application"].to_string())
                    .collect();
                assert_eq!(identities.len(), concepts(row).len());
                assert!(previous.is_subset(&identities));
                previous = identities;
                for record in concepts(row) {
                    complete_concept(row, record, source, &file);
                }
            }
            assert_eq!(concepts(rows.last().unwrap()).len() as u64, expected_bodies);
            let half = rows.len() / 2;
            for row in &rows[half..] {
                unchanged_producers(&rows[half - 1], row);
            }
        }
    }
    assert_eq!(observations, 84);
}

#[test]
fn false_selected_body_and_its_valid_application_have_distinct_observations() {
    let cases = cases();
    let case = &cases[0];
    let source = case["source"].as_str().unwrap();
    for order_number in 0..2 {
        let (file, rows) = observe(case, order_number);
        let final_row = rows.last().unwrap();
        let selected = format!(
            "{file}:{}:concept:Choose",
            source.find("specialize concept Choose[2]").unwrap()
        );
        let chosen = concepts(final_row)
            .iter()
            .find(|record| record["selected_symbol"] == selected)
            .unwrap();
        assert_eq!(chosen["selection_outcome"], "selected");
        assert_eq!(
            chosen["value"]["constant"],
            json!({"kind": "boolean", "value": false})
        );
        assert_eq!(
            source_fragment(&chosen["body"]["context"]["source"], source, &file),
            "evaluate(false)"
        );
        let valid = concepts(final_row)
            .iter()
            .find(|record| {
                record["primary"]
                    .as_str()
                    .unwrap()
                    .ends_with(":concept:Valid")
            })
            .unwrap();
        assert_eq!(
            valid["value"]["constant"],
            json!({"kind": "boolean", "value": true})
        );
        assert_eq!(
            source_fragment(&valid["body"]["context"]["source"], source, &file),
            "supports(Choose[N])"
        );
    }
}

#[test]
fn pending_roots_and_obligations_keep_authored_context_without_invented_flag_bindings() {
    let cases = cases();
    let case = &cases[1];
    let source = case["source"].as_str().unwrap();
    for order_number in 0..2 {
        let (file, rows) = observe(case, order_number);
        for (alias, row) in case["orders"][order_number]
            .as_array()
            .unwrap()
            .iter()
            .zip(&rows)
        {
            let outcome = &row["observation"]["outcome"];
            if alias == "OpenValue" {
                assert_eq!(outcome["kind"], "pending");
                let pending = &outcome["resolved_identity"]["pending_value"];
                assert!(pending.is_object());
                assert_eq!(source_fragment(&pending["source"], source, &file), "[1]");
                assert_eq!(pending["environment_layer_order"], "inner-to-outer");
                assert!(
                    pending["scope"]["owner"]
                        .as_str()
                        .unwrap()
                        .ends_with(":name_alias:Value")
                );
            } else if alias == "Open" {
                assert_eq!(outcome["kind"], "pending");
                let identity = &outcome["resolved_identity"];
                assert_eq!(identity["member"], "Result");
                assert!(identity["receiver"]["pending_application"].is_object());
            }
            for record in concepts(row) {
                if record["value"]["outcome"] != "pending" {
                    continue;
                }
                let body = &record["body"]["context"];
                let obligations = record["value"]["obligations"].as_array().unwrap();
                assert_eq!(obligations.len(), 1);
                let mut context = obligations[0].clone();
                assert_eq!(
                    context.as_object_mut().unwrap().remove("stage"),
                    Some(json!("guard"))
                );
                let primary = record["primary"].as_str().unwrap();
                let (rule, start, end) = if primary.ends_with(":concept:Mid") {
                    let start = source.find("Leaf[N]").unwrap() + "Leaf".len();
                    ("postfix_part", start, start + "[N]".len())
                } else {
                    assert!(primary.ends_with(":concept:Leaf"));
                    let start = source.find("evaluate(Flag)").unwrap() + "evaluate(".len();
                    ("path", start, start + "Flag".len())
                };
                assert_eq!(
                    context["source"],
                    json!({"file": file, "node": [rule, start, end]})
                );
                for field in [
                    "scope",
                    "environment",
                    "environment_layers",
                    "environment_layer_order",
                ] {
                    assert_eq!(context[field], body[field], "canonical obligation {field}");
                }
                for binding in context["environment"].as_array().unwrap() {
                    assert!(!binding[0].as_str().unwrap().ends_with(":parameter:Flag"));
                }
                assert_eq!(
                    record["value"]["cause_scope"],
                    "known-prerequisites; unresolved operations are separate obligations"
                );
            }
        }
    }
}
