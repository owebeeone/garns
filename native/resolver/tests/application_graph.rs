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
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    for graph in [
        &live,
        &ResolvedGraph::from_json(&live.to_json().unwrap()).unwrap(),
    ] {
        let world = graph.worlds().next().unwrap();
        let resource = world.find(&["Rows".into()]).unwrap();
        assert_eq!(resource.constraints().unwrap()[0].kind, "unique_clause");
    }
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
        assert_eq!(
            resource
                .resource_fields()
                .unwrap()
                .next()
                .unwrap()
                .identity(),
            field.identity()
        );
        assert_eq!(
            world
                .find(&["Rows".into(), "id".into()])
                .unwrap()
                .identity(),
            field.identity()
        );
        assert_eq!(
            resource.identity_paths().unwrap(),
            &[vec!["id".to_string()]]
        );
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
            world
                .find(&["Rows".into(), "key".into(), "id".into()])
                .unwrap()
                .identity(),
            key.fields().unwrap().next().unwrap().identity()
        );
        assert_eq!(
            world
                .find(&["Rows".into()])
                .unwrap()
                .identity_paths()
                .unwrap(),
            &[vec!["key".to_string(), "id".to_string()]]
        );
    }
}

#[test]
fn recursive_record_links_reuse_the_published_record() {
    let parser = Parser::embedded().unwrap();
    let files = vec![(
        "main.garns".into(),
        "world App {record Node {next:Node}} create App as app build mainBuild {world app}".into(),
    )];
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let json = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&json).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let record = world.find(&["Node".into()]).unwrap();
        assert_eq!(
            record
                .fields()
                .unwrap()
                .next()
                .unwrap()
                .declared_type()
                .unwrap()
                .identity(),
            record.identity()
        );
        assert_eq!(
            world
                .find(&["Node".into(), "next".into(), "next".into()])
                .unwrap()
                .identity(),
            record.fields().unwrap().next().unwrap().identity()
        );
        assert_eq!(world.declarations().unwrap().count(), 2);
    }
}

#[test]
fn selected_application_matches_fixed_graph_json() {
    let parser = Parser::embedded().unwrap();
    let files = vec![(
        "main.garns".into(),
        include_str!("data/resolved_graph/application.garns").into(),
    )];
    let expected = include_str!("data/resolved_graph/application.resolved.garns.json");
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let mut current: serde_json::Value = serde_json::from_str(expected).unwrap();
    for node in current["nodes"].as_object_mut().unwrap().values_mut() {
        if let Some(line) = node["origin"]["line"].as_u64()
            && line > 1
        {
            let start = files[0]
                .1
                .split_inclusive('\n')
                .take(line as usize - 1)
                .map(|s| s.chars().count())
                .sum::<usize>() as u64
                + node["origin"]["column"].as_u64().unwrap()
                - 1;
            node["origin"]["start"] = start.into();
        }
    }
    assert_eq!(
        graph.to_json().unwrap(),
        serde_json::to_string_pretty(&current).unwrap() + "\n"
    );
    assert_eq!(
        ResolvedGraph::from_json(expected)
            .unwrap()
            .to_json()
            .unwrap(),
        expected
    );
}

#[test]
fn selected_consumer_members_cannot_be_silently_skipped() {
    let parser = Parser::embedded().unwrap();
    for consumer in ["build", "deployment"] {
        for member in [
            "record Row {id:Missing}",
            "alias x=Missing",
            "create Missing as unused",
        ] {
            let source = format!(
                "world App {{}} create App as app {consumer} {} {{world app\n{member}}}",
                if consumer == "build" {
                    "mainBuild"
                } else {
                    "mainDeployment"
                }
            );
            let failure = resolve_application_program(
                &parser,
                &[("main.garns".into(), source)],
                "main.garns",
                128,
            )
            .unwrap_err();
            assert!(matches!(
                failure.code(),
                "E_SCHEDULER_UNSUPPORTED" | "E_NAME"
            ));
        }
    }
}

#[test]
fn imported_owned_bindings_and_record_links_must_be_coherent() {
    let parser = Parser::embedded().unwrap();
    let source = "world App[type T] {record Row {id:T} resource Rows of Row {identity(id) supplied}} build B[type T] {create App[T] as app world app} deployment D[type T] {create App[T] as app world app} create B[Text] as mainBuild create D[Integer] as mainDeployment";
    let live = resolve_application_program(
        &parser,
        &[("main.garns".into(), source.into())],
        "main.garns",
        128,
    )
    .unwrap();
    let original: serde_json::Value = serde_json::from_str(&live.to_json().unwrap()).unwrap();
    for corruption in [
        "missing-bindings",
        "foreign-bindings",
        "foreign-row",
        "foreign-type",
    ] {
        let mut document = original.clone();
        let nodes = document["nodes"].as_object_mut().unwrap();
        let find = |view: &str, prefix: &str| {
            nodes
                .iter()
                .find(|(_, node)| node["view"] == view && node["path"][0] == prefix)
                .unwrap()
                .0
                .clone()
        };
        let field = find("field", "mainBuild");
        let other_field = find("field", "mainDeployment");
        let row = find("type", "mainDeployment");
        let resource = find("resource", "mainBuild");
        match corruption {
            "missing-bindings" => {
                nodes.get_mut(&field).unwrap()["bindings"] = nodes[&field]["arguments"].clone()
            }
            "foreign-bindings" => {
                nodes.get_mut(&field).unwrap()["bindings"] = nodes[&other_field]["bindings"].clone()
            }
            "foreign-row" => {
                let fields = nodes[&row]["details"]["fields"].clone();
                let resource = nodes.get_mut(&resource).unwrap();
                resource["details"]["row_type"] = serde_json::json!({"ref": row});
                resource["details"]["fields"] = fields;
            }
            "foreign-type" => {
                nodes.get_mut(&field).unwrap()["details"]["declared_type"] =
                    serde_json::json!({"ref": row})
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
            "{corruption}"
        );
    }
}

#[test]
fn relationship_edges_keep_the_selected_external_resource() {
    let parser = Parser::embedded().unwrap();
    let source = "module P {public record R {id:Text}
        public resource Rows of R {identity(id) supplied}}
        create P as ext
        world App {record Child {parent:identity[ext.Rows] inverse children deletion cascade}}
        create App as app build mainBuild {world app}";
    let live =
        resolve_application_program(&parser, &[("a".into(), source.into())], "a", 128).unwrap();
    let json = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&json).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let parent = world.find(&["Child".into(), "parent".into()]).unwrap();
        let target = parent.relationship_target().unwrap();
        assert_eq!(target.path(), ["ext", "Rows"]);
        assert_eq!(target.inverse_fields().count(), 1);
        assert_eq!(
            target.inverse_fields().next().unwrap().identity(),
            parent.identity()
        );
        assert_eq!(parent.inverse(), Some("children"));
        assert_eq!(parent.deletion(), Some("cascade"));
        assert_eq!(parent.declared_type().unwrap().name(), "identity");
    }
}
