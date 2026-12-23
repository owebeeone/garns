//! Runtime declarations share one checker between library and selected visits.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;

fn verify(body: &str, error: Option<&str>, graph: bool) {
    let parser = Parser::embedded().unwrap();
    let source =
        format!("world Demo {{ {body} }} create Demo as demo build mainBuild {{ world demo }}");
    let files = [("main.garns".to_owned(), source)];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(false, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        let diagnostics = &report["diagnostics"];
        assert_eq!(report["passed"], error.is_none(), "{body}: {diagnostics}");
        if let Some(code) = error {
            assert!(
                diagnostics
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == code),
                "{body}: {diagnostics}"
            );
        }
    }
    if graph {
        let live = docs.checked_graph("main.garns", 128).unwrap();
        let json = live.to_json().unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&json).unwrap().to_json().unwrap(),
            json
        );
    }
}

#[test]
fn local_index() {
    verify("predicate p(xs:list[Integer]) = xs[0] > 0", None, true);
}
#[test]
fn returns() {
    verify("operation Echo(value:Text) {returns {value}}", None, true);
}
#[test]
fn authority() {
    verify("operation write() {final authority {false}}", None, true);
}
#[test]
fn inline() {
    verify(
        "operation Echo(x:{field:Text}) {returns {x.field}}",
        None,
        true,
    );
    verify(
        "operation Echo(x:{field:Text}) {final authority {x.field == \"ok\"}}",
        None,
        true,
    );
}

#[test]
fn indexed_parameters_preserve_index_and_element_types() {
    verify(
        "predicate p(xs:list[list[Integer]],i:Integer) = xs[i][0] > 0",
        None,
        true,
    );
    verify(
        "predicate p(xs:list[Integer]) = xs[\"zero\"] > 0",
        Some("E_INDEX_TYPE"),
        false,
    );
    verify(
        "predicate p(xs:list[Integer]) = xs[0][0] > 0",
        Some("E_INDEX_TYPE"),
        false,
    );
}

#[test]
fn structural_argument_cannot_use_its_siblings_field() {
    let parser = Parser::embedded().unwrap();
    let source = "world W {operation f(x:{label:Text},y:{label:Text}) {returns {x.label}}} create W as w build mainBuild {world w}";
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let graph = docs
        .checked_graph("main.garns", 128)
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&graph).unwrap().to_json().unwrap(),
        graph
    );
    let mut doc: serde_json::Value = serde_json::from_str(&graph).unwrap();
    let nodes = doc["nodes"].as_object_mut().unwrap();
    let find = |arg| {
        nodes
            .iter()
            .find(|(_, v)| v["path"] == serde_json::json!(["w", "f", arg, "label"]))
            .unwrap()
            .0
            .clone()
    };
    let (x, y) = (find("x"), find("y"));
    let edge = nodes
        .values_mut()
        .find(|n| n["name_details"]["referenced_declaration"]["ref"] == x)
        .unwrap();
    edge["name_details"]["referenced_declaration"]["ref"] = y.into();
    assert!(ResolvedGraph::from_json(&doc.to_string()).is_err());
}

#[test]
fn inline_types_are_proved_before_graph_publication() {
    for body in [
        "operation g() {} operation f(x:{field:g}) {}",
        "operation f(x:{field:f}) {}",
    ] {
        verify(body, Some("E_TYPE"), false);
    }
    verify(
        "record R {id:Integer} resource Rows of R {identity(id) supplied} operation f(x:{a:identity[Rows]}) {}",
        Some("E_NATIVE_REPORT_UNSUPPORTED"),
        false,
    );
    verify("record R {id:Integer} operation f(x:{a:R}) {}", None, true);
    verify(
        "record R {label:Text} operation f(x:{field:R}) {returns {x.field}}",
        None,
        true,
    );
    verify(
        "enum Colour {red,blue} operation f(x:{a:Colour}) {}",
        None,
        true,
    );
}

#[test]
fn structural_record_cannot_be_redirected_to_another_instance() {
    let parser = Parser::embedded().unwrap();
    let source = "module A {public record R {label:Text} public operation f(x:{field:R}) {}} world W {public create A as a public create A as b} create W as w build mainBuild {world w}";
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let graph = docs
        .checked_graph("main.garns", 128)
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&graph).unwrap().to_json().unwrap(),
        graph
    );
    let mut doc: serde_json::Value = serde_json::from_str(&graph).unwrap();
    let nodes = doc["nodes"].as_object_mut().unwrap();
    let other = nodes
        .iter()
        .find(|(_, v)| v["path"] == serde_json::json!(["w", "b", "R"]))
        .unwrap()
        .0
        .clone();
    let field = nodes
        .values_mut()
        .find(|n| n["path"] == serde_json::json!(["w", "a", "f", "x", "field"]))
        .unwrap();
    assert!(
        field["details"]["declared_type"]["ref"].is_string(),
        "{field}"
    );
    field["details"]["declared_type"]["ref"] = other.into();
    assert!(ResolvedGraph::from_json(&doc.to_string()).is_err());
}

#[test]
fn structural_type_arguments_are_checked_through_all_union_arms() {
    for ty in [
        "f | Text",
        "Text | g",
        "list[f | Text]",
        "object[Text,g]",
        "object[f,Text]",
    ] {
        verify(
            &format!("operation g() {{}} operation f(x:{{field:{ty}}}) {{returns {{x.field}}}}"),
            Some("E_TYPE"),
            false,
        );
    }
    for ty in [
        "Text | Boolean",
        "object[Text,Boolean]",
        "list[Text | Integer]",
    ] {
        verify(
            &format!("operation f(x:{{field:{ty}}}) {{returns {{x.field}}}}"),
            None,
            true,
        );
    }
}
