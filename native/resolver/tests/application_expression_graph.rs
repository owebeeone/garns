use garns_resolver::resolved_graph::{
    ResolvedGraph, resolve_application_program,
};
use garns_syntax::Parser;

fn graph() -> ResolvedGraph {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {predicate positive(x:Integer) = x > 0 derived answer:Integer = 42 predicate test() = positive(answer)} create App as app build mainBuild {world app}".into())];
    resolve_application_program(&parser, &files, "main.garns", 128).unwrap()
}
#[test]
fn callable_expression_links_survive_transport() {
    let live = graph();
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let positive = world.find(&["positive".into()]).unwrap();
        let parameters = positive.parameters().unwrap().collect::<Vec<_>>();
        assert_eq!(parameters[0].name(), "x");
        assert_eq!(parameters[0].declared_type().unwrap().name(), "Integer");
        let mut pending = vec![positive.body().unwrap()];
        let mut found = false;
        while let Some(expression) = pending.pop() {
            if let Some(reference) = expression.referenced_declaration() {
                if reference.name() == "x" {
                    assert_eq!(reference.identity(), parameters[0].identity());
                    found = true;
                }
            }
            pending.extend(expression.children());
        }
        assert!(found);
        assert_eq!(graph.to_json().unwrap(), text);
    }
}
#[test]
fn malformed_expression_references_are_rejected() {
    let mut document: serde_json::Value =
        serde_json::from_str(&graph().to_json().unwrap()).unwrap();
    let expression = document["nodes"]
        .as_object_mut()
        .unwrap()
        .values_mut()
        .find(|node| node["tag"] == "expression")
        .unwrap();
    expression["syntax"] = serde_json::json!({"ref":"n-0000000000000000"});
    assert_eq!(
        ResolvedGraph::from_json(&document.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn calls_literals_and_raw_syntax_keep_specialized_links() {
    let live = graph();
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let positive = world.find(&["positive".into()]).unwrap();
        let test = world.find(&["test".into()]).unwrap();
        let mut pending = vec![test.body().unwrap()];
        let mut calls = 0;
        while let Some(expression) = pending.pop() {
            if let Some(callee) = expression.callee() {
                calls += 1;
                assert_eq!(expression.syntax_kind(), "path");
                assert_eq!(callee.identity(), positive.identity());
                let arguments = expression.arguments().collect::<Vec<_>>();
                assert_eq!(arguments.len(), 1);
                assert_eq!(arguments[0].0, None);
            }
            pending.extend(expression.children());
        }
        assert_eq!(calls, 1);
        let answer = world.find(&["answer".into()]).unwrap();
        let mut pending = vec![answer.body().unwrap()];
        let body = loop {
            let expression = pending.pop().expect("authored literal");
            if expression.view() == "literal" {
                break expression;
            }
            pending.extend(expression.children());
        };
        assert_eq!(body.view(), "literal");
        assert_eq!(
            body.runtime_literal().unwrap(),
            &garns_resolver::resolved_graph::RuntimeLiteral::Decimal {
                negative: false,
                coefficient: "42".into(),
                exponent: "0".into(),
            }
        );
        assert_eq!(body.syntax().children().next().unwrap().text(), Some("42"));
    }
}

#[test]
fn payload_and_reference_categories_are_checked() {
    let baseline: serde_json::Value = serde_json::from_str(&graph().to_json().unwrap()).unwrap();
    for mutation in 0..5 {
        let mut document = baseline.clone();
        let nodes = document["nodes"].as_object_mut().unwrap();
        let literal = nodes
            .iter()
            .find(|(_, node)| node["tag"] == "expression" && node["view"] == "literal")
            .unwrap()
            .0
            .clone();
        let value = nodes
            .iter()
            .find(|(_, node)| node["tag"] == "value")
            .unwrap()
            .0
            .clone();
        let name = nodes
            .iter()
            .find(|(_, node)| node["tag"] == "expression" && node["view"] == "name")
            .unwrap()
            .0
            .clone();
        match mutation {
            0 => {
                nodes[&literal]["details"] =
                    serde_json::json!({"referenced_declaration":{"ref":value}});
            }
            1 => {
                nodes[&literal]["result_type"] = serde_json::json!({"ref":value});
            }
            2 => {
                nodes[&name]["details"]["referenced_declaration"] =
                    serde_json::json!({"ref":literal});
            }
            3 => {
                nodes[&literal]["syntax"] = serde_json::json!({"ref":value});
            }
            4 => {
                nodes[&literal]["extra"] = serde_json::json!(true);
            }
            _ => {
                unreachable!();
            }
        }
        assert_eq!(
            ResolvedGraph::from_json(&document.to_string())
                .unwrap_err()
                .code(),
            "E_GRAPH_FORMAT",
            "mutation {mutation}"
        );
    }
}

#[test]
fn owned_inherited_body_uses_selected_base_context() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "module Base[type T] {predicate check(x:T) = true} world App inherits Base[Integer] {} create App as app build mainBuild {world app}".into())];
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let check = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["check".into()])
            .unwrap();
        assert_eq!(
            check
                .parameters()
                .unwrap()
                .next()
                .unwrap()
                .declared_type()
                .unwrap()
                .name(),
            "Integer"
        );
    }
}

#[test]
fn host_signatures_and_operation_return_bodies_are_explicit() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {requires pure function source(x:Integer):Integer operation identity(x:Integer) {returns {x}}} create App as app build mainBuild {world app}".into())];
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let host = world.find(&["source".into()]).unwrap();
        assert_eq!(host.implementation_kind(), Some("external"));
        assert!(host.body().is_none());
        let operation = world.find(&["identity".into()]).unwrap();
        assert_eq!(operation.implementation_kind(), Some("garns"));
        assert!(operation.body().is_some());
    }
}

#[test]
fn syntax_occurrence_and_expression_ids_ignore_source_position_changes() {
    use std::collections::{BTreeMap, BTreeSet};
    fn publish(body_prefix: &str) -> (ResolvedGraph, serde_json::Value) {
        let parser = Parser::embedded().unwrap();
        let source = format!(
            "world App {{ {body_prefix} predicate twice() = 1 + 1 == 2 }} create App as app build mainBuild {{world app}}"
        );
        let graph = resolve_application_program(
            &parser,
            &[("main.garns".into(), source)],
            "main.garns",
            128,
        )
        .unwrap();
        let document = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
        (graph, document)
    }
    fn body_nodes(
        document: &serde_json::Value,
    ) -> (BTreeSet<String>, BTreeMap<String, serde_json::Value>) {
        let nodes = document["nodes"].as_object().unwrap();
        let callable = nodes
            .values()
            .find(|node| node["tag"] == "declaration" && node["name"] == "twice")
            .unwrap();
        let root = callable["details"]["body"]["ref"].as_str().unwrap();
        let mut expressions = BTreeSet::new();
        let mut pending = vec![root.to_owned()];
        while let Some(id) = pending.pop() {
            if !expressions.insert(id.clone()) {
                continue;
            }
            let children = nodes[&id]["children"]["ref"].as_str().unwrap();
            pending.extend(
                nodes[children]["representation"]["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|item| item["ref"].as_str().unwrap().to_owned()),
            );
        }
        let syntax_root = nodes[root]["syntax"]["ref"].as_str().unwrap();
        let mut syntax = BTreeMap::new();
        let mut pending = vec![syntax_root.to_owned()];
        while let Some(id) = pending.pop() {
            let node = &nodes[&id];
            let children = node["children"]["ref"].as_str().unwrap();
            pending.extend(
                nodes[children]["representation"]["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|item| item["ref"].as_str().unwrap().to_owned()),
            );
            assert!(
                syntax.insert(id, node.clone()).is_none(),
                "distinct syntax occurrences must not merge"
            );
        }
        (expressions, syntax)
    }
    let (original_graph, original) = publish("");
    let (shifted_graph, shifted) =
        publish("derived unrelated:Integer = 99\n// shifted unchanged body\n\n");
    let (original_expressions, original_syntax) = body_nodes(&original);
    let (shifted_expressions, shifted_syntax) = body_nodes(&shifted);
    assert_eq!(original_expressions, shifted_expressions);
    assert_eq!(
        original_syntax.keys().collect::<Vec<_>>(),
        shifted_syntax.keys().collect::<Vec<_>>()
    );
    let repeated = original_syntax
        .values()
        .filter(|node| node["form"] == "token" && node["text"] == "1")
        .collect::<Vec<_>>();
    assert_eq!(repeated.len(), 2);
    assert_ne!(repeated[0]["origin"], repeated[1]["origin"]);
    for (id, old) in &original_syntax {
        let new = &shifted_syntax[id];
        assert_eq!(
            old["origin"]["line"].as_u64().unwrap() + 3,
            new["origin"]["line"].as_u64().unwrap()
        );
        let mut old_content = old.clone();
        let mut new_content = new.clone();
        old_content.as_object_mut().unwrap().remove("origin");
        new_content.as_object_mut().unwrap().remove("origin");
        assert_eq!(old_content, new_content);
    }
    for graph in [original_graph, shifted_graph] {
        let text = graph.to_json().unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
            text
        );
        assert_eq!(graph.work().published_nodes, graph.node_count() as u64);
    }
}

#[test]
fn no_value_operation_body_preserves_absent_result_type() {
    let parser = Parser::embedded().unwrap();
    let files = vec![(
        "main.garns".into(),
        "world App {operation noop(x:Integer) {}} create App as app build mainBuild {world app}"
            .into(),
    )];
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = graph.to_json().unwrap();
    assert!(!text.contains("Unit"));
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let operation = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["noop".into()])
            .unwrap();
        assert_eq!(operation.implementation_kind(), Some("garns"));
        let body = operation.body().unwrap();
        assert_eq!(body.syntax_kind(), "operation_body");
        assert_eq!(body.view(), "structural");
        assert!(body.result_type().is_none());
        assert_eq!(body.children().len(), 0);
        let parameter = operation.parameters().unwrap().next().unwrap();
        assert_eq!(parameter.declared_type().unwrap().name(), "Integer");
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn repeated_and_shadowed_binders_keep_actual_local_identity() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {predicate check(values:list[Integer])=every x in values {x == x and every x in values {x == x}}} create App as app build mainBuild {world app}".into())];
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        let callable = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["check".into()])
            .unwrap();
        let mut pending = vec![callable.body().unwrap()];
        let mut local_uses = std::collections::HashMap::new();
        while let Some(expression) = pending.pop() {
            if let Some(reference) = expression.referenced_declaration() {
                if reference.name() == "x" {
                    assert_eq!(reference.kind().as_str(), "local");
                    assert_eq!(reference.declared_type().unwrap().name(), "Integer");
                    *local_uses.entry(reference.identity()).or_insert(0) += 1;
                }
            }
            pending.extend(expression.children());
        }
        assert_eq!(local_uses.len(), 2);
        assert!(local_uses.values().all(|uses| *uses == 2));
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn supported_read_callable_keeps_its_body_and_parameter() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {query current(x:Integer) {show x}} create App as app build mainBuild {world app}".into())];
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        let current = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["current".into()])
            .unwrap();
        assert_eq!(current.kind().as_str(), "query");
        let parameter = current.parameters().unwrap().next().unwrap();
        let mut pending = vec![current.body().unwrap()];
        let mut references = Vec::new();
        while let Some(expression) = pending.pop() {
            if let Some(reference) = expression.referenced_declaration() {
                references.push(reference.identity());
            }
            pending.extend(expression.children());
        }
        assert_eq!(references, vec![parameter.identity()]);
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn required_context_slots_keep_receivers_and_canonical_method_callees() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {signature Hooks {function allowed(x:Integer):Boolean} requires context first:Hooks requires context second:Hooks predicate p()=first.allowed(1) and second.allowed(2)} create App as app build mainBuild {world app}".into())];
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let first = world.find(&["first".into()]).unwrap();
        let second = world.find(&["second".into()]).unwrap();
        assert_ne!(first.identity(), second.identity());
        assert_eq!(first.kind().as_str(), "host");
        assert_eq!(first.implementation_kind(), Some("external"));
        let predicate = world.find(&["p".into()]).unwrap();
        let mut pending = vec![predicate.body().unwrap()];
        let mut callees = Vec::new();
        while let Some(expression) = pending.pop() {
            if let Some(callee) = expression.callee() {
                assert_eq!(callee.name(), "allowed");
                callees.push(callee.identity());
            }
            pending.extend(expression.children());
        }
        assert_eq!(callees.len(), 2);
        assert_eq!(callees[0], callees[1]);
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn runtime_strings_preserve_source_unicode_while_constants_remain_normalized() {
    let parser = Parser::embedded().unwrap();
    let live = resolve_application_program(&parser, &[("main.garns".into(), "world App {predicate p()=\"e\\u0301\" == \"é\"} create App as app build mainBuild {world app}".into())], "main.garns", 128).unwrap();
    let imported = ResolvedGraph::from_json(&live.to_json().unwrap()).unwrap();
    for graph in [&live, &imported] {
        let world = graph.roots().next().unwrap().declaration().unwrap();
        let mut pending = vec![world.find(&["p".into()]).unwrap().body().unwrap()];
        let mut strings = Vec::new();
        while let Some(expression) = pending.pop() {
            pending.extend(expression.children());
            if let Some(raw) = expression.literal_string_value().unwrap() {
                strings.push(raw);
            }
        }
        assert!(strings.contains(&"e\u{0301}".to_owned()));
        assert!(strings.contains(&"é".to_owned()));
    }
}
