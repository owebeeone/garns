//! The source marker, row and endpoint bindings travel together in the graph.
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

const LINKS: &str = "world App {
    record Item {id:Integer}
    resource Items of Item {identity(id) supplied}
    record Link {item:optional identity[Items] deletion cascade}
    keyless resource Links of Link {}
    query related() {from Items as i where exists Links l where l.item == i}
} create App as app build mainBuild {world app}";

#[test]
fn keyless_marker_preserves_nullable_endpoint_and_deletion() {
    let live = resolve(LINKS);
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        assert_eq!(graph.to_json().unwrap(), text);
        let world = graph.worlds().next().unwrap();
        let links = world.find(&["Links".into()]).unwrap();
        assert!(links.is_keyless());
        assert_eq!(
            links.constraints().unwrap()[0].text.as_deref(),
            Some("keyless")
        );
        assert_eq!(links.identity_paths(), None);
        let items = world.find(&["Items".into()]).unwrap();
        assert!(!items.is_keyless());
        let field = links.resource_fields().unwrap().next().unwrap();
        assert!(field.relationship_optional());
        assert_eq!(field.deletion(), Some("cascade"));
        assert_eq!(
            field.relationship_target().unwrap().identity(),
            items.identity()
        );
        assert_eq!(
            links.row_type().unwrap().identity(),
            world.find(&["Link".into()]).unwrap().identity()
        );
    }
}

fn reject(value: Value) {
    assert_eq!(
        ResolvedGraph::from_json(&value.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn import_rejects_missing_marker_and_invented_or_incoming_identity() {
    let original: Value = serde_json::from_str(&resolve(LINKS).to_json().unwrap()).unwrap();
    for change in ["text", "span", "strip", "paths", "empty", "incoming"] {
        let mut graph = original.clone();
        let nodes = graph["nodes"].as_object_mut().unwrap();
        let key = |name: &str| {
            nodes
                .iter()
                .find(|(_, v)| v["name"] == name)
                .unwrap()
                .0
                .clone()
        };
        let (items, links) = (key("Items"), key("Links"));
        let marker = nodes
            .iter()
            .find(|(_, v)| v["kind"] == "KW_KEYLESS")
            .unwrap()
            .0
            .clone();
        match change {
            "text" => nodes.get_mut(&marker).unwrap()["text"] = "resource".into(),
            "span" => nodes.get_mut(&marker).unwrap()["origin"]["end_column"] = 99.into(),
            "strip" => {
                let empty = nodes[&items]["details"]["constraints"].clone();
                nodes.get_mut(&links).unwrap()["details"]["constraints"] = empty;
                nodes.remove(&marker);
            }
            "paths" => {
                nodes.get_mut(&links).unwrap()["details"]["identity_paths"] = json!([["item"]])
            }
            "empty" => nodes.get_mut(&links).unwrap()["details"]["identity_paths"] = json!([]),
            "incoming" => {
                let identity = key("identity");
                let args = nodes[&identity]["arguments"]["ref"]
                    .as_str()
                    .unwrap()
                    .to_owned();
                nodes.get_mut(&args).unwrap()["representation"]["items"][0]["ref"] =
                    links.clone().into();
                let field = nodes
                    .values_mut()
                    .find(|v| v["view"] == "relationship")
                    .unwrap();
                field["details"]["target"]["ref"] = links.into();
            }
            _ => unreachable!(),
        }
        reject(graph);
    }
}

#[test]
fn keyless_row_cannot_be_swapped_between_instantiations() {
    let live = resolve(
        "module Data[type T] {
        public record Entry {note:T}
        public keyless resource Entries of Entry {}
    }
    world App {create Data[Text] as left create Data[Integer] as right}
    create App as app build mainBuild {world app}",
    );
    let text = live.to_json().unwrap();
    let graph = ResolvedGraph::from_json(&text).unwrap();
    let world = graph.worlds().next().unwrap();
    for (instance, ty) in [("left", "Text"), ("right", "Integer")] {
        let member = world.find(&[instance.into(), "Entries".into()]).unwrap();
        assert!(member.is_keyless());
        assert_eq!(
            member
                .resource_fields()
                .unwrap()
                .next()
                .unwrap()
                .declared_type()
                .unwrap()
                .name(),
            ty
        );
    }
    let mut doc: Value = serde_json::from_str(&text).unwrap();
    let nodes = doc["nodes"].as_object_mut().unwrap();
    let mut resources = nodes.values_mut().filter(|n| n["view"] == "resource");
    let a = resources.next().unwrap();
    let b = resources.next().unwrap();
    for key in ["row_type", "fields"] {
        a["details"][key] = b["details"][key].clone();
    }
    reject(doc);
}

const WRITES: &str = r#"world App {
    record Entry {label:Text}
    keyless resource Entries of Entry {}
    keyless resource Others of Entry {}
    operation add() { effects { new Entries {label="a"} new Entries {label="a"} } }
    operation change(previous:Text) { effects { set Entries where row.label==previous {label="b"} } }
    operation discard(previous:Text) { effects { remove Entries where row.label==previous } }
} create App as app build mainBuild {world app}"#;

#[test]
fn duplicate_appends_and_filtered_updates_keep_their_own_targets() {
    let live = resolve(WRITES);
    let text = live.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
    let doc: Value = serde_json::from_str(&text).unwrap();
    let nodes = doc["nodes"].as_object().unwrap();
    assert_eq!(
        nodes
            .values()
            .filter(|n| n["syntax_kind"] == "new_effect")
            .count(),
        2
    );
    let resource = |name: &str| {
        nodes
            .iter()
            .find(|(_, v)| v["name"] == name)
            .unwrap()
            .0
            .clone()
    };
    let (entries, others) = (resource("Entries"), resource("Others"));
    let targets = nodes
        .iter()
        .filter(|(_, v)| v["name_details"]["referenced_declaration"]["ref"] == entries)
        .collect::<Vec<_>>();
    assert_eq!(targets.len(), 4);
    assert_eq!(
        nodes.values().filter(|n| n["kind"] == "KW_WHERE").count(),
        2
    );
    for (id, _) in targets {
        let mut altered = doc.clone();
        altered["nodes"][id]["name_details"]["referenced_declaration"]["ref"] =
            others.clone().into();
        reject(altered);
    }
    assert_eq!(
        nodes.values().filter(|n| n["view"] == "projection").count(),
        2
    );
    for (id, n) in nodes {
        if n["view"] == "projection" {
            let mut altered = doc.clone();
            altered["nodes"][id]["projection"]["resource"]["ref"] = others.clone().into();
            reject(altered);
        }
        if n["kind"] == "KW_WHERE" {
            let mut altered = doc.clone();
            altered["nodes"][id]["text"] = "other".into();
            reject(altered);
        }
    }
}

#[test]
fn stripped_owner_cannot_redirect_an_append_update_or_removal_to_a_keyed_resource() {
    let source = WRITES
        .replace(
            "keyless resource Others of Entry {}",
            "resource Others of Entry {identity(label) supplied}",
        )
        // A genuine keyed constructor uses a structural name child.
        .replace(
            "operation add() { effects {",
            r#"operation add() { effects { new Others {label="b"}"#,
        )
        .replace("row.label==previous", "true");
    let text = resolve(&source).to_json().unwrap();
    ResolvedGraph::from_json(&text).unwrap();
    let graph: Value = serde_json::from_str(&text).unwrap();
    let nodes = graph["nodes"].as_object().unwrap();
    let key = |name: &str| nodes.iter().find(|(_, n)| n["name"] == name).unwrap().0;
    let (entries, others) = (key("Entries"), key("Others"));
    let mut changes = 0;
    for (id, node) in nodes {
        if node["name_details"]["referenced_declaration"]["ref"] != *entries {
            continue;
        }
        let parts = &nodes[node["children"]["ref"].as_str().unwrap()]["representation"]["items"];
        let child = parts[0]["ref"].as_str().unwrap();
        assert_eq!(nodes[child]["syntax_kind"], "name");
        let mut altered = graph.clone();
        altered["nodes"][id]["name_details"]["referenced_declaration"]["ref"] =
            others.clone().into();
        let owner = &mut altered["nodes"][child];
        owner["view"] = "structural".into();
        assert!(
            owner
                .as_object_mut()
                .unwrap()
                .remove("name_details")
                .is_some()
        );
        reject(altered);
        changes += 1;
    }
    assert_eq!(changes, 4);
}

#[test]
fn grouped_filtered_targets_preserve_the_checked_resource() {
    for spelling in ["(Entries)", "(((Entries)))"] {
        let source = WRITES.replace("Entries where", &format!("{spelling} where"));
        let text = resolve(&source).to_json().unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
            text
        );
    }
}
