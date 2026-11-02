//! The application consumer can inventory library roots without Python semantics.
use garns_resolver::resolved_graph::{ResolvedGraph, resolve_library_program};
use garns_syntax::Parser;

#[test]
fn discovers_all_owned_declarations_and_preserves_shared_types() {
    let parser = Parser::embedded().unwrap();
    let files = vec![(
        "main.garns".into(),
        "module Data {public record Row {id:Integer;other:Integer} public alias I=Integer}".into(),
    )];
    let graph = resolve_library_program(&parser, &files, 128).unwrap();
    let selectors: Vec<_> = graph
        .roots()
        .map(|root| root.request().selector.join("."))
        .collect();
    assert_eq!(selectors, ["Data", "Data.Row", "Data.I"]);
    assert_eq!(graph.state(), "complete");
    assert!(graph.route_audit().root.is_empty());
    assert!(graph.route_audit().in_task.is_empty());
    let text = graph.to_json().unwrap();
    let imported = ResolvedGraph::from_json(&text).unwrap();
    assert_eq!(imported.to_json().unwrap(), text);
    assert_eq!(imported.roots().len(), 3);
}

#[test]
fn unused_alias_failures_are_retained_with_healthy_siblings() {
    let parser = Parser::embedded().unwrap();
    let files = vec![(
        "main.garns".into(),
        "module Data {public alias Good=Integer;private alias Bad=Missing;public alias Other=Text}"
            .into(),
    )];
    let graph = resolve_library_program(&parser, &files, 128).unwrap();
    assert_eq!(graph.state(), "failed");
    assert_eq!(
        graph
            .roots()
            .filter(|root| root.state() == "failed")
            .count(),
        1
    );
    assert_eq!(graph.diagnostics()[0].code, "E_NAME");
    let restored = ResolvedGraph::from_json(&graph.to_json().unwrap()).unwrap();
    assert_eq!(restored.diagnostics()[0].code, "E_NAME");
}

#[test]
fn imports_are_linked_once_and_roots_keep_their_defining_file() {
    let parser = Parser::embedded().unwrap();
    let files = vec![
        (
            "common.garns".into(),
            "export module Common {public alias T=Integer}".into(),
        ),
        (
            "main.garns".into(),
            "import \"common.garns\" as p select {Common} module Use {public alias T=Common.T}"
                .into(),
        ),
    ];
    let graph = resolve_library_program(&parser, &files, 128).unwrap();
    assert_eq!(graph.state(), "complete");
    assert_eq!(
        graph
            .roots()
            .filter(|root| root.request().file == "common.garns")
            .count(),
        2
    );
    assert_eq!(
        graph
            .roots()
            .filter(|root| root.request().file == "main.garns")
            .count(),
        2
    );
}

#[test]
fn unsupported_application_roots_are_not_fabricated_as_empty_success() {
    let parser = Parser::embedded().unwrap();
    for source in [
        "world App {}",
        "build mainBuild {}",
        "module Open[type T] {}",
        "",
    ] {
        let files = vec![("main.garns".into(), source.into())];
        let failure = resolve_library_program(&parser, &files, 128).unwrap_err();
        assert_eq!(failure.code(), "E_GRAPH_UNSUPPORTED", "{source}");
    }
}

#[test]
fn record_alias_coverage_does_not_depend_on_root_publication_order() {
    let parser = Parser::embedded().unwrap();
    for source in [
        "module Data {record Row {id:Integer} alias A=Row;alias Good=Text}",
        "module Data {alias A=Row;record Row {id:Integer} alias Good=Text}",
    ] {
        let files = vec![("main.garns".into(), source.into())];
        let failure = resolve_library_program(&parser, &files, 128).unwrap_err();
        assert_eq!(failure.code(), "E_GRAPH_UNSUPPORTED", "{source}");
    }
}
