//! Concrete row identity is determined by the application and provider.
use garns_resolver::resolved_graph::{ResolvedGraph, resolve_application_program};
use garns_syntax::Parser;

fn graph(prefix: &str, body: &str) -> ResolvedGraph {
    let parser = Parser::embedded().unwrap();
    let source =
        format!("{prefix} world App {{ {body} }} create App as app build mainBuild {{world app}}");
    resolve_application_program(&parser, &[("main.garns".into(), source)], "main.garns", 128)
        .unwrap()
}

fn both(graph: ResolvedGraph) -> [ResolvedGraph; 2] {
    let text = graph.to_json().unwrap();
    let restored = ResolvedGraph::from_json(&text).unwrap();
    assert_eq!(restored.to_json().unwrap(), text);
    [graph, restored]
}

#[test]
fn concrete_record_applications_keep_distinct_fields() {
    let text = "resource Rows of R[Text] {identity(id) supplied unique(id)}";
    let integer = "resource Nums of R[Integer] {identity(id) supplied}";
    for (a, b) in [(text, integer), (integer, text)] {
        let body = format!(
            "record R[type T] {{id:T}} {a} {b} resource More of R[Text] {{identity(id) supplied}} query q(){{select {{Rows}}}}"
        );
        for g in both(graph("", &body)) {
            let world = g.worlds().next().unwrap();
            let row = |name: &str| world.find(&[name.into()]).unwrap().row_type().unwrap();
            let (s, n) = (row("Rows"), row("Nums"));
            assert_ne!(s.identity(), n.identity());
            assert_eq!(s.identity(), row("More").identity());
            let field = |r: &garns_resolver::resolved_graph::Declaration| {
                r.fields().unwrap().next().unwrap()
            };
            let family = world.find(&["R".into()]).unwrap();
            assert_eq!(field(&family).declared_type().unwrap().name(), "T");
            assert_ne!(family.identity(), s.identity());
            assert_eq!(field(&s).declared_type().unwrap().name(), "Text");
            assert_eq!(field(&n).declared_type().unwrap().name(), "Integer");
            assert_ne!(field(&s).identity(), field(&n).identity());
        }
    }
}

#[test]
fn provider_records_are_shared_only_with_their_own_instance() {
    let prefix = "module Data {public record R {id:Text}} create Data as d create Data as e";
    let body = "record S {id:Text other:d.R} resource Rows of d.R {identity(id) supplied unique(id)} resource More of e.R {identity(id) supplied} resource Local of S {identity(id) supplied} query q(){select {Rows}}";
    for g in both(graph(prefix, body)) {
        let world = g.worlds().next().unwrap();
        let row = |name: &str| world.find(&[name.into()]).unwrap().row_type().unwrap();
        let (d, e) = (row("Rows"), row("More"));
        assert_eq!(d.path(), ["d", "R"]);
        assert_eq!(e.path(), ["e", "R"]);
        assert_ne!(d.identity(), e.identity());
        let other = row("Local").fields().unwrap().nth(1).unwrap();
        assert_eq!(other.declared_type().unwrap().identity(), d.identity());
        assert_eq!(
            d.fields()
                .unwrap()
                .next()
                .unwrap()
                .declared_type()
                .unwrap()
                .name(),
            "Text"
        );
    }
}

#[test]
fn checked_typed_identity_has_no_invented_field_path() {
    for g in both(graph(
        "",
        "record R {id:Text} resource Rows of R {identity Text}",
    )) {
        let rows = g.worlds().next().unwrap().find(&["Rows".into()]).unwrap();
        assert!(!rows.is_keyless());
        assert_eq!(rows.identity_paths(), None);
        assert_eq!(rows.resource_fields().unwrap().next().unwrap().name(), "id");
        assert_eq!(rows.constraints().unwrap()[0].kind, "identity_clause");
    }
}

#[test]
fn applied_constructors_reference_the_checked_provider_record() {
    let prefix =
        "module Data {public record R {id:Text} public record G[type T] {item:T}} create Data as d";
    let body = "record Local {items:list[d.R] other:list[d.G[Integer]]}";
    for g in both(graph(prefix, body)) {
        let world = g.worlds().next().unwrap();
        let row = world.find(&["Local".into()]).unwrap();
        let fields = row.fields().unwrap();
        for (field, (name, scalar)) in fields.zip([("R", "Text"), ("G", "Integer")]) {
            let ty = field.declared_type().unwrap();
            let item = ty.arguments().next().unwrap().declaration().unwrap();
            assert_eq!(item.path(), ["d", name]);
            assert_eq!(
                item.fields()
                    .unwrap()
                    .next()
                    .unwrap()
                    .declared_type()
                    .unwrap()
                    .name(),
                scalar
            );
        }
    }
}

#[test]
fn uncreated_modules_keep_their_lexical_record_owner() {
    let prefix = "module Data { public record Row {id:Text} }";
    let body = "record Local {other:Data.Row items:list[Data.Row]} resource Rows of Data.Row {identity(id) supplied}";
    for g in both(graph(prefix, body)) {
        let world = g.worlds().next().unwrap();
        let row = world.find(&["Rows".into()]).unwrap().row_type().unwrap();
        assert_eq!(row.path(), ["Data", "Row"]);
        let local = world.find(&["Local".into()]).unwrap();
        let mut fields = local.fields().unwrap();
        assert_eq!(
            fields.next().unwrap().declared_type().unwrap().identity(),
            row.identity()
        );
        let list = fields.next().unwrap().declared_type().unwrap();
        assert_eq!(
            list.arguments()
                .next()
                .unwrap()
                .declaration()
                .unwrap()
                .identity(),
            row.identity()
        );
    }
}

#[test]
fn child_provider_requires_the_actual_creation_marker() {
    let prefix = "module Data {public record R {id:Text}}";
    let body = "create Data as d record S {other:d.R} resource Rows of d.R {identity(id) supplied}";
    for g in both(graph(prefix, body)) {
        let world = g.worlds().next().unwrap();
        let row = world.find(&["Rows".into()]).unwrap().row_type().unwrap();
        let local = world.find(&["S".into()]).unwrap();
        assert_eq!(row.path(), ["app", "d", "R"]);
        assert_eq!(
            local
                .fields()
                .unwrap()
                .next()
                .unwrap()
                .declared_type()
                .unwrap()
                .identity(),
            row.identity()
        );
    }
}

fn reject(doc: serde_json::Value) {
    assert_eq!(
        ResolvedGraph::from_json(&doc.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn typed_identity_rejects_mixed_or_malformed_clauses() {
    let live = graph("", "record R {id:Text} resource Rows of R {identity Text}");
    let original: serde_json::Value = serde_json::from_str(&live.to_json().unwrap()).unwrap();
    for case in ["paths", "keyword", "name"] {
        let mut doc = original.clone();
        let nodes = doc["nodes"].as_object_mut().unwrap();
        match case {
            "paths" => {
                nodes.values_mut().find(|n| n["name"] == "Rows").unwrap()["details"]["identity_paths"] =
                    serde_json::json!([["id"]])
            }
            "keyword" => {
                nodes
                    .values_mut()
                    .find(|n| n["kind"] == "KW_IDENTITY")
                    .unwrap()["text"] = "unique".into()
            }
            "name" => {
                nodes.values_mut().find(|n| n["text"] == "Text").unwrap()["text"] = "???".into()
            }
            _ => unreachable!(),
        }
        reject(doc);
    }
}

#[test]
fn changed_record_application_arguments_are_rejected() {
    let live = graph(
        "",
        "record R[type T] { id:T } resource A of R[Text] {identity(id) supplied} resource B of R[Integer] {identity(id) supplied}",
    );
    let mut doc: serde_json::Value = serde_json::from_str(&live.to_json().unwrap()).unwrap();
    let nodes = doc["nodes"].as_object_mut().unwrap();
    let row = |name: &str| {
        nodes.values().find(|n| n["name"] == name).unwrap()["details"]["row_type"]["ref"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let (a, b) = (row("A"), row("B"));
    let wrong = nodes[&a]["arguments"].clone();
    nodes.get_mut(&b).unwrap()["arguments"] = wrong;
    reject(doc);
}

#[test]
fn a_created_sibling_cannot_replace_a_local_record() {
    let live = graph(
        "module Data { public record R {id:Text} public resource Rows of R {identity(id) supplied}}",
        "create Data as a create Data as b",
    );
    let mut doc: serde_json::Value = serde_json::from_str(&live.to_json().unwrap()).unwrap();
    let nodes = doc["nodes"].as_object_mut().unwrap();
    let mut resources = nodes.values_mut().filter(|n| n["view"] == "resource");
    let a = resources.next().unwrap();
    let b = resources.next().unwrap();
    for key in ["fields", "row_type"] {
        a["details"][key] = b["details"][key].clone();
    }
    reject(doc);
}

#[test]
fn a_rule_reads_only_the_required_relationship_identity() {
    let body = "record Status {id:Integer other:Integer} resource Statuses of Status {identity(id) supplied}
        record Item {status:identity[Statuses] another:identity[Statuses] rule {(status.id in {20,30})}}";
    let live = graph("", body);
    let text = live.to_json().unwrap();
    for g in both(live) {
        let world = g.worlds().next().unwrap();
        let item = world.find(&["Item".into()]).unwrap();
        assert_eq!(item.rules().len(), 1);
    }
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    let nodes = doc["nodes"].as_object().unwrap();
    let id = |name: &str| nodes.iter().find(|(_, n)| n["name"] == name).unwrap().0;
    for (from, to) in [("status", "another"), ("id", "other")] {
        let expr = nodes
            .iter()
            .find(|(_, n)| n["name_details"]["referenced_declaration"]["ref"] == *id(from))
            .unwrap()
            .0;
        let mut changed = doc.clone();
        changed["nodes"][expr]["name_details"]["referenced_declaration"]["ref"] =
            id(to).clone().into();
        reject(changed);
    }
}

#[test]
fn applied_identity_rejects_malformed_arguments() {
    for ty in ["list[Text]", "optional[Text]", "list[optional[Text]]"] {
        let g = graph("", &format!("record R {{id:Text}} resource Rows of R {{identity {ty}}}"));
        let encoded = g.to_json().unwrap();
        assert_eq!(ResolvedGraph::from_json(&encoded).unwrap().to_json().unwrap(), encoded);
        for (kind, text) in [("LSQB", "("), ("RSQB", ")"), ("NAME", "???")] {
            let mut doc: serde_json::Value = serde_json::from_str(&encoded).unwrap();
            let nodes = doc["nodes"].as_object_mut().unwrap();
            let part = nodes.values_mut().find(|n| n["kind"] == kind
                && (kind != "NAME" || n["text"] == "Text")).unwrap();
            part["text"] = text.into();
            reject(doc);
        }
    }
}
