use garns_resolver::declarations::{Core, kinds::Kind};
use garns_resolver::templates::replay_plain;
use garns_syntax::{Parser, Value};
use serde_json::{Value as Json, json};

fn batch(source: &str) -> Json {
    let parser = Parser::embedded().unwrap();
    let (root, _) = parser
        .parse(source)
        .unwrap_or_else(|_| panic!("invalid source"));
    let documents = vec![("<virtual>/test.garns".to_owned(), root)];
    let core = Core::new(&parser, &documents).unwrap();
    let (_, caller) = core
        .symbols()
        .find(|(_, symbol)| symbol.kind() == Kind::Instance)
        .unwrap();
    let Value::Tree(tree) = caller.origin.node().unwrap() else {
        panic!("creation must be a parsed declaration");
    };
    json!({"observe_selection_decisions": true, "programs": [{
        "files": [{"path": "<virtual>/test.garns", "stable": "<virtual>/test.garns", "source": source}],
        "queries": [{"index": 0, "entry_create": format!("<virtual>/test.garns:{}:instance:{}", tree.span.unwrap().start.offset, caller.name)}]
    }]})
}

#[test]
fn historical_create_targets_derive_context_and_apply_omitted_defaults() {
    for (source, offset, target, selected) in [
        (
            "module F[type T=Text]; specialize module F[Text] {} create F as x",
            52,
            json!(["type_ref", 59, 60]),
            23,
        ),
        (
            "module F[type T]; specialize module F[Text] {} create F[Text] as ok",
            47,
            json!(["type_ref", 54, 61]),
            18,
        ),
        (
            "module M[type T] {} specialize module M[Text] {} export create M[Text] as x",
            56,
            json!(["type_ref", 63, 70]),
            20,
        ),
    ] {
        let rows = replay_plain(&batch(source)).unwrap();
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert!(row.get("unavailable").is_none(), "{row}");
        let operation = &row["observation"]["historical_operation"];
        assert_eq!(operation["target"]["node"], target);
        assert_eq!(
            operation["target"]["scope"],
            json!(["file", "<virtual>/test.garns"])
        );
        assert_eq!(operation["context"]["env"], json!([]));
        assert_eq!(operation["context"]["frames"][0][1], json!([]));
        assert!(
            operation["context"]["frames"][0][0]
                .as_str()
                .unwrap()
                .starts_with(&format!("<virtual>/test.garns:{offset}:instance:"))
        );
        assert_eq!(row["observation"]["outcome"]["kind"], "success");
        assert!(
            row["result"][0]
                .as_str()
                .unwrap()
                .starts_with(&format!("<virtual>/test.garns:{selected}:module:"))
        );
        assert_eq!(row["result"][4][0][0], "<builtin>:0:builtin_type:Text");
        assert_eq!(row["observation"]["observer_work_unchanged"], true);
        assert_eq!(
            row["observation"]["retained"]["applications"]
                .as_array()
                .unwrap()
                .len(),
            usize::from(!source.contains("=Text"))
        );
    }
}

#[test]
fn historical_adapter_refuses_context_effects_outside_its_source_proof() {
    for source in [
        "module F[type T] {public type R=Missing} specialize module F[Text] {} create F[Text] as x",
        "module F[type T] {public type Integer=Integer} specialize module F[Text] {} create F[Text] as x",
        "module F[type T] {public type T=T} specialize module F[Text] {} create F[Text] as x",
        "module Integer {} module F[type T] {} create F[Text] as x",
        "module list[type T] {} module F[type T] {} create F[Text] as x",
        "module F[type Text] {} create F[Integer] as x",
        "module F[type T] {} specialize[type list] module F[list] {} create F[Text] as x",
        "module F[type T] {} specialize module F[Text] requires evaluate(true) {} create F[Text] as x",
        "module F[type T] {} specialize[type U] module F[U.Member] {} create F[Text] as x",
        "module F[type T:Integer] {} create F[Integer] as x",
        "module F[type T=Missing] {} create F as x",
        "module F[type T] {} create F[Text] as x create F[Text] as y",
        "module F[type T] {} module C {create F[Text] as x}",
    ] {
        let rows = replay_plain(&batch(source)).unwrap();
        let row = rows.iter().find(|row| row.get("index").is_some()).unwrap();
        assert!(row["unavailable"].as_str().is_some(), "{source}: {row}");
        assert!(row.get("observation").is_none());
    }
    let mut wrong = batch("module F[type T] {} create F[Text] as x");
    wrong["programs"][0]["queries"][0]["entry_create"] = json!("<virtual>/test.garns:0:module:F");
    assert!(replay_plain(&wrong).unwrap()[0]["unavailable"].is_string());
}

#[test]
fn structured_historical_candidates_keep_registration_order_and_capture_paths() {
    for (source, winner, candidates) in [
        (
            "module F[type T]; specialize[type V] module F[list[V]] {} specialize module F[list[Text]] {} create F[list[Text]] as x",
            58,
            [18, 58],
        ),
        (
            "module F[type T]; specialize module F[list[Text]] {} specialize[type V] module F[list[V]] {} create F[list[Text]] as x",
            18,
            [18, 53],
        ),
    ] {
        let rows = replay_plain(&batch(source)).unwrap();
        let row = &rows[0];
        assert_eq!(row["observation"]["observer_work_unchanged"], true);
        assert_eq!(
            row["result"][0],
            format!("<virtual>/test.garns:{winner}:module:F")
        );
        assert_eq!(row["result"][4][0][0], "<builtin>:0:builtin_type:list");
        let record = row["observation"]["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|record| record["primary"] == "<virtual>/test.garns:0:module:F")
            .unwrap();
        for (ordinal, offset) in candidates.iter().enumerate() {
            let candidate = &record["candidates"][ordinal];
            assert_eq!(
                candidate["candidate"],
                format!("<virtual>/test.garns:{offset}:module:F")
            );
            assert_eq!(candidate["record_ordinal"], ordinal);
            assert_eq!(candidate["status"], "viable");
            assert_eq!(candidate["needed_for_choice"], *offset == winner);
        }
        let capture = record["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|candidate| candidate["captures"].as_array().unwrap().len() == 1)
            .unwrap();
        assert_eq!(
            capture["captures"][0]["path"],
            json!([
                ["root", "<virtual>/test.garns:9:parameter:T"],
                ["argument", 0]
            ])
        );
        assert!(
            row["observation"]["retained"]["applications"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn historical_partial_reference_keeps_actual_capture_and_repeated_site_witnesses() {
    let source = "module F[type A,type B]; specialize[type T] module F[list[T],T] {public type Result=T} create F[list[Text],Text] as a";
    let rows = replay_plain(&batch(source)).unwrap();
    let row = &rows[0];
    let text = json!(["<builtin>:0:builtin_type:Text", [], false, [], [], null]);
    assert_eq!(
        row["result"][3],
        json!([["<virtual>/test.garns:36:parameter:T", text]])
    );
    let record = row["observation"]["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["primary"] == "<virtual>/test.garns:0:module:F")
        .unwrap();
    assert_eq!(record["application"][3].as_array().unwrap().len(), 3);
    let causes = record["candidates"][0]["matching_causes"]
        .as_array()
        .unwrap();
    for path in [
        json!([
            ["root", "<virtual>/test.garns:9:parameter:A"],
            ["argument", 0]
        ]),
        json!([["root", "<virtual>/test.garns:16:parameter:B"]]),
    ] {
        assert!(
            causes
                .iter()
                .any(|cause| cause["path"] == path && cause["facet"] == "value")
        );
    }
    assert_eq!(
        row["observation"]["historical_operation"]["unexecuted"],
        json!(["component-creation", "body-traversal"])
    );
}
