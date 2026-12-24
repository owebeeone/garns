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

fn reopened(source: &str) -> Value {
    let wire = graph(&format!(
        "{source} create App as app build mainBuild {{world app}}"
    ))
    .to_json()
    .unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&wire).unwrap().to_json().unwrap(),
        wire
    );
    serde_json::from_str(&wire).unwrap()
}

#[test]
fn method_inputs_retain_external_record_fields() {
    for input in [
        "Types.Address",
        "list[Types.Address]",
        "optional[Types.Address]",
    ] {
        let doc = reopened(&format!(
            "module Types {{public record Address {{name:Text}}}}
          module Contract[type T] {{public signature Hooks {{function get(field:{input}):T}}
          requires context hook:Hooks}} world App {{public create Contract[Text] as consumer}}"
        ));
        let nodes = &doc["nodes"];
        decl(nodes, "Types.Address.name");
        let field = decl(nodes, "app.consumer.Hooks.get.field");
        if input == "Types.Address" {
            assert_eq!(
                nodes[&field]["details"]["base_type"]["ref"],
                decl(nodes, "Types.Address")
            );
        }
    }
}

#[test]
fn canonical_context_reference_cannot_switch_providers() {
    let mut doc = reopened(
        "world App {signature Codec {function encode(value:Text):Bytes}
      requires context codec:Codec requires context other:Codec format Doc:Text {canonical codec}}",
    );
    let nodes = &mut doc["nodes"];
    let codec = decl(nodes, "app.codec");
    let other = decl(nodes, "app.other");
    let link = nodes
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find(|n| n["name_details"]["referenced_declaration"]["ref"] == codec)
        .unwrap();
    link["name_details"]["referenced_declaration"]["ref"] = json!(other);
    reject(&doc);
}

#[test]
fn query_sources_follow_the_bound_component_even_through_nested_instances() {
    let source="module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
        module Reads[component D:Data] {query find(){from D.Rows as r show r}}
        world App {public create Data as first public create Data as second public create Reads[first] as read}";
    reopened(
        &source
            .replace("public create Data as first", "")
            .replace("world App", "create Data as first world App"),
    );
    let nested = source
        .replace(
            "module Reads",
            "module Bundle {public create Data as tables} module Reads",
        )
        .replace("D:Data", "D:Bundle")
        .replace("D.Rows", "D.tables.Rows")
        .replace("create Data as first", "create Bundle as first")
        .replace("create Data as second", "create Bundle as second");
    let detached = nested
        .replace("public create Bundle as first", "")
        .replace("world App", "create Bundle as first world App");
    for (spec, prefix, suffix) in [
        (source, "app.", ""),
        (nested.as_str(), "app.", ".tables"),
        (detached.as_str(), "", ".tables"),
    ] {
        let mut doc = reopened(spec);
        let nodes = &mut doc["nodes"];
        let first = decl(nodes, &format!("{prefix}first{suffix}.Rows"));
        let second = decl(nodes, &format!("app.second{suffix}.Rows"));
        let mut changed = false;
        for node in nodes.as_object_mut().unwrap().values_mut() {
            if node["name_details"]["referenced_declaration"]["ref"] == first {
                node["name_details"]["referenced_declaration"]["ref"] = json!(second);
                changed = true;
            }
        }
        assert!(changed);
        reject(&doc);
    }
}

#[test]
fn query_bindings_cannot_be_swapped_between_creations() {
    let doc = reopened("module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
        module Reads[component D:Data] {query find(){from D.Rows as r show r}}
        world App {public create Data as first public create Data as second public create Reads[first] as read public create Reads[second] as other}");
    let nodes = &doc["nodes"];
    let read = decl(nodes, "app.read.find");
    let other = decl(nodes, "app.other.find");
    let mut altered = doc.clone();
    altered["nodes"][&read]["bindings"] = nodes[&other]["bindings"].clone();
    let mut swapped = altered.clone();
    swapped["nodes"][&other]["bindings"] = nodes[&read]["bindings"].clone();
    swapped["nodes"][&other]["details"]["body"] = nodes[&read]["details"]["body"].clone();
    swapped["nodes"][&read]["details"]["body"] = nodes[&other]["details"]["body"].clone();
    reject(&swapped);
    for suffix in ["Rows", "Data"] {
        let first = decl(nodes, &format!("app.first.{suffix}"));
        let second = decl(nodes, &format!("app.second.{suffix}"));
        for node in altered["nodes"].as_object_mut().unwrap().values_mut() {
            if node["name_details"]["referenced_declaration"]["ref"] == first {
                node["name_details"]["referenced_declaration"]["ref"] = json!(second);
            }
        }
    }
    reject(&altered);
}

#[test]
fn missing_query_binding_cannot_expose_an_outer_namesake() {
    let source = "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
        module Reads[component D:Data] {query find(){from D.Rows as r show r}}
        world App {public create Data as first public create Data as D public create Reads[first] as read}";
    for (formals, actuals) in [
        ("component D:Data", "first"),
        ("type T,component D:Data", "Text,first"),
        ("component D:Data,component A:Data", "first,D"),
    ] {
        let mut doc = reopened(
            &source
                .replace("component D:Data", formals)
                .replace("Reads[first]", &format!("Reads[{actuals}]")),
        );
        let nodes = &mut doc["nodes"];
        let query = decl(nodes, "app.read.find");
        for suffix in ["Rows", "Data"] {
            let first = decl(nodes, &format!("app.first.{suffix}"));
            let sibling = decl(nodes, &format!("app.D.{suffix}"));
            let mut redirected = false;
            for node in nodes.as_object_mut().unwrap().values_mut() {
                if node["name_details"]["referenced_declaration"]["ref"] == first {
                    node["name_details"]["referenced_declaration"]["ref"] = json!(sibling);
                    redirected = true;
                }
            }
            assert!(redirected);
        }
        reject(&doc);
        doc["nodes"][&query]["bindings"] = doc["nodes"][&query]["arguments"].clone();
        reject(&doc);
        let module = decl(&doc["nodes"], "app.read.Reads");
        doc["nodes"][&module]["bindings"] = doc["nodes"][&query]["arguments"].clone();
        reject(&doc);
    }
}

#[test]
fn source_positions_exclude_captures_and_reject_permuted_formals() {
    let data = "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}";
    reopened(&format!(
        "{data} module Outer[type T] {{
        public module Reads[component D:Data] {{query find(){{from D.Rows as r show r}}}}
        public create Reads[provider] as inner public create Data as provider}}
        world App {{public create Outer[Text] as reader}}"
    ));
    let mut doc = reopened(&format!(
        "{data}
        module Reads[component D:Data,component A:Data] {{query find(){{from D.Rows as r show r}}}}
        world App {{public create Data as first public create Data as second
        public create Reads[first,second] as read public create Reads[second,first] as other}}"
    ));
    let nodes = &mut doc["nodes"];
    let module = decl(nodes, "app.read.Reads");
    let bindings = nodes[&module]["bindings"]["ref"].as_str().unwrap();
    let ids: Vec<_> = nodes[bindings]["representation"]["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["ref"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids.len(), 2);
    for suffix in ["Rows", "Data"] {
        let first = decl(nodes, &format!("app.first.{suffix}"));
        let second = decl(nodes, &format!("app.second.{suffix}"));
        for node in nodes.as_object_mut().unwrap().values_mut() {
            if node["name_details"]["referenced_declaration"]["ref"] == first {
                node["name_details"]["referenced_declaration"]["ref"] = json!(second);
            }
        }
    }
    reject(&doc);
    let nodes = &mut doc["nodes"];
    let old = nodes[&ids[0]]["formal"].clone();
    nodes[&ids[0]]["formal"] = nodes[&ids[1]]["formal"].clone();
    nodes[&ids[1]]["formal"] = old;
    reject(&doc);
}

#[test]
fn captured_sources_follow_the_declaring_ancestor() {
    for (formals, actuals) in [("", ""), ("[type T]", "[Text]")] {
        let reader =
            format!("public module Reads{formals} {{query find(){{from D.Rows as r show r}}}}");
        let create = format!("public create Reads{actuals} as inner");
        for (inner, prefix) in [
            (format!("{reader} {create}"), ""),
            (
                format!("public module Mid {{{reader} {create}}} public create Mid as mid"),
                "mid.",
            ),
            (
                format!("{reader} public module Mid {{{create}}} public create Mid as mid"),
                "mid.",
            ),
        ] {
            let mut doc = reopened(&format!("module Data {{public record Row {{id:Text}} public resource Rows of Row {{identity(id) supplied}}}}
                module Outer[component D:Data] {{{inner}}}
                world App {{public create Data as first public create Data as D public create Outer[first] as reader public create Outer[D] as other}}"));
            let nodes = &mut doc["nodes"];
            for member in ["Reads", "find"] {
                let a = decl(nodes, &format!("app.reader.{prefix}inner.{member}"));
                let b = decl(nodes, &format!("app.other.{prefix}inner.{member}"));
                let bindings = nodes[&a]["bindings"].clone();
                nodes[&a]["bindings"] = nodes[&b]["bindings"].clone();
                nodes[&b]["bindings"] = bindings;
                if member == "find" {
                    let body = nodes[&a]["details"]["body"].clone();
                    nodes[&a]["details"]["body"] = nodes[&b]["details"]["body"].clone();
                    nodes[&b]["details"]["body"] = body;
                }
            }
            reject(&doc);
            if !prefix.is_empty() {
                let nodes = &mut doc["nodes"];
                let a = decl(nodes, "app.reader.mid.Mid");
                let b = decl(nodes, "app.other.mid.Mid");
                let bindings = nodes[&a]["bindings"].clone();
                nodes[&a]["bindings"] = nodes[&b]["bindings"].clone();
                nodes[&b]["bindings"] = bindings;
                reject(&doc);
            }
        }
    }
}

#[test]
fn captured_source_uses_nearest_formal_even_when_names_repeat() {
    for (formals, actuals) in [("", ""), ("[type T]", "[Text]")] {
        let mut doc = reopened(&format!("module Data {{public record Row {{id:Text}} public resource Rows of Row {{identity(id) supplied}}}}
            module Outer[component D:Data] {{
                public create Data as second
                public module Mid[component D:Data] {{
                    public module Reads{formals} {{query find(){{from D.Rows as r show r}}}}
                    public create Reads{actuals} as inner
                }}
                public create Mid[second] as mid
            }}
            world App {{public create Data as first public create Outer[first] as reader}}"));
        let nodes = &mut doc["nodes"];
        for suffix in ["Rows", "Data"] {
            let inner = decl(nodes, &format!("app.reader.second.{suffix}"));
            let outer = decl(nodes, &format!("app.first.{suffix}"));
            let mut changed = false;
            for node in nodes.as_object_mut().unwrap().values_mut() {
                if node["name_details"]["referenced_declaration"]["ref"] == inner {
                    node["name_details"]["referenced_declaration"]["ref"] = json!(outer);
                    changed = true;
                }
            }
            assert!(changed);
        }
        reject(&doc);
    }
}
