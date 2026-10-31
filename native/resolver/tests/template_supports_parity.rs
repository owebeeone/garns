use garns_resolver::templates::replay_plain;
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn source(name: &str) -> String {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/template_supports_cases.json"
    ))
    .unwrap();
    cases
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["name"] == name)
        .unwrap()["source"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn observe(source: &str, names: &[&str]) -> Vec<Value> {
    let file = "<virtual>/supports.garns";
    let queries: Vec<_> = names.iter().enumerate().map(|(index, name)| {
        let start = source.find(&format!("alias {name} =")).unwrap();
        json!({"index": index, "file": file, "entry_alias": format!("{file}:{start}:name_alias:{name}")})
    }).collect();
    replay_plain(&json!({"observe_selection_decisions": true, "programs": [{
        "files": [{"path": "/virtual/supports.garns", "stable": file, "source": source}], "queries": queries
    }]})).unwrap()
}

fn supports(row: &Value) -> Vec<(&Value, &Value)> {
    let mut result = Vec::new();
    for application in row["observation"]["retained"]["applications"]
        .as_array()
        .unwrap()
    {
        assert_eq!(application["execution_complete"], true);
        for candidate in application["candidates"].as_array().unwrap() {
            for operation in candidate["supports"].as_array().unwrap() {
                result.push((candidate, operation));
            }
        }
    }
    result
}

fn leaves(row: &Value, root: &Value) -> BTreeSet<String> {
    let nodes = row["observation"]["retained"]["recipes"]
        .as_array()
        .unwrap();
    let mut pending = vec![root.as_u64().unwrap() as usize];
    let mut result = BTreeSet::new();
    while let Some(index) = pending.pop() {
        let node = &nodes[index];
        match node["kind"].as_str().unwrap() {
            "closed" => {}
            "input" => {
                result.insert(json!([node["path"], node["facet"]]).to_string());
            }
            "join" => {
                for field in ["left", "right"] {
                    let child = node[field].as_u64().unwrap() as usize;
                    assert!(child < index);
                    pending.push(child);
                }
            }
            _ => panic!("unexpected recipe node"),
        }
    }
    result
}

fn child<'a>(row: &'a Value, operation: &Value) -> &'a Value {
    let edge = &operation["child"];
    assert_eq!(edge["selection_availability"], "retained");
    let index = edge["selection_index"].as_u64().unwrap() as usize;
    let selected = &row["observation"]["retained"]["applications"][index];
    assert_eq!(selected["execution_complete"], true);
    assert_eq!(selected["application"], edge["application"]);
    assert_eq!(
        selected["requirements"]["entry"]["context"]["environment"],
        edge["environment"]
    );
    selected
}

fn unchanged_work(before: &Value, after: &Value) {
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
        "retained_supports",
        "retained_child_requests",
        "retained_publication_rows",
        "support_interface_visits",
        "scheduler",
    ] {
        assert_eq!(
            before["observation"]["work"][field], after["observation"]["work"][field],
            "{field}"
        );
    }
}

#[test]
fn support_snapshots_link_shared_child_and_keep_each_consumers_cause_and_diagnostic() {
    let source = source("shared-child-current-caller");
    let rows = observe(
        &source,
        &["Soft", "SoftPeer", "Hard", "DirectA", "DirectB", "Soft"],
    );
    let final_row = rows.last().unwrap();
    let operations = supports(final_row);
    assert_eq!(operations.len(), 3);
    let child_index = &operations[0].1["child"]["selection_index"];
    let mut outcomes = Vec::new();
    for (_, operation) in operations {
        assert_eq!(operation["operation_ordinal"], 0);
        assert_eq!(&operation["child"]["selection_index"], child_index);
        assert_eq!(
            child(final_row, operation)["requirements"]["entry"]["outcome"],
            "false"
        );
        assert_eq!(operation["child_failure"]["code"], "E_TEMPLATE_REQUIREMENT");
        assert_eq!(
            operation["child_failure"]["source"],
            operation["context"]["source"]
        );
        let cause = leaves(final_row, &operation["cause"]);
        if operation["outcome"] == "false" {
            assert_eq!(cause.len(), 1);
            let value: Value = serde_json::from_str(cause.first().unwrap()).unwrap();
            assert!(value[0][0][1].as_str().unwrap().ends_with(":parameter:X"));
            assert_eq!(value[1], "value");
        } else {
            assert_eq!(operation["outcome"], "hard");
            assert!(cause.is_empty());
        }
        outcomes.push(operation["outcome"].as_str().unwrap());
    }
    outcomes.sort_unstable();
    assert_eq!(outcomes, ["false", "false", "hard"]);
    for (index, alias) in [(3, "DirectA"), (4, "DirectB")] {
        let start = source.find(&format!("alias {alias} =")).unwrap();
        let line = source[..start]
            .bytes()
            .filter(|&byte| byte == b'\n')
            .count()
            + 1;
        assert_eq!(rows[index]["observation"]["outcome"]["line"], line);
    }
    assert_eq!(final_row["observation"]["work"]["entry_requirements"], 1);
    assert_eq!(final_row["observation"]["work"]["retained_supports"], 3);
    unchanged_work(&rows[4], &rows[5]);
    assert!(
        rows.iter()
            .all(|row| row["observation"]["observer_work_unchanged"] == true)
    );
}

#[test]
fn pending_support_retains_operand_context_and_actual_pending_child_without_reexecution() {
    let source = source("pending-child-entry");
    let rows = observe(&source, &["Open", "Yes", "No", "Open"]);
    assert_eq!(rows[0]["observation"]["outcome"]["kind"], "pending");
    assert_eq!(
        rows[1]["observation"]["outcome"]["resolved_identity"][0],
        "<builtin>:0:builtin_type:Text"
    );
    assert_eq!(
        rows[2]["observation"]["outcome"]["resolved_identity"][0],
        "<builtin>:0:builtin_type:Integer"
    );
    let operations = supports(&rows[0]);
    assert_eq!(operations.len(), 1);
    let (candidate, operation) = operations[0];
    assert_eq!(operation["outcome"], "pending");
    assert!(operation["child_failure"].is_null());
    assert!(leaves(&rows[0], &operation["cause"]).is_empty());
    let mut obligation = candidate["obligations"][0].clone();
    assert_eq!(
        obligation.as_object_mut().unwrap().remove("stage"),
        Some(json!("guard"))
    );
    assert_eq!(obligation, operation["context"]);
    let requirement = &child(&rows[0], operation)["requirements"]["entry"];
    assert_eq!(requirement["outcome"], "pending");
    assert_eq!(requirement["obligations"].as_array().unwrap().len(), 1);
    assert_ne!(
        requirement["context"]["source"],
        operation["context"]["source"]
    );
    assert_eq!(supports(&rows[3]).len(), 3);
    unchanged_work(&rows[2], &rows[3]);
    assert!(
        rows.iter()
            .all(|row| row["observation"]["observer_work_unchanged"] == true)
    );
}

#[test]
fn child_entry_cutoff_and_independent_default_failure_are_distinct_support_results() {
    let source = source("child-independent-default");
    let rows = observe(&source, &["No", "Open", "Yes", "Open"]);
    let first = supports(&rows[0]);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].1["outcome"], "false");
    assert!(
        child(&rows[0], first[0].1)["candidates"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(rows[0]["observation"]["work"]["defaults"], 0);
    for row in &rows[1..] {
        assert_eq!(row["observation"]["outcome"]["code"], "E_NAME");
        assert_eq!(row["observation"]["outcome"]["line"], 3);
        for (_, operation) in supports(row) {
            if operation["outcome"] == "hard" {
                assert!(leaves(row, &operation["cause"]).is_empty());
                assert_eq!(operation["child_failure"]["code"], "E_NAME");
                let node = &operation["child_failure"]["source"]["node"];
                assert_eq!(
                    &source[node[1].as_u64().unwrap() as usize..node[2].as_u64().unwrap() as usize],
                    "MissingDefault"
                );
            }
        }
        assert_eq!(row["observation"]["observer_work_unchanged"], true);
    }
    unchanged_work(&rows[2], &rows[3]);
}
