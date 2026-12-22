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
fn resource_rules_and_conditional_keys_check_the_row_carrier() {
    let good = r#"intent Code:Text requires length($)<=20
    requires pure function starts(value:Text,prefix:Text):Boolean
    record Item {id:Code active:Boolean}
    resource Items of Item {
        identity(id) supplied
        unique(id) when row.id!="x" and row.active
        unique(active) when not ((starts(id,"z")))
        rule {length(id)<=10}
    }"#;
    verify(good, None, true);
    for (old, new) in [
        ("row.id", "row.active"),
        ("starts(id", "starts(active"),
        ("length(id)", "length(active)"),
        ("length(id)<=10", "length(id)"),
        ("length(id)", "length(missing)"),
    ] {
        verify(&good.replace(old, new), Some("E_COLLECTION_TYPE"), false);
    }
}

#[test]
fn compound_predicates_check_pure_calls_and_parameter_projections() {
    let good = r#"record Entry {label:Text done:Boolean}
    requires pure function accepts(s:Text):Boolean
    predicate allowed(s:Text)=s=="" or accepts(s)
    predicate valid(e:Entry)=(accepts(e.label) and not e.done) or e.done"#;
    verify(good, None, true);
    verify(
        &good.replace("e.label", "e.done"),
        Some("E_ARGUMENT_KIND"),
        false,
    );
    verify(
        &good.replace("e.label", "e.unknown"),
        Some("E_MEMBER"),
        false,
    );
    verify(
        &good.replace("s:Text):Boolean", "s:Text):Integer"),
        Some("E_TYPE"),
        false,
    );
}
fn checked_json(body: &str) -> serde_json::Value {
    let parser = Parser::embedded().unwrap();
    let files = [(
        "main.garns".to_owned(),
        format!("world Demo {{ {body} }} create Demo as demo build mainBuild {{world demo}}"),
    )];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let raw = docs
        .checked_graph("main.garns", 128)
        .unwrap()
        .to_json()
        .unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&raw).unwrap().to_json().unwrap(),
        raw
    );
    serde_json::from_str(&raw).unwrap()
}

#[test]
fn predicate_projection_rejects_a_redirected_same_named_field() {
    let mut graph = checked_json(
        "record First {value:Text} record Second {value:Text}
        requires pure function accepts(s:Text):Boolean
        predicate valid(e:First)=accepts(e.value)",
    );
    let nodes = graph["nodes"].as_object_mut().unwrap();
    let ids = nodes
        .iter()
        .filter(|(_, n)| n["kind"] == "field" && n["name"] == "value")
        .map(|(id, _)| id.clone())
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 2);
    let suffix = nodes
        .values_mut()
        .find(|n| {
            n["syntax_kind"] == "postfix_part"
                && n["name_details"]["referenced_declaration"]["ref"].is_string()
        })
        .unwrap();
    let field = &mut suffix["name_details"]["referenced_declaration"]["ref"];
    *field = ids
        .into_iter()
        .find(|id| field.as_str() != Some(id))
        .unwrap()
        .into();
    assert!(ResolvedGraph::from_json(&graph.to_string()).is_err());
}

#[test]
fn resource_rule_block_validates_each_condition_and_call_argument() {
    let body = "record Item {id:Text} resource Items of Item {
        identity(id) supplied rule: row.id!=\"\"
        rule {length(id)<=3; length(id)>=1;}
    }";
    verify(body, None, true);
    verify(
        &body.replace("length(id)>=1", "length(id)>=false"),
        Some("E_COLLECTION_TYPE"),
        false,
    );
}

#[test]
fn constraint_import_rejects_mismatched_operators() {
    let mut graph = checked_json(
        "record Item {id:Text}
        resource Items of Item { identity(id) supplied rule {length(id)<=3} }",
    );
    let nodes = graph["nodes"].as_object_mut().unwrap();
    let operator = nodes.values_mut().find(|n| n["text"] == "<=").unwrap();
    operator["text"] = ">=".into();
    assert!(ResolvedGraph::from_json(&graph.to_string()).is_err());
}

#[test]
fn ordering_checks_both_declarations_and_numeric_carriers() {
    for op in ["<", "<=", ">", ">="] {
        for (other, right, error) in [
            ("B", "b", Some("E_COLLECTION_TYPE")),
            ("A", "b", None),
            ("B", "2", None),
        ] {
            let body = format!(
                "intent A:Integer requires $<=3 intent B:Integer requires $<=4
                 record R {{a:A b:{other}}}
                 resource Items of R {{identity(a) supplied rule {{a {op} {right}}}}}"
            );
            verify(&body, error, error.is_none());
        }
        verify(
            &format!("record R {{a:Boolean b:Boolean}} resource Items of R {{identity(a) supplied rule {{a {op} b}}}}"),
            Some("E_COLLECTION_TYPE"),
            false,
        );
    }
}
