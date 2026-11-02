//! Selected application worlds use the portable world record, not a library stub.
use garns_resolver::resolved_graph::{ResolvedGraph, resolve_application_program};
use garns_syntax::Parser;

#[test]
fn shared_selected_world_is_one_root_and_round_trips_with_its_role() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {} create App as app build mainBuild {world app} deployment mainDeployment {world app}".into())];
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    assert_eq!(graph.worlds().count(), 1);
    assert_eq!(graph.roots().next().unwrap().role(), "world");
    assert_eq!(
        graph
            .worlds()
            .next()
            .unwrap()
            .declarations()
            .unwrap()
            .count(),
        0
    );
    let text = graph.to_json().unwrap();
    let restored = ResolvedGraph::from_json(&text).unwrap();
    assert_eq!(restored.worlds().count(), 1);
    assert_eq!(restored.roots().next().unwrap().role(), "world");
    assert_eq!(restored.to_json().unwrap(), text);
}

#[test]
fn separately_created_consumers_preserve_distinct_empty_worlds_and_bound_types() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App[type T] {} build Build[type T] {create App[T] as app world app} deployment Deploy[type T] {create App[T] as app world app} create Build[Text] as mainBuild create Deploy[Text] as mainDeployment".into())];
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let worlds = graph.worlds().collect::<Vec<_>>();
    assert_eq!(worlds.len(), 2);
    assert_ne!(worlds[0].identity(), worlds[1].identity());
    assert_ne!(worlds[0].path(), worlds[1].path());
    let text = graph.to_json().unwrap();
    let restored = ResolvedGraph::from_json(&text).unwrap();
    assert_eq!(restored.worlds().count(), 2);
}

#[test]
fn unpublished_world_members_are_not_silently_dropped() {
    let parser = Parser::embedded().unwrap();
    let files = vec![(
        "main.garns".into(),
        "world App {record Row {id:Integer} resource Rows of Row {identity(id) supplied unique(id)}} create App as app build mainBuild {world app}".into(),
    )];
    assert_eq!(
        resolve_application_program(&parser, &files, "main.garns", 128)
            .unwrap_err()
            .code(),
        "E_GRAPH_UNSUPPORTED"
    );
}

#[test]
fn owned_record_fields_keep_component_identity_and_share_bound_scalar_types() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App[type T] {record Row {id:T;other:T}} build Build[type T] {create App[T] as app world app} deployment Deploy[type T] {create App[T] as app world app} create Build[Text] as mainBuild create Deploy[Text] as mainDeployment".into())];
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let worlds = graph.worlds().collect::<Vec<_>>();
        let records = worlds
            .iter()
            .map(|world| world.find(&["Row".into()]).unwrap())
            .collect::<Vec<_>>();
        assert_ne!(records[0].identity(), records[1].identity());
        let fields = records
            .iter()
            .map(|record| record.fields().unwrap().collect::<Vec<_>>())
            .collect::<Vec<_>>();
        assert_ne!(fields[0][0].identity(), fields[1][0].identity());
        assert_eq!(
            fields[0][0].declared_type().unwrap().identity(),
            fields[1][0].declared_type().unwrap().identity()
        );
        assert_eq!(fields[0][0].declared_type().unwrap().name(), "Text");
        assert_eq!(worlds[0].declarations().unwrap().count(), 3);
        assert_eq!(
            worlds[0]
                .find(&["Row".into(), "id".into()])
                .unwrap()
                .identity(),
            fields[0][0].identity()
        );
    }
}

#[test]
fn selected_record_type_errors_are_native_diagnostics() {
    let parser = Parser::embedded().unwrap();
    let files = vec![(
        "main.garns".into(),
        "world App {record Row {id:Missing}} create App as app build mainBuild {world app}".into(),
    )];
    assert_eq!(
        resolve_application_program(&parser, &files, "main.garns", 128)
            .unwrap_err()
            .code(),
        "E_NAME"
    );
}

#[test]
fn owned_module_members_round_trip_without_copying_their_binding_context() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "module Data[type T] {public record Row {id:T;other:T}} world App[type T] {public create Data[T] as left public create Data[T] as right} create App[Text] as app build mainBuild {world app}".into())];
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let left = world.find(&["left".into(), "Row".into()]).unwrap();
        let right = world.find(&["right".into(), "Row".into()]).unwrap();
        assert_ne!(left.identity(), right.identity());
        let ty = left.bindings().next().unwrap().1.declaration().unwrap();
        assert_eq!(ty.name(), "Text");
        assert_eq!(
            left.fields()
                .unwrap()
                .next()
                .unwrap()
                .declared_type()
                .unwrap()
                .identity(),
            ty.identity()
        );
        assert_eq!(
            world.find(&["left".into()]).unwrap().kind().as_str(),
            "module"
        );
        assert_eq!(world.declarations().unwrap().count(), 6);
    }
}

#[test]
fn resource_row_fields_share_identity_through_json() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {record Row {id:Integer} resource Rows of Row {identity(id) supplied}} create App as app build mainBuild {world app}".into())];
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let json = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&json).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let row = world.find(&["Row".into()]).unwrap();
        let resource = world.find(&["Rows".into()]).unwrap();
        assert_eq!(resource.row_type().unwrap().identity(), row.identity());
        let field = row.fields().unwrap().next().unwrap();
        assert_eq!(resource.resource_fields().unwrap().next().unwrap().identity(), field.identity());
        assert_eq!(world.find(&["Rows".into(), "id".into()]).unwrap().identity(), field.identity());
        assert_eq!(resource.identity_paths().unwrap(), &[vec!["id".to_string()]]);
    }
}

#[test]
fn nested_record_links_and_resource_identity_paths_round_trip() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {record Key {id:Integer} record Row {key:Key;other:Key} resource Rows of Row {identity(key.id) supplied}} create App as app build mainBuild {world app}".into())];
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let json = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&json).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let key = world.find(&["Key".into()]).unwrap();
        let row = world.find(&["Row".into()]).unwrap();
        for field in row.fields().unwrap() {
            assert_eq!(field.declared_type().unwrap().identity(), key.identity());
        }
        assert_eq!(
            world.find(&["Rows".into(), "key".into(), "id".into()]).unwrap().identity(),
            key.fields().unwrap().next().unwrap().identity()
        );
        assert_eq!(world.find(&["Rows".into()]).unwrap().identity_paths().unwrap(), &[vec!["key".to_string(), "id".to_string()]]);
    }
}

#[test]
fn recursive_record_links_reuse_the_published_record() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App {record Node {next:Node}} create App as app build mainBuild {world app}".into())];
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let json = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&json).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let record = world.find(&["Node".into()]).unwrap();
        assert_eq!(record.fields().unwrap().next().unwrap().declared_type().unwrap().identity(), record.identity());
        assert_eq!(world.find(&["Node".into(), "next".into(), "next".into()]).unwrap().identity(), record.fields().unwrap().next().unwrap().identity());
        assert_eq!(world.declarations().unwrap().count(), 2);
    }
}

#[test]
fn selected_application_matches_fixed_graph_json() {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), include_str!("data/resolved_graph/application.garns").into())];
    let expected = include_str!("data/resolved_graph/application.resolved.garns.json");
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    assert_eq!(graph.to_json().unwrap(), expected);
    assert_eq!(ResolvedGraph::from_json(expected).unwrap().to_json().unwrap(), expected);
}
