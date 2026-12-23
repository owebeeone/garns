//! Nominal enum declarations and variant references.
use garns_resolver::resolved_graph::{ResolvedGraph, resolve_application_program};
use garns_syntax::Parser;
use serde_json::{Value, json};

fn resolve(source: &str) -> ResolvedGraph {
    let parser = Parser::embedded().unwrap();
    resolve_application_program(
        &parser,
        &[("main.garns".into(), source.into())],
        "main.garns",
        128,
    )
    .unwrap()
}

const APP: &str = "world App {
    enum Stage {Zulu, Alpha, low-case}
    record Item {id:Integer stage:Stage}
    resource Items of Item {identity(id) supplied}
} create App as app build mainBuild {world app}";

#[test]
fn ordered_variants() {
    let live = resolve(APP);
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        assert_eq!(graph.to_json().unwrap(), text);
        let world = graph.worlds().next().unwrap();
        let stage = world.find(&["Stage".into()]).unwrap();
        assert_eq!(stage.fields().unwrap().len(), 0);
        assert_eq!(
            stage
                .variants()
                .unwrap()
                .map(|v| v.name().to_owned())
                .collect::<Vec<_>>(),
            ["Zulu", "Alpha", "low-case"]
        );
        let field = world.find(&["Item".into(), "stage".into()]).unwrap();
        assert_eq!(field.declared_type().unwrap().identity(), stage.identity());
    }
}

#[test]
fn selected_references() {
    let source = APP.replace("stage:Stage", "stage:optional[Stage]").replace(
        "} create App",
        "
        query active() {from Items as i where i.stage == Stage.Alpha}
        operation add() {effects {new Items {id=1,stage=Stage.Zulu}}}
    } create App",
    );
    let graph = resolve(&source);
    let text = graph.to_json().unwrap();
    let data: Value = serde_json::from_str(&text).unwrap();
    let nodes = data["nodes"].as_object().unwrap();
    let key = |name: &str| nodes.iter().find(|(_, n)| n["name"] == name).unwrap().0;
    for (name, other) in [("Alpha", "Zulu"), ("Zulu", "Alpha")] {
        let (id, expression) = nodes
            .iter()
            .find(|(_, n)| n["name_details"]["referenced_declaration"]["ref"] == *key(name))
            .unwrap();
        assert_eq!(expression["result_type"]["ref"], *key("Stage"));
        let mut broken = data.clone();
        broken["nodes"][id]["name_details"]["referenced_declaration"] = json!({"ref":key(other)});
        reject(broken);
        let mut broken = data.clone();
        broken["nodes"][id]["result_type"] = json!({"ref":key("Item")});
        reject(broken);
        let mut broken = data.clone();
        let value = &mut broken["nodes"][id];
        value["view"] = "structural".into();
        value.as_object_mut().unwrap().remove("name_details");
        value["result_type"] = Value::Null;
        reject(broken);
    }
    ResolvedGraph::from_json(&text).unwrap();
}

#[test]
fn selected_instances() {
    let graph = resolve(
        "module Data[type T] {public enum Stage {Zulu, Alpha} public record Row {key:T stage:Stage} keyless resource Rows of Row {} operation add(x:T){effects {new Rows {key=x,stage=Stage.Zulu}}}} world App {public create Data[Text] as left public create Data[Text] as right} create App as app build mainBuild {world app}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let mut variants = Vec::new();
        for prefix in ["left", "right"] {
            let stage = world.find(&[prefix.into(), "Stage".into()]).unwrap();
            let row = world.find(&[prefix.into(), "Row".into()]).unwrap();
            assert_eq!(
                row.fields()
                    .unwrap()
                    .last()
                    .unwrap()
                    .declared_type()
                    .unwrap()
                    .identity(),
                stage.identity()
            );
            variants.push(stage.variants().unwrap().next().unwrap().identity());
        }
        assert_ne!(variants[0], variants[1]);
    }
    let document: Value = serde_json::from_str(&text).unwrap();
    let nodes = document["nodes"].as_object().unwrap();
    let linked: Vec<_> = nodes
        .iter()
        .filter(|(_, expr)| {
            expr["name_details"]["referenced_declaration"]["ref"]
                .as_str()
                .is_some_and(|key| nodes[key]["name"] == "Zulu")
        })
        .collect();
    assert_eq!(linked.len(), 2);
    let mut redirected = document.clone();
    for key in ["name_details", "result_type"] {
        redirected["nodes"][linked[0].0][key] = linked[1].1[key].clone();
    }
    reject(redirected);
    let mut swapped = document.clone();
    let first = linked[0].1["result_type"]["ref"].as_str().unwrap();
    let second = linked[1].1["result_type"]["ref"].as_str().unwrap();
    swapped["nodes"][first]["details"]["variants"] = nodes[second]["details"]["variants"].clone();
    swapped["nodes"][second]["details"]["variants"] = nodes[first]["details"]["variants"].clone();
    reject(swapped);
}

fn reject(graph: Value) {
    assert_eq!(
        ResolvedGraph::from_json(&graph.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn reject_malformed_membership() {
    let source = APP.replace("record Item", "enum Other {Alpha,Bravo} record Item");
    let data: Value = serde_json::from_str(&resolve(&source).to_json().unwrap()).unwrap();
    let nodes = data["nodes"].as_object().unwrap();
    let key = |name: &str| nodes.iter().find(|(_, n)| n["name"] == name).unwrap().0;
    let stage = key("Stage");
    let members = &nodes[stage]["details"]["variants"];
    let sequence = members["ref"].as_str().unwrap();
    for change in [
        "absent",
        "foreign",
        "duplicate",
        "unordered",
        "record",
        "nonmember",
        "type",
    ] {
        let mut graph = data.clone();
        let items = graph["nodes"][sequence]["representation"]["items"]
            .as_array_mut()
            .unwrap();
        match change {
            "absent" => {
                graph["nodes"][stage]["details"]
                    .as_object_mut()
                    .unwrap()
                    .remove("variants");
            }
            "foreign" => {
                items[0] = json!({"ref":key("Bravo")});
            }
            "duplicate" => {
                items[0] = items[1].clone();
            }
            "unordered" => items.swap(0, 1),
            "record" => {
                graph["nodes"][key("Item")]["details"]["variants"] = members.clone();
            }
            "nonmember" => {
                items[0] = json!({"ref":key("stage")});
            }
            "type" => {
                graph["nodes"][key("stage")]["details"]["declared_type"] =
                    json!({"ref":key("Zulu")});
            }
            _ => unreachable!(),
        }
        reject(graph);
    }
}

#[test]
fn singleton_guard_keeps_checked_variant() {
    let graph = resolve(
        "world W {enum E {a} type U=ExactNumber|E intent V:U requires $==E.a or ($>0 and $%0.01==0)} create W as w build mainBuild {world w}",
    );
    let text = graph.to_json().unwrap();
    let data: Value = serde_json::from_str(&text).unwrap();
    let nodes = data["nodes"].as_object().unwrap();
    let key = |name: &str| nodes.iter().find(|(_, n)| n["name"] == name).unwrap().0;
    let (id, path) = nodes
        .iter()
        .find(|(_, n)| n["syntax_kind"] == "path")
        .unwrap();
    assert_eq!(
        path["name_details"]["referenced_declaration"]["ref"],
        *key("a")
    );
    assert_eq!(path["result_type"]["ref"], *key("E"));
    ResolvedGraph::from_json(&text).unwrap();
    let mut broken = data.clone();
    broken["nodes"][id]["name_details"]["referenced_declaration"] = json!({"ref":key("E")});
    reject(broken);
}
