//! Empty structural types in application bindings survive transport as types.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;
use serde_json::{Value, json};

fn graph(arg: &str) -> String {
    let parser = Parser::embedded().unwrap();
    let source = format!(
        "module M[type T] {{}} world W {{public create M[{arg}] as x public create M[{arg}] as y}} create W as w build mainBuild {{world w}}"
    );
    let docs = ApplicationDocuments::parse(&parser, &[("main".into(), source)]).unwrap();
    docs.checked_graph("main", 128).unwrap().to_json().unwrap()
}

#[test]
fn empty_shape_has_one_stable_type_identity() {
    let text = graph("{}");
    let imported = ResolvedGraph::from_json(&text).unwrap();
    assert_eq!(imported.to_json().unwrap(), text);
    let doc: Value = serde_json::from_str(&text).unwrap();
    let nodes = doc["nodes"].as_object().unwrap();
    let shapes: Vec<_> = nodes
        .iter()
        .filter(|(_, node)| node["name"] == "{}")
        .collect();
    assert_eq!(shapes.len(), 1);
    let (id, shape) = shapes[0];
    assert_eq!(shape["kind"], "builtin_type");
    assert_eq!(shape["path"], json!(["{}"]));
    assert!(shape["origin"].is_null());
    assert!(nodes.values().any(|n| {
        n["name"] == "M"
            && nodes[n["arguments"]["ref"].as_str().unwrap()]["representation"]["items"]
                == json!([{"ref":id}])
    }));
}

#[test]
fn empty_shape_cannot_be_applied_or_owned() {
    for (ty, name, path) in [
        ("list[Text]", "list", json!(["{}"])),
        ("Text", "Text", json!(["M", "{}"])),
    ] {
        let source = graph(ty);
        ResolvedGraph::from_json(&source).unwrap();
        let mut doc: Value = serde_json::from_str(&source).unwrap();
        let nodes = doc["nodes"].as_object().unwrap();
        let (target, _) = nodes
            .iter()
            .find(|(_, v)| {
                v["name"] == name
                    && (name != "list"
                        || nodes[v["arguments"]["ref"].as_str().unwrap()]["length"] == "1")
            })
            .unwrap();
        let target = target.clone();
        let built = &mut doc["nodes"][&target];
        built["name"] = json!("{}");
        built["path"] = path;
        assert!(ResolvedGraph::from_json(&doc.to_string()).is_err());
    }
}
