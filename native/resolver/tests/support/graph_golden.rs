//! Acceptance uses the production graph entry and its complete JSON document.
//! Route and identity assertions stay separate from the serialized semantic data.

use garns_resolver::resolved_graph::{ResolvedGraph, RootRequest, resolve_program};
use garns_syntax::Parser;
use std::path::Path;

pub fn check(source: &str, selectors: &[&[&str]], fixture: &str) -> (ResolvedGraph, ResolvedGraph) {
    let parser = Parser::embedded().unwrap();
    let requests: Vec<_> = selectors
        .iter()
        .map(|selector| RootRequest {
            file: "main.garns".to_owned(),
            selector: selector.iter().map(|part| (*part).to_owned()).collect(),
        })
        .collect();
    let graph = resolve_program(
        &parser,
        &[("main.garns".to_owned(), source.to_owned())],
        &requests,
        4096,
    )
    .unwrap_or_else(|error| panic!("{fixture}: {error}"));
    assert!(
        graph.route_audit().root.is_empty(),
        "{:?}",
        graph.route_audit()
    );
    assert!(
        graph.route_audit().in_task.is_empty(),
        "{:?}",
        graph.route_audit()
    );
    assert!(
        graph
            .route_audit()
            .scheduler
            .get("entry")
            .copied()
            .unwrap_or_default()
            > 0
    );
    let text = graph.to_json().unwrap();
    let mut reverse_requests = requests.clone();
    reverse_requests.reverse();
    let reverse = resolve_program(
        &parser,
        &[("main.garns".to_owned(), source.to_owned())],
        &reverse_requests,
        4096,
    )
    .unwrap();
    assert!(reverse.route_audit().root.is_empty());
    assert!(reverse.route_audit().in_task.is_empty());
    let mut reverse_document: serde_json::Value =
        serde_json::from_str(&reverse.to_json().unwrap()).unwrap();
    // Requested root order is meaningful; every node and ID must be identical.
    reverse_document["roots"].as_array_mut().unwrap().reverse();
    assert_eq!(
        serde_json::to_string_pretty(&reverse_document).unwrap() + "\n",
        text
    );

    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(fixture);
    // D-23 changes one diagnostic and its content-addressed reference.
    // Keep the reviewed capture readable and compare every other byte.
    let expected = if fixture
        == "templates/inline_written_module_families_auto_apply_but_captured_families_do_not.resolved.garns.json"
    {
        let old = std::fs::read_to_string(&path).unwrap();
        let mut doc: serde_json::Value = serde_json::from_str(&old).unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&old).unwrap().to_json().unwrap(),
            old
        );
        let diagnostic = &mut doc["diagnostics"][0];
        assert_eq!(diagnostic["id"], "d-da70a199bad044ce");
        let id = "d-bdc5356ac066caae";
        diagnostic["id"] = id.into();
        diagnostic["message"] = "argument has incompatible kind: captured family M stays unapplied; use an explicit empty application M[] (F[]) before capturing the family".into();
        diagnostic["origin"]["column"] = 348.into();
        diagnostic["related"] = [
            (229, "Test"),
            (330, "D"),
            (93, "X"),
            (1, "M"),
            (184, "Xs"),
            (219, "forwarded argument"),
        ]
        .into_iter()
        .map(|(column, message)| {
            let mut origin = diagnostic["origin"].clone();
            origin["column"] = column.into();
            serde_json::json!({"origin":origin,"message":message})
        })
        .collect();
        doc["roots"][3]["diagnostics"][0] = id.into();
        serde_json::to_string_pretty(&doc).unwrap() + "\n"
    } else {
        if std::env::var_os("GARNS_UPDATE_GRAPH_GOLDENS").as_deref()
            == Some(std::ffi::OsStr::new("1"))
        {
            std::fs::write(&path, &text).unwrap();
        }
        std::fs::read_to_string(&path).unwrap()
    };
    assert_eq!(text, expected, "{}", path.display());
    let imported = ResolvedGraph::from_json(&text).unwrap();
    assert_eq!(imported.to_json().unwrap(), text);
    assert!(imported.route_audit().scheduler.is_empty());
    assert!(imported.route_audit().root.is_empty());
    assert!(imported.route_audit().in_task.is_empty());
    (graph, imported)
}
