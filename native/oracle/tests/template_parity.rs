use garns_resolver::templates::replay_plain;
use serde_json::json;

fn source_entries(source: &str, names: &[&str]) -> serde_json::Value {
    use garns_resolver::declarations::Core;
    use garns_syntax::{Parser, Value};
    let parser = Parser::embedded().unwrap();
    let (root, _) = parser
        .parse(source)
        .unwrap_or_else(|_| panic!("invalid source fixture"));
    let documents = vec![("/virtual/source.garns".to_owned(), root)];
    let core = Core::new(&parser, &documents).unwrap();
    let queries: Vec<_> = names.iter().enumerate().map(|(index, name)| {
        let (_, symbol) = core.symbols().find(|(_, symbol)| symbol.name == *name).unwrap();
        let start = match symbol.origin.node().unwrap() {
            Value::Tree(tree) => tree.span.unwrap().start.offset,
            Value::Token(token) => token.span.start.offset,
        };
        json!({"index": index, "file": "<virtual>/source.garns", "entry_alias": format!("<virtual>/source.garns:{start}:{}:{name}", symbol.kind().as_str())})
    }).collect();
    json!({"observe_selection_decisions": true, "programs": [{"files": [{"path": "/virtual/source.garns", "stable": "<virtual>/source.garns", "source": source}], "queries": queries}]})
}

fn primary_source(name: &str) -> String {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/template_primary_cases.json"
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

fn pick_record(row: &serde_json::Value) -> &serde_json::Value {
    row["observation"]["retained"]["applications"]
        .as_array()
        .unwrap()
        .iter()
        .find(|application| {
            application["requirements"]["entry"]["context"]["scope"]["owner"]
                .as_str()
                .is_some_and(|owner| owner.ends_with(":module:Pick"))
        })
        .unwrap()
}

#[test]
fn primary_snapshot_distinguishes_absent_unreached_and_evaluated_false() {
    for (case, expected, outcome) in [
        ("primary-only-false", "false", "hard"),
        ("selected-skips-local", "unreached", "success"),
    ] {
        let source = primary_source(case);
        let rows = replay_plain(&source_entries(&source, &["First", "Second"])).unwrap();
        for row in &rows {
            assert_eq!(row["observation"]["observer_work_unchanged"], true);
            assert_eq!(row["observation"]["outcome"]["kind"], outcome);
            let requirements = &pick_record(row)["requirements"];
            assert_eq!(requirements["entry"]["outcome"], "absent");
            assert_eq!(requirements["entry"]["reached"], false);
            assert!(requirements["entry"]["cause"].is_null());
            assert!(requirements["entry"]["context"]["source"].is_null());
            assert_eq!(requirements["fallback"]["outcome"], expected);
            assert_eq!(requirements["fallback"]["reached"], expected == "false");
            assert!(requirements["fallback"]["context"]["source"].is_object());
            assert_eq!(
                requirements["fallback"]["cause"].is_null(),
                expected == "unreached"
            );
        }
        assert_eq!(
            rows[0]["observation"]["work"]["fallback_requirements"],
            rows[1]["observation"]["work"]["fallback_requirements"]
        );
    }
}

#[test]
fn primary_snapshot_observes_every_core_counter_without_changing_work() {
    let rows = replay_plain(&source_entries(
        &primary_source("primary-only-false"),
        &["First", "Second"],
    ))
    .unwrap();
    let expected = [
        "ancestry",
        "bindings",
        "files_linked",
        "lookups",
        "pack_lookups",
        "provenance",
        "specialization_nodes",
    ];
    for row in &rows {
        let observation = &row["observation"];
        let counters = observation["work"]["core"].as_object().unwrap();
        let mut names: Vec<_> = counters.keys().map(String::as_str).collect();
        names.sort_unstable();
        assert_eq!(names, expected);
        assert!(counters.values().all(serde_json::Value::is_u64));
        assert_eq!(observation["observer_work_unchanged"], true);
        let lineage = &pick_record(row)["requirements"]["fallback"]["context"]["scope"]["lineage"];
        assert!(lineage.as_array().unwrap().iter().any(|scope| {
            scope["role"] == "file" && scope["owner"] == "<virtual>/source.garns"
        }));
    }
}

#[test]
fn primary_failure_snapshot_keeps_an_earlier_successful_entry_cause_separate() {
    let rows = replay_plain(&source_entries(
        &primary_source("closed-local-after-true-entry"),
        &["Hard", "Direct", "Hard"],
    ))
    .unwrap();
    for row in &rows {
        assert_eq!(
            row["observation"]["outcome"]["code"],
            "E_TEMPLATE_REQUIREMENT"
        );
        let record = pick_record(row);
        assert_eq!(record["failure_cause"]["kind"], "primary-requirement");
        let nodes = row["observation"]["retained"]["recipes"]
            .as_array()
            .unwrap();
        let entry = &record["requirements"]["entry"];
        let fallback = &record["requirements"]["fallback"];
        assert_eq!(entry["outcome"], "true");
        assert_eq!(fallback["outcome"], "false");
        let entry_cause = &nodes[entry["cause"].as_u64().unwrap() as usize];
        assert_eq!(entry_cause["kind"], "input");
        assert_eq!(entry_cause["facet"], "value");
        assert!(
            entry_cause["path"][0][1]
                .as_str()
                .unwrap()
                .ends_with(":parameter:N")
        );
        assert_eq!(
            nodes[fallback["cause"].as_u64().unwrap() as usize]["kind"],
            "closed"
        );
        assert_eq!(row["observation"]["work"]["entry_requirements"], 1);
        assert_eq!(row["observation"]["work"]["fallback_requirements"], 1);
    }
}

#[test]
fn exhausted_primary_snapshot_retains_both_causes_for_distinct_callers() {
    let rows = replay_plain(&source_entries(
        &primary_source("exhaustion-two-causes"),
        &["CandidateSoft", "PrimarySoft", "Hard", "Direct"],
    ))
    .unwrap();
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(
            row["observation"]["outcome"]["kind"],
            if index < 2 { "success" } else { "hard" }
        );
        let record = pick_record(row);
        assert_eq!(record["failure_cause"]["kind"], "exhaustion-plus-primary");
        let nodes = row["observation"]["retained"]["recipes"]
            .as_array()
            .unwrap();
        let candidate = &record["candidates"][0];
        let fallback = &record["requirements"]["fallback"];
        assert_eq!(candidate["outcome"], "rejected");
        assert_eq!(fallback["outcome"], "false");
        for (recipe, parameter) in [(&candidate["cause"], "A"), (&fallback["cause"], "B")] {
            let cause = &nodes[recipe.as_u64().unwrap() as usize];
            assert_eq!(cause["kind"], "input");
            assert_eq!(cause["facet"], "value");
            assert!(
                cause["path"][0][1]
                    .as_str()
                    .unwrap()
                    .ends_with(&format!(":parameter:{parameter}"))
            );
        }
        assert_eq!(row["observation"]["work"]["fallback_requirements"], 1);
    }
}

#[test]
fn pending_primary_requirement_exports_its_exact_operation_context() {
    let source = primary_source("primary-only-local-pending");
    let rows = replay_plain(&source_entries(&source, &["Open", "Open"])).unwrap();
    for row in &rows {
        assert_eq!(row["observation"]["outcome"]["kind"], "pending");
        let fallback = &pick_record(row)["requirements"]["fallback"];
        assert_eq!(fallback["outcome"], "pending");
        assert_eq!(fallback["reached"], true);
        assert_eq!(fallback["obligations"].as_array().unwrap().len(), 1);
        let mut obligation = fallback["obligations"][0].clone();
        assert_eq!(
            obligation.as_object_mut().unwrap().remove("stage").unwrap(),
            "guard"
        );
        assert_eq!(obligation, fallback["context"]);
        let node = &obligation["source"]["node"];
        assert_eq!(
            &source[node[1].as_u64().unwrap() as usize..node[2].as_u64().unwrap() as usize],
            "evaluate(Flag)"
        );
        assert_eq!(row["observation"]["work"]["fallback_requirements"], 1);
    }
}

#[test]
fn source_snapshots_retain_candidate_causes_and_do_not_invent_historical_contexts() {
    let source = "module Pick[type T] {public alias R = Integer}\nspecialize module Pick[Text] {public alias R = Boolean}\nmodule Test {public alias A = Pick[Integer].R; public alias B = Pick[Text].R}";
    let batch = source_entries(source, &["A", "A", "B"]);
    let rows = replay_plain(&batch).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[0]["observation"]["outcome"]["resolved_identity"][0],
        "<builtin>:0:builtin_type:Integer"
    );
    assert_eq!(
        rows[2]["observation"]["outcome"]["resolved_identity"][0],
        "<builtin>:0:builtin_type:Boolean"
    );
    let first = &rows[0]["observation"];
    assert_eq!(first["execution"], "authored-source-entry");
    assert_eq!(first["context"]["historical_context_replay"], false);
    assert_eq!(first["records_before"], 0);
    assert_eq!(first["records_after"], 1);
    assert_eq!(first["decisions"], rows[1]["observation"]["decisions"]);
    assert_eq!(
        rows[1]["observation"]["records_before"],
        rows[1]["observation"]["records_after"]
    );
    let candidate = &first["decisions"][0]["candidates"][0];
    assert_eq!(candidate["status"], "rejected");
    assert_eq!(candidate["stage"], "pattern");
    assert_eq!(candidate["match_reason"], "value");
    assert!(!candidate["matching_causes"].as_array().unwrap().is_empty());
    assert!(
        candidate["matching_causes"][0]["path"][0][1]
            .as_str()
            .unwrap()
            .contains(":parameter:T")
    );
    assert_eq!(rows, replay_plain(&batch).unwrap());
}

#[test]
fn source_snapshots_preserve_the_same_selection_in_distinct_failure_boundaries() {
    let source = "module Sel[type X, type Y] {}\nspecialize[type Y] module Sel[Integer, Y] {}\nspecialize[type Y] module Sel[Text, Y] {}\nmodule Choose[type M] {public alias R = Integer}\nspecialize[type M] module Choose[M] requires supports(Sel[M, Integer].Key) {public alias R = Text}\nmodule Test {public alias Soft = Choose[Boolean].R; public alias Hard = Sel[Boolean, Integer].Key}";
    for names in [
        ["Soft", "Hard", "Soft", "Hard"],
        ["Hard", "Soft", "Hard", "Soft"],
    ] {
        let rows = replay_plain(&source_entries(source, &names)).unwrap();
        assert_eq!(rows.len(), 4);
        for (name, row) in names.iter().zip(&rows) {
            if *name == "Soft" {
                assert_eq!(row["observation"]["outcome"]["kind"], "success");
                assert_eq!(
                    row["observation"]["outcome"]["resolved_identity"][0],
                    "<builtin>:0:builtin_type:Integer"
                );
            } else {
                assert_eq!(row["observation"]["outcome"]["kind"], "hard");
                assert_eq!(row["observation"]["outcome"]["code"], "E_MEMBER");
            }
        }
        assert_eq!(
            rows[1]["observation"]["decisions"],
            rows[3]["observation"]["decisions"]
        );
    }
}

#[test]
fn source_snapshots_preserve_authoritative_candidate_registration_order() {
    let first = "specialize module Pick[Text] {}\n";
    let second = "specialize module Pick[Boolean] {}\n";
    for candidates in [[first, second], [second, first]] {
        let source = format!(
            "module Pick[type T] {{}}\n{}module Test {{public alias A=Pick[Integer]}}",
            candidates.concat()
        );
        let rows = replay_plain(&source_entries(&source, &["A"])).unwrap();
        let records = rows[0]["observation"]["decisions"][0]["candidates"]
            .as_array()
            .unwrap();
        assert_eq!(records.len(), 2);
        for (ordinal, declaration) in candidates.iter().enumerate() {
            let offset = source.find(declaration).unwrap();
            assert!(
                records[ordinal]["candidate"]
                    .as_str()
                    .unwrap()
                    .starts_with(&format!("<virtual>/source.garns:{offset}:"))
            );
            assert_eq!(records[ordinal]["record_ordinal"], ordinal);
        }
    }
}

#[test]
fn source_observation_requires_an_authored_alias_entry() {
    let mut batch = source_entries("module Test {public alias A=Integer}", &["A"]);
    batch["programs"][0]["queries"][0]
        .as_object_mut()
        .unwrap()
        .remove("entry_alias");
    let rows = replay_plain(&batch).unwrap();
    assert!(rows[0]["unavailable"].is_string());
    assert!(rows[0].get("observation").is_none());
}

#[test]
fn retained_snapshot_preserves_default_facets_and_shares_recipe_nodes_without_work() {
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/template_retained_cases.json"
    ))
    .unwrap();
    let source = cases[0]["source"].as_str().unwrap();
    let rows = replay_plain(&source_entries(source, &["Open", "Yes", "No", "No"])).unwrap();
    assert_eq!(rows[0]["observation"]["outcome"]["kind"], "pending");
    assert_eq!(
        rows[1]["observation"]["outcome"]["resolved_identity"]["constant"]["value"],
        "2"
    );
    assert_eq!(
        rows[2]["observation"]["outcome"]["resolved_identity"]["constant"]["value"],
        "0"
    );
    for row in &rows {
        let observation = &row["observation"];
        assert_eq!(observation["observer_work_unchanged"], true);
        let snapshot = &observation["retained"];
        let nodes = snapshot["recipes"].as_array().unwrap();
        for (index, node) in nodes.iter().enumerate() {
            if node["kind"] == "join" {
                assert!(node["left"].as_u64().unwrap() < index as u64);
                assert!(node["right"].as_u64().unwrap() < index as u64);
            }
        }
        for application in snapshot["applications"].as_array().unwrap() {
            for candidate in application["candidates"].as_array().unwrap() {
                let binding = &candidate["defaults"][0];
                if candidate["outcome"] == "pending" {
                    let obligations = candidate["obligations"].as_array().unwrap();
                    assert_eq!(obligations.len(), 1);
                    assert_eq!(obligations[0]["stage"], "guard");
                    assert_eq!(obligations[0]["scope"]["owner"], candidate["candidate"]);
                    assert_eq!(
                        obligations[0]["scope"]["lineage"][0]["owner"],
                        candidate["candidate"]
                    );
                    assert_eq!(obligations[0]["scope"]["lineage"][0]["role"], "owned");
                    assert_eq!(obligations[0]["environment_layer_order"], "inner-to-outer");
                    assert!(
                        obligations[0]["environment_layers"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|layer| layer["owner"] == candidate["candidate"])
                    );
                    let anchor = &obligations[0]["source"]["node"];
                    let start = anchor[1].as_u64().unwrap() as usize;
                    let end = anchor[2].as_u64().unwrap() as usize;
                    assert!(source[start..end].contains("Flag"));
                    assert!(
                        obligations[0]["environment"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|binding| binding[0]
                                .as_str()
                                .unwrap()
                                .ends_with(":parameter:Next"))
                    );
                }
                assert_eq!(binding["value"]["constant"]["value"], "2");
                let facets = binding["facets"].as_array().unwrap();
                assert_eq!(facets.len(), 6);
                let value_cause = &nodes[facets[0].as_u64().unwrap() as usize];
                assert_eq!(value_cause["kind"], "input");
                assert_eq!(value_cause["facet"], "value");
                assert!(
                    value_cause["path"][0][1]
                        .as_str()
                        .unwrap()
                        .ends_with(":parameter:A")
                );
                for facet in [1, 2, 3, 5] {
                    assert_eq!(
                        facets[1], facets[facet],
                        "closed facets should share their node"
                    );
                    assert_eq!(
                        nodes[facets[facet].as_u64().unwrap() as usize]["kind"],
                        "closed"
                    );
                }
                if candidate["outcome"] == "rejected" {
                    assert_eq!(candidate["stage"], "guard");
                    assert_eq!(candidate["reason"], "guard-false");
                    let cause = &nodes[candidate["cause"].as_u64().unwrap() as usize];
                    assert_eq!(cause["kind"], "input");
                    assert_eq!(cause["facet"], "value");
                    assert!(
                        cause["path"][0][1]
                            .as_str()
                            .unwrap()
                            .ends_with(":parameter:Flag")
                    );
                }
            }
        }
    }
    assert_eq!(
        rows[2]["observation"]["retained"],
        rows[3]["observation"]["retained"]
    );
    for field in [
        "tasks",
        "polls",
        "defaults",
        "admissions",
        "replays",
        "guards",
        "markers",
        "bindings",
    ] {
        assert_eq!(
            rows[2]["observation"]["work"][field],
            rows[3]["observation"]["work"][field]
        );
    }
}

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
    assert_eq!(
        outcomes[0]["result"],
        json!([
            "<virtual>/a.garns:0:module:Box",
            [],
            false,
            [["<virtual>/a.garns:11:parameter:T", integer]],
            [integer],
            null
        ])
    );
    assert!(outcomes[1].get("unavailable").is_some());
}

#[test]
fn replay_separates_existing_setup_errors_from_diagnostics_added_by_a_query() {
    let source = "module F[type T] {} specialize[type X] module F[list[X]] {} specialize[type Y] module F[list[Y]] {} create F[Integer] as x";
    let start = source.find("F[Integer]").unwrap();
    let batch = json!({"programs": [{"files": [{"path": "/virtual/a.garns", "stable": "<virtual>/a.garns", "source": source}], "queries": [{"index": 9, "file": "<virtual>/a.garns", "scope": ["file", "<virtual>/a.garns"], "node": ["type_ref", start, start + "F[Integer]".len()]}]}]});
    let outcomes = replay_plain(&batch).unwrap();
    assert_eq!(outcomes.len(), 2);
    assert_eq!(
        outcomes[0]["diagnostics"][0][0],
        "E_DUPLICATE_SPECIALIZATION"
    );
    assert_eq!(outcomes[1]["index"], 9);
    assert!(outcomes[1]["result"].is_array());
    assert_eq!(outcomes[1]["diagnostics"], json!([]));
}
