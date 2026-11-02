#[path = "support/graph_golden.rs"]
mod graph_golden;
use garns_resolver::resolved_graph::{RootRequest, resolve_program};
use garns_syntax::Parser;

fn graph(
    source: &str,
    selectors: &[&[&str]],
) -> Result<garns_resolver::resolved_graph::ResolvedGraph, garns_resolver::resolved_graph::Error> {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".to_owned(), source.to_owned())];
    let requests: Vec<_> = selectors
        .iter()
        .map(|selector| RootRequest {
            file: "main.garns".to_owned(),
            selector: selector.iter().map(|name| (*name).to_owned()).collect(),
        })
        .collect();
    resolve_program(&parser, &files, &requests, 128)
}

#[test]
fn published_graph_preserves_shared_types_after_the_session_is_gone() {
    let graph = graph(
        include_str!("data/resolved_graph/shared_type.garns"),
        &[&["Data", "User"]],
    )
    .unwrap();
    assert_eq!(graph.node_count(), 4);
    assert_eq!(graph.roots().len(), 1);
    let root = graph.roots().next().unwrap();
    assert_eq!(root.request().selector, ["Data", "User"]);
    let record = root.declaration().unwrap();
    assert_eq!(record.name(), "User");
    assert_eq!(
        record.kind(),
        garns_resolver::declarations::kinds::Kind::Record
    );
    assert_eq!(record.path(), ["Data", "User"]);
    let fields: Vec<_> = record.fields().unwrap().collect();
    assert_eq!(
        fields.iter().map(|f| f.name()).collect::<Vec<_>>(),
        ["id", "owner_id"]
    );
    assert_ne!(fields[0].identity(), fields[1].identity());
    let first = fields[0].declared_type().unwrap();
    let second = fields[1].declared_type().unwrap();
    assert_eq!(first.identity(), second.identity());
    assert_eq!(first.name(), "Integer");
    assert!(first.origin().is_none());
    assert_eq!(fields[0].path(), ["Data", "User", "id"]);
    let origin = fields[0].origin().unwrap();
    assert_eq!(
        (&*origin.file, origin.line, origin.column),
        ("main.garns", 3, 9)
    );
    assert!(origin.end_line.is_some());
    assert!(graph.route_audit().root.is_empty());
    assert!(graph.route_audit().in_task.is_empty());
    assert!(graph.route_audit().scheduler["entry"] > 0);
    assert!(graph.route_audit().scheduler["symbol"] > 0);
    drop(record);
    drop(root);
    drop(graph);
    assert_eq!(
        fields[1].declared_type().unwrap().identity(),
        first.identity()
    );
    assert_eq!(first.fields().unwrap().len(), 0);
}

#[test]
fn roots_share_a_type_but_keep_equal_record_and_field_contents_distinct() {
    let source = "module Data { public record A {id:Integer} public record B {id:Integer} }";
    let graph = graph(source, &[&["Data", "A"], &["Data", "B"], &["Data", "A"]]).unwrap();
    let roots: Vec<_> = graph.roots().map(|r| r.declaration().unwrap()).collect();
    assert_eq!(graph.node_count(), 5);
    assert_eq!(roots[0].identity(), roots[2].identity());
    assert_ne!(roots[0].identity(), roots[1].identity());
    let a = roots[0].fields().unwrap().next().unwrap();
    let b = roots[1].fields().unwrap().next().unwrap();
    assert_ne!(a.identity(), b.identity());
    assert_eq!(
        a.declared_type().unwrap().identity(),
        b.declared_type().unwrap().identity()
    );
    assert_eq!(graph.work().record_visits, 2);
    assert_eq!(graph.work().field_visits, 2);
}

#[test]
fn graph_local_identity_does_not_collide_across_graphs() {
    let source = "module Data {public record Row {id:Integer}}";
    let first = graph(source, &[&["Data", "Row"]]).unwrap();
    let second = graph(source, &[&["Data", "Row"]]).unwrap();
    assert_ne!(
        first
            .roots()
            .next()
            .unwrap()
            .declaration()
            .unwrap()
            .identity(),
        second
            .roots()
            .next()
            .unwrap()
            .declaration()
            .unwrap()
            .identity()
    );
}

#[test]
fn unsupported_shapes_fail_instead_of_publishing_missing_semantics() {
    for source in [
        "record Row[type T] {id:T}",
        "record Row {id:Integer optional}",
        "record Row {id:Integer default 1}",
        "record Row requires false {id:Integer}",
        "record Row {id:list[Integer]}",
        "type Named = Integer; record Row {id:Named}",
        "record Row {id:Integer rule : true}",
    ] {
        let source = format!("module Data {{{source}}}");
        let failure = graph(&source, &[&["Data", "Row"]]).unwrap_err();
        assert_eq!(failure.code(), "E_GRAPH_UNSUPPORTED", "{source}: {failure}");
    }
    for source in [
        "module Data {public alias A=list[Integer]}",
    ] {
        assert_eq!(
            graph(source, &[&["Data", "A"]]).unwrap_err().code(),
            "E_GRAPH_UNSUPPORTED"
        );
    }
    let failure = graph(
        "module Data requires false {public record Row {id:Integer}}",
        &[&["Data", "Row"]],
    )
    .unwrap_err();
    assert_eq!(failure.code(), "E_GRAPH_UNSUPPORTED");
}

#[test]
fn semantic_errors_retain_the_scheduler_diagnostic() {
    let source = "module Data {record Row {id:Missing}}";
    let failure = graph(source, &[&["Data", "Row"]]).unwrap();
    assert_eq!(failure.state(), "failed");
    assert!(failure.roots().next().unwrap().declaration().is_none());
    assert_eq!(failure.diagnostics().len(), 1);
    assert_eq!(failure.diagnostics()[0].code, "E_NAME");
    assert_eq!(
        failure.diagnostics()[0].origin.as_ref().unwrap().file,
        "main.garns"
    );
    assert_eq!(
        failure.diagnostics()[0].origin.as_ref().unwrap().column,
        source.find("Missing").unwrap() + 1
    );
    assert!(
        graph("module Data {record Row {id:Integer}}", &[&["Missing"]])
            .unwrap_err()
            .code()
            == "E_GRAPH_ROOT"
    );
    assert!(
        graph("module Data {record Row {id:Integer}}", &[])
            .unwrap_err()
            .code()
            == "E_GRAPH_ROOT"
    );
}

#[test]
fn field_publication_grows_with_the_input_without_copying_type_nodes() {
    fn run(n: usize) -> [u64; 5] {
        let fields: String = (0..n).map(|i| format!("f{i}:Integer ")).collect();
        let graph = graph(
            &format!("module Data {{record Row {{{fields}}}}}"),
            &[&["Data", "Row"]],
        )
        .unwrap();
        assert!(graph.route_audit().root.is_empty());
        assert!(graph.route_audit().in_task.is_empty());
        assert_eq!(graph.node_count(), n + 2);
        let scheduler_work: u64 = graph.route_audit().scheduler.values().sum();
        let text = graph.to_json().unwrap();
        let imported = garns_resolver::resolved_graph::ResolvedGraph::from_json(&text).unwrap();
        [
            graph.work().field_visits,
            graph.work().published_nodes,
            scheduler_work,
            text.len() as u64,
            imported.work().retained_transport_bytes,
        ]
    }
    let small = run(64);
    let large = run(256);
    for (a, b) in small.into_iter().zip(large) {
        assert!((b as f64) <= 4.5 * (a as f64), "{a} -> {b}");
    }
}

#[test]
fn parsed_document_entry_preserves_the_file_identity_contract() {
    use garns_resolver::resolved_graph::resolve_documents;
    let parser = Parser::embedded().unwrap();
    let (root, _) = parser
        .parse(include_str!("data/resolved_graph/shared_type.garns"))
        .unwrap_or_else(|_| panic!("invalid shared-type fixture"));
    let documents = vec![(r"D:\Project\Main.garns".to_owned(), root)];
    let requests = vec![RootRequest {
        file: "d:/project/main.garns".to_owned(),
        selector: vec!["Data".to_owned(), "User".to_owned()],
    }];
    let graph = resolve_documents(&parser, &documents, &requests, 128).unwrap();
    drop(documents);
    drop(parser);
    let record = graph.roots().next().unwrap().declaration().unwrap();
    assert_eq!(record.origin().unwrap().file, r"D:\Project\Main.garns");
    assert_eq!(record.fields().unwrap().len(), 2);
}

#[test]
fn source_graph_round_trips_through_taut_records_and_json_without_resolution() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let (graph, _) = graph_golden::check(
        include_str!("data/resolved_graph/shared_type.garns"),
        &[&["Data", "User"]],
        "resolved_graph/shared_type.resolved.garns.json",
    );
    let text = graph.to_json().unwrap();

    let records = garns_resolver::resolved_graph::read_records(&text).unwrap();
    let json = garns_resolver::resolved_graph::write_records(&records).unwrap();
    assert_eq!(json, text);
    let restored = ResolvedGraph::from_json(&json).unwrap();
    assert_eq!(restored.node_count(), graph.node_count());
    let record = restored.roots().next().unwrap().declaration().unwrap();
    let fields: Vec<_> = record.fields().unwrap().collect();
    assert_ne!(fields[0].identity(), fields[1].identity());
    assert_eq!(
        fields[0].declared_type().unwrap().identity(),
        fields[1].declared_type().unwrap().identity()
    );
    assert_eq!(restored.to_json().unwrap(), text);
    assert!(restored.route_audit().scheduler.is_empty());
    assert!(restored.route_audit().root.is_empty());
    assert!(restored.route_audit().in_task.is_empty());
    assert_eq!(restored.work().retained_transport_bytes, text.len() as u64);
}

#[test]
fn declaration_hash_ids_survive_unrelated_declarations_and_line_changes() {
    let before = graph(
        "module Data {record User {id:Integer}}",
        &[&["Data", "User"]],
    )
    .unwrap()
    .to_json()
    .unwrap();
    let after = graph(
        "module Data {record Other {text:Text}\n\nrecord User {id:Integer}}",
        &[&["Data", "User"]],
    )
    .unwrap()
    .to_json()
    .unwrap();
    let id = |text: &str| {
        let json: serde_json::Value = serde_json::from_str(text).unwrap();
        json["roots"][0]["node"]["ref"].as_str().unwrap().to_owned()
    };
    assert_eq!(id(&before), id(&after));
    assert_ne!(before, after, "authored coordinates still change");
}

#[test]
fn short_ids_are_emitted_and_long_external_ids_remain_opaque() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let graph = graph(
        include_str!("data/resolved_graph/shared_type.garns"),
        &[&["Data", "User"]],
    )
    .unwrap();
    let mut document: serde_json::Value = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
    assert!(
        document["nodes"]
            .as_object()
            .unwrap()
            .keys()
            .all(|id| id.len() == 18)
    );
    fn long_ids(value: &mut serde_json::Value) {
        match value {
            serde_json::Value::String(id) if id.starts_with("n-") && id.len() == 18 => {
                *id = format!("n-{:0>64}", &id[2..]);
            }
            serde_json::Value::Array(values) => {
                for value in values {
                    long_ids(value);
                }
            }
            serde_json::Value::Object(map) => {
                let previous = std::mem::take(map);
                for (key, mut value) in previous {
                    let key = if key.starts_with("n-") && key.len() == 18 {
                        format!("n-{:0>64}", &key[2..])
                    } else {
                        key
                    };
                    long_ids(&mut value);
                    map.insert(key, value);
                }
            }
            _ => {}
        }
    }
    long_ids(&mut document);
    let external = serde_json::to_string_pretty(&document).unwrap() + "\n";
    let restored = ResolvedGraph::from_json(&external).unwrap();
    assert_eq!(restored.to_json().unwrap(), external);
    assert!(restored.route_audit().scheduler.is_empty());
    let fields: Vec<_> = restored
        .roots()
        .next()
        .unwrap()
        .declaration()
        .unwrap()
        .fields()
        .unwrap()
        .collect();
    assert_eq!(
        fields[0].declared_type().unwrap().identity(),
        fields[1].declared_type().unwrap().identity()
    );
}

#[test]
fn malformed_json_cannot_publish_a_partly_linked_graph() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let graph = graph(
        include_str!("data/resolved_graph/shared_type.garns"),
        &[&["Data", "User"]],
    )
    .unwrap();
    let text = graph.to_json().unwrap();
    assert!(
        ResolvedGraph::from_json(&text.replace("\"version\": 1", "\"version\": 1, \"version\": 1"))
            .is_err()
    );
    let original: serde_json::Value = serde_json::from_str(&text).unwrap();
    for mode in 0..5 {
        let mut value = original.clone();
        match mode {
            0 => value["version"] = serde_json::json!(99),
            1 => {
                value["roots"][0]["node"] = serde_json::json!({"ref":"n-0000000000000000000000000000000000000000000000000000000000000000"})
            }
            2 => value["extra"] = serde_json::json!(true),
            3 => value["state"] = serde_json::json!("pending"),
            4 => {
                let node = value["nodes"]
                    .as_object_mut()
                    .unwrap()
                    .values_mut()
                    .find(|n| n["tag"] == "declaration")
                    .unwrap();
                node.as_object_mut().unwrap().remove("alias_target");
            }
            _ => unreachable!(),
        }
        assert!(
            ResolvedGraph::from_json(&value.to_string()).is_err(),
            "case {mode}"
        );
    }
}

#[test]
fn python_generated_records_write_a_fixture_that_rust_loads() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let graph = graph(
        include_str!("data/resolved_graph/shared_type.garns"),
        &[&["Data", "User"]],
    )
    .unwrap();
    let text = graph.to_json().unwrap();
    let python = std::env::var_os("GARNS_PYTHON").unwrap_or_else(|| {
        if cfg!(windows) {
            "python".into()
        } else {
            "python3".into()
        }
    });
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../garns/resolved_graph/records.py");
    let mut child = Command::new(python)
        .arg(script)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("PYTHONUTF8", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(text.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let fixture = String::from_utf8(output.stdout).unwrap();
    assert_eq!(fixture, text);
    let loaded = garns_resolver::resolved_graph::ResolvedGraph::from_json(&fixture).unwrap();
    let record = loaded.roots().next().unwrap().declaration().unwrap();
    let fields: Vec<_> = record.fields().unwrap().collect();
    assert_eq!(
        fields[0].declared_type().unwrap().identity(),
        fields[1].declared_type().unwrap().identity()
    );
    assert!(loaded.route_audit().scheduler.is_empty());

    let python = std::env::var_os("GARNS_PYTHON").unwrap_or_else(|| {
        if cfg!(windows) {
            "python".into()
        } else {
            "python3".into()
        }
    });
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/resolved_graph/write_fixture.py");
    let output = Command::new(python)
        .arg(fixture)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("PYTHONUTF8", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let loaded = garns_resolver::resolved_graph::ResolvedGraph::from_json(
        &String::from_utf8(output.stdout).unwrap(),
    )
    .unwrap();
    let record = loaded.roots().next().unwrap().declaration().unwrap();
    assert_eq!(record.origin().unwrap().file, "synthetic.garns");
    let fields: Vec<_> = record.fields().unwrap().collect();
    assert_eq!(
        fields[0].declared_type().unwrap().identity(),
        fields[1].declared_type().unwrap().identity()
    );
    assert!(loaded.route_audit().scheduler.is_empty());
}

#[test]
fn scalar_alias_roots_preserve_targets_and_reject_unpublished_results() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let live = graph(
        "module Data {public alias A = Integer; public alias B = Integer}",
        &[&["Data", "A"], &["Data", "B"]],
    )
    .unwrap();
    let text = live.to_json().unwrap();
    let imported = ResolvedGraph::from_json(&text).unwrap();
    for graph in [&live, &imported] {
        let roots: Vec<_> = graph
            .roots()
            .map(|root| root.declaration().unwrap())
            .collect();
        assert_ne!(roots[0].identity(), roots[1].identity());
        assert_eq!(
            roots[0].alias_target().unwrap().identity(),
            roots[1].alias_target().unwrap().identity()
        );
        assert!(roots[0].fields().is_none());
        assert!(roots[0].alias_target().unwrap().alias_target().is_none());
    }
    let error = graph("module Data {public alias A = [1]}", &[&["Data", "A"]]).unwrap_err();
    assert_eq!(error.code(), "E_GRAPH_UNSUPPORTED");
    let mut malformed: serde_json::Value = serde_json::from_str(&text).unwrap();
    let alias = malformed["roots"][0]["node"]["ref"]
        .as_str()
        .unwrap()
        .to_owned();
    malformed["nodes"][&alias]["alias_target"]["ref"] = serde_json::json!(alias);
    assert_eq!(
        ResolvedGraph::from_json(&malformed.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn serialized_node_order_is_stable_across_root_and_input_file_traversal() {
    let parser = Parser::embedded().unwrap();
    let files = vec![
        (
            "left.garns".to_owned(),
            "module Left {public alias A=Integer}".to_owned(),
        ),
        (
            "right.garns".to_owned(),
            "module Right {public alias B=Integer}".to_owned(),
        ),
    ];
    let requests = vec![
        RootRequest {
            file: "left.garns".to_owned(),
            selector: vec!["Left".to_owned(), "A".to_owned()],
        },
        RootRequest {
            file: "right.garns".to_owned(),
            selector: vec!["Right".to_owned(), "B".to_owned()],
        },
    ];
    let original = resolve_program(&parser, &files, &requests, 128)
        .unwrap()
        .to_json()
        .unwrap();
    let mut reverse_files = files.clone();
    reverse_files.reverse();
    let mut reverse_requests = requests.clone();
    reverse_requests.reverse();
    let reversed = resolve_program(&parser, &reverse_files, &reverse_requests, 128)
        .unwrap()
        .to_json()
        .unwrap();
    let first: serde_json::Value = serde_json::from_str(&original).unwrap();
    let mut second: serde_json::Value = serde_json::from_str(&reversed).unwrap();
    // Root order is requested order; node identity and table order are independent.
    second["roots"].as_array_mut().unwrap().reverse();
    assert_eq!(first, second);
    assert_eq!(
        original,
        serde_json::to_string_pretty(&second).unwrap() + "\n"
    );
    let keys: Vec<_> = first["nodes"].as_object().unwrap().keys().collect();
    assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));
    let paths: Vec<_> = first["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|source| source["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["left.garns", "right.garns"]);
    for _ in 0..3 {
        assert_eq!(
            resolve_program(&parser, &files, &requests, 128)
                .unwrap()
                .to_json()
                .unwrap(),
            original
        );
    }
}

#[test]
fn exact_value_nodes_preserve_sharing_types_and_lifetime() {
    use garns_resolver::resolved_graph::{Constant, ResolvedGraph};
    let live = graph(
        "module Data {public alias A=0; public alias B=0; public alias C=false; public alias D=999999999999999999999999999999999999999; public alias E=\"\"}",
        &[&["Data", "A"], &["Data", "B"], &["Data", "C"], &["Data", "D"], &["Data", "E"]],
    ).unwrap();
    let text = live.to_json().unwrap();
    let imported = ResolvedGraph::from_json(&text).unwrap();
    for graph in [live, imported] {
        assert_eq!(graph.node_count(), 9);
        let values: Vec<_> = graph
            .roots()
            .map(|root| root.declaration().unwrap().alias_value().unwrap())
            .collect();
        assert_eq!(values[0].identity(), values[1].identity());
        assert_ne!(values[0].identity(), values[2].identity());
        assert!(matches!(values[2].constant(), Constant::Boolean(false)));
        assert!(
            matches!(values[3].constant(), Constant::Integer(value) if value.to_string()=="999999999999999999999999999999999999999")
        );
        drop(graph);
        assert!(matches!(values[4].constant(), Constant::Text(value) if value.as_str().is_empty()));
    }
    for malformed in ["00", "-0", "+1", "1.0"] {
        let mut document: serde_json::Value = serde_json::from_str(&text).unwrap();
        let value = document["nodes"]
            .as_object_mut()
            .unwrap()
            .values_mut()
            .find(|node| node["tag"] == "value" && node["kind"] == "integer")
            .unwrap();
        value["value"] = serde_json::json!(malformed);
        assert_eq!(
            ResolvedGraph::from_json(&document.to_string())
                .unwrap_err()
                .code(),
            "E_GRAPH_FORMAT"
        );
    }
}

#[test]
fn module_applications_keep_bindings_and_captured_family_identity() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let live = graph(
        include_str!("data/templates/defaults.garns"),
        &[
            &["Test", "dependent_default"],
            &["Test", "formal_default"],
            &["Test", "forwarded_contract"],
        ],
    )
    .unwrap();
    let imported = ResolvedGraph::from_json(&live.to_json().unwrap()).unwrap();
    for graph in [&live, &imported] {
        let targets: Vec<_> = graph
            .roots()
            .map(|root| root.declaration().unwrap().alias_target().unwrap())
            .collect();
        assert_ne!(targets[0].identity(), targets[1].identity());
        assert_eq!(targets[1].identity(), targets[2].identity());
        let names: Vec<_> = targets[1]
            .arguments()
            .map(|argument| argument.declaration().unwrap().name().to_owned())
            .collect();
        assert_eq!(names, ["Boolean", "Integer"]);
        let bindings: Vec<_> = targets[1]
            .bindings()
            .map(|(formal, actual)| {
                (
                    formal.name().to_owned(),
                    actual.declaration().unwrap().name().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            bindings,
            [
                ("A".to_owned(), "Boolean".to_owned()),
                ("B".to_owned(), "Integer".to_owned())
            ]
        );
    }
    let live = graph(
        include_str!("data/templates/expansions.garns"),
        &[
            &["Test", "captured_family"],
            &["Test", "captured_application"],
        ],
    )
    .unwrap();
    let imported = ResolvedGraph::from_json(&live.to_json().unwrap()).unwrap();
    for graph in [&live, &imported] {
        let tuples: Vec<_> = graph
            .roots()
            .map(|root| root.declaration().unwrap().alias_target().unwrap())
            .collect();
        let family_args: Vec<_> = tuples[0].arguments().collect();
        let applied_args: Vec<_> = tuples[1].arguments().collect();
        let family = family_args[0]
            .items()
            .unwrap()
            .next()
            .unwrap()
            .declaration()
            .unwrap();
        let applied = applied_args[0]
            .items()
            .unwrap()
            .next()
            .unwrap()
            .declaration()
            .unwrap();
        assert_eq!(family.name(), applied.name());
        assert_ne!(family.identity(), applied.identity());
        assert_eq!(family.arguments().len(), 0);
        assert_eq!(applied.arguments().len(), 1);
        let bindings: Vec<_> = applied.bindings().collect();
        assert_eq!(bindings[0].0.name(), "Ks");
        assert_eq!(bindings[0].1.items().unwrap().len(), 0);
    }
}

#[test]
fn specialization_formals_with_the_same_path_keep_distinct_identity() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let source = "module Box[type T] {}\nmodule Pick[value Flag:Integer,module F[type T]];\nspecialize[module F[type T]] module Pick[1,F] {public alias Result=F}\nspecialize[module F[type T]] module Pick[2,F] {public alias Result=F}\nmodule Test {public alias A=Pick[1,Box].Result;public alias B=Pick[2,Box].Result}";
    let live = graph(source, &[&["Test", "A"], &["Test", "B"]]).unwrap();
    let imported = ResolvedGraph::from_json(&live.to_json().unwrap()).unwrap();
    for graph in [&live, &imported] {
        let targets: Vec<_> = graph
            .roots()
            .map(|root| root.declaration().unwrap().alias_target().unwrap())
            .collect();
        let first = targets[0]
            .bindings()
            .map(|(formal, _)| formal)
            .find(|formal| formal.name() == "F" && formal.origin().unwrap().line == 3)
            .unwrap();
        let second = targets[1]
            .bindings()
            .map(|(formal, _)| formal)
            .find(|formal| formal.name() == "F" && formal.origin().unwrap().line == 4)
            .unwrap();
        assert_eq!(first.path(), second.path());
        assert_ne!(first.identity(), second.identity());
    }
}

#[test]
fn failed_roots_preserve_the_entry_source_and_successful_siblings() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let parser = Parser::embedded().unwrap();
    let files = vec![
        ("entry.garns".to_owned(), "import \"shared.garns\" as Common module Test {public alias Good=Integer;public alias Bad=Common.Broken.Fail;public alias Other=Text}".to_owned()),
        ("shared.garns".to_owned(), "export module Broken {public alias Fail=Missing}".to_owned()),
    ];
    let requests = ["Good", "Bad", "Other"].map(|name| RootRequest {
        file: "entry.garns".to_owned(),
        selector: vec!["Test".to_owned(), name.to_owned()],
    });
    let live = resolve_program(&parser, &files, &requests, 128).unwrap();
    let text = live.to_json().unwrap();
    let imported = ResolvedGraph::from_json(&text).unwrap();
    for graph in [&live, &imported] {
        assert_eq!(graph.state(), "failed");
        let roots: Vec<_> = graph.roots().collect();
        assert_eq!(
            roots[0]
                .declaration()
                .unwrap()
                .alias_target()
                .unwrap()
                .name(),
            "Integer"
        );
        assert_eq!(
            roots[2]
                .declaration()
                .unwrap()
                .alias_target()
                .unwrap()
                .name(),
            "Text"
        );
        assert_eq!(roots[1].request().file, "entry.garns");
        assert_eq!(roots[1].state(), "failed");
        assert!(roots[1].declaration().is_none());
        let diagnostic = roots[1].diagnostics().next().unwrap();
        assert_eq!(diagnostic.code, "E_NAME");
        assert_eq!(diagnostic.origin.as_ref().unwrap().file, "shared.garns");
    }
    for mode in ["state", "node", "diagnostics", "source"] {
        let mut document: serde_json::Value = serde_json::from_str(&text).unwrap();
        match mode {
            "state" => {
                document["state"] = serde_json::json!("complete");
            }
            "node" => {
                document["roots"][1]["node"] = document["roots"][0]["node"].clone();
            }
            "diagnostics" => {
                document["roots"][1]["diagnostics"] = serde_json::json!([]);
            }
            "source" => {
                document["roots"][1]
                    .as_object_mut()
                    .unwrap()
                    .remove("source");
            }
            _ => unreachable!(),
        }
        assert_eq!(
            ResolvedGraph::from_json(&document.to_string())
                .unwrap_err()
                .code(),
            "E_GRAPH_FORMAT"
        );
    }
    let mut legacy: serde_json::Value = serde_json::from_str(include_str!(
        "data/resolved_graph/shared_type.resolved.garns.json"
    ))
    .unwrap();
    legacy["roots"][0].as_object_mut().unwrap().remove("source");
    let graph = ResolvedGraph::from_json(&legacy.to_string()).unwrap();
    assert_eq!(graph.roots().next().unwrap().request().file, "main.garns");
}
