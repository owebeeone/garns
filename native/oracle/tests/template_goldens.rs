//! Graph acceptance preserves authored aliases and shared semantic targets.
#[path = "support/graph_golden.rs"]
mod graph_golden;

#[test]
fn peeling_matches_the_resolved_graph_json_golden() {
    let (graph, imported) = graph_golden::check(
        include_str!("data/templates/peeling.garns"),
        &[&["Test", "empty"], &["Test", "many"]],
        "templates/peeling.resolved.garns.json",
    );
    for graph in [&graph, &imported] {
        let roots: Vec<_> = graph
            .roots()
            .map(|root| root.declaration().unwrap())
            .collect();
        assert_ne!(roots[0].identity(), roots[1].identity());
        let first = roots[0].alias_target().unwrap();
        let second = roots[1].alias_target().unwrap();
        assert_eq!(first.identity(), second.identity());
        assert_eq!(first.name(), "Integer");
    }
}
