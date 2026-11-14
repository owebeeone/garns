//! Signature type views retain actual checked fields and method declarations.
use garns_resolver::resolved_graph::{ResolvedGraph, resolve_application_program};
use garns_syntax::Parser;

fn publish(body: &str) -> ResolvedGraph {
    let source = format!("world App {{{body}}} create App as app build mainBuild {{world app}}");
    resolve_application_program(
        &Parser::embedded().unwrap(),
        &[("main.garns".into(), source)],
        "main.garns",
        128,
    )
    .unwrap()
}

#[test]
fn signature_fields_and_methods_are_specialized_canonical_views_after_import() {
    let graph = publish("signature Hooks {id:Integer function allowed(x:Integer):Boolean}");
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let signature = world.find(&["Hooks".into()]).unwrap();
        assert_eq!(signature.kind().as_str(), "signature");
        assert!(signature.base_type().is_none());
        assert_eq!(signature.requires().unwrap().len(), 0);
        let fields = signature.fields().unwrap().collect::<Vec<_>>();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].name(), "id");
        assert_eq!(fields[0].declared_type().unwrap().name(), "Integer");
        assert_eq!(
            fields[0].identity(),
            world
                .find(&["Hooks".into(), "id".into()])
                .unwrap()
                .identity()
        );
        let method = world.find(&["Hooks".into(), "allowed".into()]).unwrap();
        assert_eq!(method.kind().as_str(), "method");
        assert!(method.body().is_none());
        assert_eq!(method.implementation_kind(), Some("external"));
        let parameters = method.parameters().unwrap().collect::<Vec<_>>();
        assert_eq!(parameters.len(), 1);
        assert_eq!(parameters[0].name(), "x");
        assert_eq!(parameters[0].declared_type().unwrap().name(), "Integer");
        assert_eq!(graph.to_json().unwrap(), text);
    }
}

#[test]
fn signature_field_defaults_reference_the_same_actual_field() {
    let graph = publish(
        "signature Hooks {id:Integer default 1 other:Integer default id assigned 2 on create}",
    );
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let signature = world.find(&["Hooks".into()]).unwrap();
        let fields = signature.fields().unwrap().collect::<Vec<_>>();
        assert_eq!(
            fields.iter().map(|field| field.name()).collect::<Vec<_>>(),
            ["id", "other"]
        );
        let mut pending = fields[1].default_expressions().collect::<Vec<_>>();
        assert_eq!(pending.len(), 1);
        assert_eq!(fields[1].policy_expressions().len(), 1);
        let mut referenced = Vec::new();
        while let Some(expression) = pending.pop() {
            if let Some(declaration) = expression.referenced_declaration() {
                referenced.push(declaration.identity());
            }
            pending.extend(expression.children());
        }
        assert_eq!(referenced, [fields[0].identity()]);
        assert_eq!(graph.to_json().unwrap(), text);
    }
}
