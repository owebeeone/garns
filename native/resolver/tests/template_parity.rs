use garns_resolver::templates::replay_plain;
use serde_json::json;

#[test]
fn native_replay_preserves_the_query_denominator_and_emits_bound_identities() {
    let source = "module Box[type T] {} create Box[Integer] as x";
    let start = source.find("Box[Integer]").unwrap();
    let query = json!({"index": 5, "file": "<virtual>/a.garns", "scope": ["file", "<virtual>/a.garns"], "node": ["type_ref", start, start + "Box[Integer]".len()]});
    let mut absent = query.clone();
    absent["index"] = json!(6);
    absent["scope"] = json!(["members", "missing owner"]);
    let batch = json!({"programs": [{"files": [{"path": "/virtual/a.garns", "stable": "<virtual>/a.garns", "source": source}], "queries": [query, absent]}]});
    let outcomes = replay_plain(&batch).unwrap();
    assert_eq!(outcomes.len(), 2);
    let integer = json!(["<builtin>:0:builtin_type:Integer", [], false, [], [], null]);
    assert_eq!(outcomes[0]["result"], json!(["<virtual>/a.garns:0:module:Box", [], false,
        [["<virtual>/a.garns:11:parameter:T", integer]], [integer], null]));
    assert!(outcomes[1].get("unavailable").is_some());
}

#[test]
fn replay_separates_existing_setup_errors_from_diagnostics_added_by_a_query() {
    let source = "module F[type T] {} specialize[type X] module F[list[X]] {} specialize[type Y] module F[list[Y]] {} create F[Integer] as x";
    let start = source.find("F[Integer]").unwrap();
    let batch = json!({"programs": [{"files": [{"path": "/virtual/a.garns", "stable": "<virtual>/a.garns", "source": source}], "queries": [{"index": 9, "file": "<virtual>/a.garns", "scope": ["file", "<virtual>/a.garns"], "node": ["type_ref", start, start + "F[Integer]".len()]}]}]});
    let outcomes = replay_plain(&batch).unwrap();
    assert_eq!(outcomes.len(), 2);
    assert_eq!(outcomes[0]["diagnostics"][0][0], "E_DUPLICATE_SPECIALIZATION");
    assert_eq!(outcomes[1]["index"], 9);
    assert!(outcomes[1]["result"].is_array());
    assert_eq!(outcomes[1]["diagnostics"], json!([]));
}
