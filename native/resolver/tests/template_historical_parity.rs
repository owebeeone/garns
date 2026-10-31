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
        "module F[type T] {public type R=T} specialize module F[Text] {} create F[Text] as x",
        "module F[type T] {} specialize module F[Text] requires evaluate(true) {} create F[Text] as x",
        "module F[type T] {} specialize[type U] module F[list[U]] {} create F[list[Text]] as x",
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
