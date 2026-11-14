//! Actual source publication and metadata-only import preserve component contexts.
use garns_resolver::resolved_graph::{resolve_application_program, Declaration, ResolvedGraph};
use garns_syntax::Parser;

fn live_and_imported(source: &str) -> impl Iterator<Item = ResolvedGraph> {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), source.into())];
    let live = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let text = live.to_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["version"], 2);
    std::iter::once(live).chain(std::iter::once_with(move || {
        let imported = ResolvedGraph::from_json(&text).unwrap();
        assert_eq!(imported.to_json().unwrap(), text);
        imported
    }))
}

fn find(world: &Declaration, path: &[&str]) -> Declaration {
    world
        .lookup_path(&path.iter().map(|part| (*part).into()).collect::<Vec<_>>())
        .unwrap_or_else(|error| panic!("lookup {path:?}: {error}"))
        .unwrap_or_else(|| panic!("missing lookup {path:?}"))
}

#[test]
fn empty_world_has_complete_v2_context_and_roundtrip() {
    for graph in live_and_imported("world App {} create App as app build mainBuild {world app}") {
        assert_eq!(graph.worlds().count(), 1);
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
    }
}

#[test]
fn named_bases_keep_distinct_generic_views_and_field_types() {
    let source = "module Base[public type T] {public alias Item=T public record Row {id:T}} \
        world App inherits Base[Text] as left,Base[Integer] as right {} \
        create App as app build mainBuild {world app}";
    for graph in live_and_imported(source) {
        let world = graph.worlds().next().unwrap();
        let left = find(&world, &["left"]);
        let right = find(&world, &["right"]);
        assert_ne!(left.identity(), right.identity());
        assert_ne!(
            find(&world, &["left", "Row"]).identity(),
            find(&world, &["right", "Row"]).identity()
        );
        for (prefix, facade, expected) in [("left", left, "Text"), ("right", right, "Integer")] {
            let actual = find(&world, &[prefix, "Row", "id"])
                .declared_type()
                .unwrap();
            assert_eq!(actual.name(), expected);
            assert_eq!(
                find(&world, &[prefix, "Item"]).identity(),
                actual.identity()
            );
            let bindings = facade.bindings().collect::<Vec<_>>();
            assert_eq!(bindings.len(), 1);
            assert_eq!(bindings[0].0.name(), "T");
            assert_eq!(
                bindings[0].1.declaration().unwrap().identity(),
                actual.identity()
            );
        }
    }
}

#[test]
fn inherited_owned_child_is_shared_by_named_and_unqualified_routes() {
    let source = "module Leaf[public type Item] {public record Row {id:Item}} \
        module Base[public type T] {public create Leaf[T] as leaf} \
        world App inherits Base[Text] as base {} \
        create App as app build mainBuild {world app}";
    for graph in live_and_imported(source) {
        let world = graph.worlds().next().unwrap();
        assert_eq!(
            find(&world, &["leaf"]).identity(),
            find(&world, &["base", "leaf"]).identity()
        );
        assert_eq!(
            find(&world, &["leaf", "Row"]).identity(),
            find(&world, &["base", "leaf", "Row"]).identity()
        );
        assert_eq!(
            find(&world, &["leaf", "Row", "id"])
                .declared_type()
                .unwrap()
                .name(),
            "Text"
        );
    }
}

#[test]
fn two_worlds_keep_exact_shared_provider_and_owned_child_identity() {
    let source = "module Leaf[public type Item] {public record Row {id:Item}} \
        module Provider[public type T] {public record Direct {id:T} public create Leaf[T] as leaf} \
        create Provider[Text] as provider \
        world First {public shared inherit provider} world Second {public shared inherit provider} \
        create First as first create Second as second \
        build mainBuild {world first} deployment mainDeployment {world second}";
    for graph in live_and_imported(source) {
        let worlds = graph.worlds().collect::<Vec<_>>();
        assert_eq!(worlds.len(), 2);
        assert_ne!(worlds[0].identity(), worlds[1].identity());
        for path in [
            vec!["Direct"],
            vec!["Direct", "id"],
            vec!["leaf"],
            vec!["leaf", "Row"],
            vec!["leaf", "Row", "id"],
        ] {
            assert_eq!(
                find(&worlds[0], &path).identity(),
                find(&worlds[1], &path).identity(),
                "shared {path:?}"
            );
        }
        let inventories = worlds
            .iter()
            .map(|world| {
                world
                    .declarations()
                    .unwrap()
                    .map(|member| member.identity())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        assert_eq!(inventories[0], inventories[1]);
    }
}

#[test]
fn private_access_stays_root_relative_and_recursive_field_suffixes_terminate() {
    let source = "module Base {private type Hidden=Text public alias Exposed=Hidden \
        public record Node {next:Node;value:Text}} \
        world App inherits Base as base {} \
        create App as app build mainBuild {world app}";
    for graph in live_and_imported(source) {
        let world = graph.worlds().next().unwrap();
        let exposed = find(&world, &["base", "Exposed"]);
        assert_eq!(exposed.name(), "Hidden");
        assert_eq!(exposed.base_type().unwrap().name(), "Text");
        let denied = world
            .lookup_path(&["base".into(), "Hidden".into()])
            .unwrap_err();
        assert_eq!(denied.code(), "E_VISIBILITY");
        assert!(!denied.unsupported());
        let node = find(&world, &["base", "Node"]);
        assert_eq!(
            find(&world, &["base", "Node", "next"])
                .declared_type()
                .unwrap()
                .identity(),
            node.identity()
        );
        assert_eq!(
            find(&world, &["base", "Node", "next", "next", "value"]).identity(),
            find(&world, &["base", "Node", "value"]).identity()
        );
        let missing = world
            .lookup_path(&["base".into(), "Node".into(), "next".into(), "absent".into()])
            .unwrap_err();
        assert_eq!(missing.code(), "E_MEMBER");
    }
}

fn shared_formal_source(middle: &str, edges: &str) -> String {
    format!(
        "module Base[public type T] {{}} create Base[Text] as first create Base[Text] as second \
        {middle} world App {{{edges}}} create App as app build mainBuild {{world app}}"
    )
}

#[test]
fn distinct_shared_providers_remain_ambiguous_with_equal_actual_types() {
    let source = shared_formal_source(
        "",
        "public shared inherit first public shared inherit second",
    );
    for graph in live_and_imported(&source) {
        let world = graph.worlds().next().unwrap();
        let first = find(&world, &["first"]);
        let second = find(&world, &["second"]);
        assert_ne!(first.identity(), second.identity());
        let first_type = first.bindings().next().unwrap().1.declaration().unwrap();
        let second_type = second.bindings().next().unwrap().1.declaration().unwrap();
        assert_eq!(first_type.name(), "Text");
        assert_eq!(first_type.identity(), second_type.identity());
        let error = world.lookup_path(&["T".into()]).unwrap_err();
        assert_eq!(error.code(), "E_AMBIGUOUS");
        assert!(!error.unsupported());
    }
}

#[test]
fn repeated_shared_edges_to_one_provider_deduplicate_the_formal() {
    let source = shared_formal_source(
        "",
        "public shared inherit first public shared inherit first",
    );
    for graph in live_and_imported(&source) {
        let world = graph.worlds().next().unwrap();
        let provider = find(&world, &["first"]);
        let actual = provider.bindings().next().unwrap().1.declaration().unwrap();
        let inherited = find(&world, &["T"]);
        assert_eq!(inherited.name(), "Text");
        assert_eq!(inherited.identity(), actual.identity());
    }
}

#[test]
fn shared_diamond_to_one_provider_deduplicates_the_formal() {
    let source = shared_formal_source(
        "module Left[component C] {public shared inherit C} \
        module Right[component C] {public shared inherit C} \
        create Left[first] as left create Right[first] as right",
        "public shared inherit left public shared inherit right",
    );
    for graph in live_and_imported(&source) {
        let world = graph.worlds().next().unwrap();
        let provider = find(&world, &["first"]);
        let actual = provider.bindings().next().unwrap().1.declaration().unwrap();
        let inherited = find(&world, &["T"]);
        assert_eq!(inherited.name(), "Text");
        assert_eq!(inherited.identity(), actual.identity());
        let left = find(&world, &["left"]);
        let right = find(&world, &["right"]);
        assert_ne!(left.identity(), right.identity());
        for facade in [left, right] {
            assert_eq!(
                facade
                    .bindings()
                    .next()
                    .unwrap()
                    .1
                    .declaration()
                    .unwrap()
                    .identity(),
                provider.identity()
            );
        }
    }
}
