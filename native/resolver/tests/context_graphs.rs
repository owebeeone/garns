//! Typed host data is a declaration read, never a zero-argument call.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;
use serde_json::{Value, json};

fn graph(source: &str) -> ResolvedGraph {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    docs.checked_graph("main.garns", 128).unwrap()
}

const DATA: &str = "module Data {
    public record Item { id:Integer owner:Text }
    public resource Items of Item {identity(id) supplied}
    public query mine() { from Items as i where i.owner == actor show owner=i.owner }
    requires context actor:Text
    requires context backup:Text
    requires pure function current():Text
    public query currentOwner() {show current()}
}
world Demo { create Data as first create Data as second }
create Demo as demo build mainBuild {world demo}";

fn decl(nodes: &Value, path: &str) -> String {
    nodes
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, v)| v["path"] == json!(path.split('.').collect::<Vec<_>>()))
        .unwrap()
        .0
        .clone()
}

fn reject(doc: &Value) {
    assert_eq!(
        ResolvedGraph::from_json(&doc.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn data_and_zero_argument_host_have_different_views() {
    let live = graph(DATA);
    let wire = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&wire).unwrap()] {
        let world = graph.worlds().next().unwrap();
        for instance in ["first", "second"] {
            let member = |name: &str| world.find(&[instance.into(), name.into()]).unwrap();
            let actor = member("actor");
            assert!(!actor.is_callable());
            assert_eq!(actor.declared_type().unwrap().name(), "Text");
            assert!(member("current").is_callable());
            assert!(member("current").declared_type().is_none());
        }
        assert_eq!(graph.to_json().unwrap(), wire);
    }
}

#[test]
fn imported_read_requires_exact_lexical_slot_and_declared_type() {
    let doc: Value = serde_json::from_str(&graph(DATA).to_json().unwrap()).unwrap();
    let nodes = &doc["nodes"];
    let actor = decl(nodes, "demo.first.actor");
    let site = nodes
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, n)| n["name_details"]["referenced_declaration"]["ref"] == actor)
        .unwrap()
        .0;
    let ty = &nodes[&actor]["details"]["declared_type"];
    assert!(ty["ref"].is_string(), "{}", nodes[&actor]);
    assert_eq!(&nodes[site]["result_type"], ty);
    let mut call = doc.clone();
    let callee = decl(nodes, "demo.first.current");
    let call_site = call["nodes"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find(|n| n["call"]["callee"]["ref"] == callee)
        .unwrap();
    call_site["call"]["callee"]["ref"] = json!(actor);
    reject(&call);
    for other in [
        "demo.first.backup",
        "demo.second.actor",
        "demo.first.current",
        "demo.first.Items",
    ] {
        let mut modified = doc.clone();
        modified["nodes"][site]["name_details"]["referenced_declaration"]["ref"] =
            json!(decl(nodes, other));
        reject(&modified);
    }
    for replacement in [Value::Null, json!({"ref":decl(nodes,"demo.first.Item")})] {
        let mut modified = doc.clone();
        modified["nodes"][site]["result_type"] = replacement.clone();
        reject(&modified);
        let mut modified = doc.clone();
        modified["nodes"][&actor]["details"]["declared_type"] = replacement;
        reject(&modified);
    }
}

#[test]
fn identity_context_preserves_selected_resource_in_authority_and_filter() {
    let live = graph(
        "world Demo {
        record User {id:Integer}
        resource Users of User {identity(id) supplied}
        record Entry {id:Integer owner:identity[Users]}
        resource Entries of Entry {identity(id) supplied}
        requires context actor:identity[Users]
        query mine(entry:identity[Entries]) {authority {entry.owner == actor}
            from Entries as e where e.owner == actor}
        } create Demo as demo build mainBuild {world demo}",
    );
    let wire = live.to_json().unwrap();
    let imported = ResolvedGraph::from_json(&wire).unwrap();
    assert_eq!(imported.to_json().unwrap(), wire);
    for graph in [live, imported] {
        let world = graph.worlds().next().unwrap();
        let actor = world.find(&["actor".into()]).unwrap();
        let ty = actor.declared_type().unwrap();
        assert_eq!(ty.name(), "identity");
        let users = world.find(&["Users".into()]).unwrap();
        assert_eq!(
            ty.arguments()
                .next()
                .unwrap()
                .declaration()
                .unwrap()
                .identity(),
            users.identity()
        );
    }
}

#[test]
fn shadowed_context_cannot_replace_parameter() {
    let source = DATA.replace("mine()", "mine(actor:Text)");
    let mut doc: Value = serde_json::from_str(&graph(&source).to_json().unwrap()).unwrap();
    ResolvedGraph::from_json(&doc.to_string()).unwrap();
    let nodes = &mut doc["nodes"];
    let actor = decl(nodes, "demo.first.actor");
    let ty = nodes[&actor]["details"]["declared_type"].clone();
    let parameter = nodes
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, n)| n["name"] == "actor" && n["kind"] == "parameter")
        .unwrap()
        .0
        .clone();
    let site = nodes
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find(|n| n["name_details"]["referenced_declaration"]["ref"] == parameter)
        .unwrap();
    site["name_details"]["referenced_declaration"]["ref"] = json!(actor);
    site["result_type"] = ty;
    reject(&doc);
}

#[test]
fn detached_provider_context_has_selected_module_scope() {
    let source = DATA.replace(
        "world Demo { create Data as first create Data as second }",
        "create Data as d world Demo { query q() {select {d.Items}} }",
    );
    let wire = graph(&source).to_json().unwrap();
    ResolvedGraph::from_json(&wire).unwrap();
}

#[test]
fn context_as_pure_function_input() {
    let source = "world Demo {requires context actor:Text requires pure function valid(who:Text):Boolean predicate seen()=valid(actor) } create Demo as demo build mainBuild {world demo}";
    let wire = graph(source).to_json().unwrap();
    ResolvedGraph::from_json(&wire).unwrap();
    let mut doc: Value = serde_json::from_str(&wire).unwrap();
    let actor = decl(&doc["nodes"], "demo.actor");
    let site = doc["nodes"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find(|n| n["name_details"]["referenced_declaration"]["ref"] == actor)
        .unwrap();
    site.as_object_mut().unwrap().remove("name_details");
    site["view"] = json!("structural");
    site["result_type"] = Value::Null;
    reject(&doc);
}

#[test]
fn every_element_shadows_context_in_predicate_body() {
    let source = r#"world W {
        requires context x:Integer
        predicate P(xs:list[Text])=every x in xs {x=="ok"}
    } create W as w build mainBuild {world w}"#;
    let wire = graph(source).to_json().unwrap();
    let mut doc: Value = serde_json::from_str(&wire).unwrap();
    let nodes = &mut doc["nodes"];
    let context = decl(nodes, "w.x");
    let ty = nodes[&context]["details"]["declared_type"].clone();
    let text = decl(nodes, "Text");
    let local = nodes
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find(|n| n["syntax_kind"] == "path" && n["view"] == "structural")
        .unwrap();
    assert_eq!(local["result_type"]["ref"], text);
    assert_eq!(
        ResolvedGraph::from_json(&wire).unwrap().to_json().unwrap(),
        wire
    );
    local["view"] = json!("name");
    local["name_details"] = json!({"referenced_declaration":{"ref":context}});
    local["result_type"] = ty;
    reject(&doc);
}
