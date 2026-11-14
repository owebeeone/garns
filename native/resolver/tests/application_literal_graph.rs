//! Runtime numeric/null payloads never enter the template-constant category.
use garns_resolver::resolved_graph::{
    resolve_application_program, ResolvedGraph, RuntimeLiteral,
};
use garns_syntax::Parser;
use serde_json::{json, Value};

fn reference(id: u64) -> Value {
    json!({"ref":format!("n-{id:016x}")})
}
fn key(id: u64) -> String {
    format!("n-{id:016x}")
}
fn sequence(items: &[u64]) -> Value {
    json!({"tag":"sequence","length":items.len().to_string(),"representation":{"kind":"items","items":items.iter().map(|&id|reference(id)).collect::<Vec<_>>()}})
}
fn declaration(
    view: &str,
    kind: &str,
    name: &str,
    path: &[&str],
    details: Value,
    owner: Option<u64>,
    component_view: Option<u64>,
    authored: bool,
) -> Value {
    json!({"tag":"declaration","view":view,"kind":kind,"name":name,"path":path,"origin":if authored {json!({"source":"s-0000000000000001","line":1,"column":1,"end_line":1,"end_column":2})} else {Value::Null},"bindings":reference(1),"arguments":reference(1),"template_requirements":reference(1),"target_scopes":reference(1),"alias_target":null,"constant_value":null,"owner":owner.map(reference),"component_view":component_view.map(reference),"details":details})
}
fn fixture(null: bool) -> Value {
    let (syntax_kind, token_kind, spelling) = if null {
        ("null", "KW_NULL", "null")
    } else {
        ("number", "NUMBER", "1.50")
    };
    let mut nodes = serde_json::Map::new();
    for (id, node) in [
        (1, sequence(&[])),
        (2, sequence(&[5])),
        (
            3,
            declaration(
                "world",
                "world",
                "App",
                &["app", "App"],
                json!({"declarations":reference(2),"primary_view":reference(100),"lookups":reference(12)}),
                None,
                Some(100),
                true,
            ),
        ),
        (
            4,
            declaration(
                "declaration",
                "world",
                "App",
                &["App"],
                json!({}),
                None,
                None,
                true,
            ),
        ),
        (
            5,
            declaration(
                "callable",
                "derived",
                "result",
                &["app", "result"],
                json!({"parameters":reference(1),"body":reference(6),"implementation_kind":"garns"}),
                Some(3),
                Some(100),
                true,
            ),
        ),
        (
            6,
            json!({"tag":"expression","view":"literal","syntax_kind":syntax_kind,"children":reference(1),"result_type":reference(7),"syntax":reference(9),"details":{"value":reference(8)}}),
        ),
        (
            7,
            if null {
                declaration(
                    "declaration",
                    "null",
                    "null",
                    &["null"],
                    json!({}),
                    None,
                    None,
                    false,
                )
            } else {
                declaration(
                    "type",
                    "builtin_type",
                    "Integer",
                    &["Integer"],
                    json!({"base_type":null,"requires":reference(1),"fields":reference(1)}),
                    None,
                    None,
                    false,
                )
            },
        ),
        (
            8,
            if null {
                json!({"tag":"value","kind":"null_literal","value":{}})
            } else {
                json!({"tag":"value","kind":"decimal_literal","value":{"sign":"positive","coefficient":"150","exponent":"-2"}})
            },
        ),
        (
            9,
            json!({"tag":"syntax","form":"tree","kind":syntax_kind,"text":null,"children":reference(11),"origin":null}),
        ),
        (
            10,
            json!({"tag":"syntax","form":"token","kind":token_kind,"text":spelling,"children":reference(1),"origin":null}),
        ),
        (11, sequence(&[10])),
        (12, sequence(&[101])),
        (
            100,
            json!({"tag":"component_view","role":"created_primary","component":reference(3),"facade":reference(3),"definition":reference(4),"bindings":reference(1),"members":reference(2),"edges":reference(1),"lexical_scopes":[]}),
        ),
        (
            101,
            json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":["result"],"outcome":"found","selected_source":reference(5),"target":reference(5),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null}),
        ),
    ] {
        nodes.insert(key(id), node);
    }
    json!({"format":"garns.resolved-graph","version":2,"state":"complete","sources":[{"id":"s-0000000000000001","path":"synthetic.garns"}],"roots":[{"role":"world","selector":["app"],"source":"s-0000000000000001","state":"complete","node":reference(3),"diagnostics":[],"generic_dependencies":[]}],"nodes":nodes,"diagnostics":[],"generic_dependencies":[]})
}
fn literal(graph: &ResolvedGraph) -> garns_resolver::resolved_graph::Expression {
    let mut pending = vec![graph
        .worlds()
        .next()
        .unwrap()
        .declarations()
        .unwrap()
        .find(|node| node.name() == "result")
        .unwrap()
        .body()
        .unwrap()];
    loop {
        let expression = pending.pop().expect("authored runtime literal");
        if expression.view() == "literal" {
            return expression;
        }
        pending.extend(expression.children());
    }
}
fn rejected(document: &Value) {
    assert_eq!(
        ResolvedGraph::from_json(&document.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
}

#[test]
fn fixed_decimal_and_null_values_round_trip_without_becoming_constants() {
    for is_null in [false, true] {
        let graph = ResolvedGraph::from_json(&fixture(is_null).to_string()).unwrap();
        let expression = literal(&graph);
        assert!(expression.value().is_none());
        if is_null {
            assert_eq!(expression.runtime_literal(), Some(&RuntimeLiteral::Null));
            let ty = expression.result_type().unwrap();
            assert_eq!(ty.kind().as_str(), "null");
            assert_eq!(ty.name(), "null");
        } else {
            assert_eq!(
                expression.runtime_literal(),
                Some(&RuntimeLiteral::Decimal {
                    negative: false,
                    coefficient: "150".into(),
                    exponent: "-2".into()
                })
            );
            assert_eq!(expression.result_type().unwrap().name(), "Integer");
        }
        let text = graph.to_json().unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
            text
        );
        let records = graph.to_records().unwrap();
        assert_eq!(
            garns_resolver::resolved_graph::records::GraphDocument::from_cbor(&records.to_cbor())
                .unwrap(),
            records
        );
    }
}
#[test]
fn canonical_tuple_payload_validation_has_no_numeric_limits() {
    for (coefficient, exponent) in [
        ("", "0"),
        ("01", "0"),
        ("１", "0"),
        ("1", "+1"),
        ("1", "-0"),
        ("1", "01"),
        ("1", "NaN"),
        ("1", "Infinity"),
        ("1", " 1"),
    ] {
        let mut document = fixture(false);
        document["nodes"][key(8)]["value"]["coefficient"] = json!(coefficient);
        document["nodes"][key(8)]["value"]["exponent"] = json!(exponent);
        rejected(&document);
    }
    let mut document = fixture(false);
    document["nodes"][key(8)]["value"]["coefficient"] = json!("1234567890".repeat(1000));
    document["nodes"][key(8)]["value"]["exponent"] =
        json!("9999999999999999999999999999999999999999");
    ResolvedGraph::from_json(&document.to_string()).unwrap();
}
#[test]
fn runtime_literal_categories_and_semantic_result_types_are_not_interchangeable() {
    for mutation in 0..8 {
        let mut document = fixture(mutation >= 4);
        match mutation {
            0 => {
                document["nodes"][key(8)]["value"]["coefficient"] = json!(1.5);
            }
            1 => {
                document["nodes"][key(8)]["value"]["sign"] = json!("unknown");
            }
            2 => {
                document["nodes"][key(6)]["result_type"] = Value::Null;
            }
            3 => {
                document["nodes"][key(6)]["syntax_kind"] = json!("null");
                document["nodes"][key(9)]["kind"] = json!("null");
            }
            4 => {
                document["nodes"][key(8)]["value"] = Value::Null;
            }
            5 => {
                document["nodes"][key(7)]["owner"] = reference(3);
            }
            6 => {
                document["nodes"][key(7)]["name"] = json!("Integer");
                document["nodes"][key(7)]["path"] = json!(["Integer"]);
            }
            7 => {
                document["nodes"][key(6)]["result_type"] = Value::Null;
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&document);
    }
}
#[test]
fn alias_binding_and_pack_categories_cannot_reference_runtime_values() {
    for null in [false, true] {
        for mutation in 0..3 {
            let mut document = fixture(null);
            let mut alias = declaration(
                "declaration",
                "name_alias",
                "Bad",
                &["Bad"],
                json!({}),
                None,
                None,
                true,
            );
            match mutation {
                0 => {
                    alias["alias_target"] = reference(8);
                    alias["constant_value"] = reference(8);
                }
                1 | 2 => {
                    document["nodes"][key(51)] = declaration(
                        "declaration",
                        "parameter",
                        "T",
                        &["App", "T"],
                        json!({}),
                        Some(4),
                        None,
                        true,
                    );
                    if mutation == 2 {
                        document["nodes"][key(54)] = sequence(&[8]);
                    }
                    document["nodes"][key(52)] = json!({"tag":"binding","formal":reference(51),"actual":reference(if mutation==1 {8}else{54})});
                    document["nodes"][key(53)] = sequence(&[52]);
                    document["nodes"][key(5)]["bindings"] = reference(53);
                    alias["alias_target"] = reference(7);
                }
                _ => {
                    unreachable!();
                }
            }
            document["nodes"][key(50)] = alias;
            rejected(&document);
        }
    }
}
#[test]
fn v1_relabel_does_not_admit_runtime_payloads_or_the_null_type() {
    for null in [false, true] {
        let mut document = fixture(null);
        document["version"] = json!(1);
        let nodes = document["nodes"].as_object_mut().unwrap();
        for node in nodes
            .values_mut()
            .filter(|node| node["tag"] == "declaration")
        {
            node.as_object_mut().unwrap().remove("owner");
            node.as_object_mut().unwrap().remove("component_view");
        }
        nodes.get_mut(&key(3)).unwrap()["details"]
            .as_object_mut()
            .unwrap()
            .remove("primary_view");
        nodes.get_mut(&key(3)).unwrap()["details"]
            .as_object_mut()
            .unwrap()
            .remove("lookups");
        for id in [100, 101, 12] {
            nodes.remove(&key(id));
        }
        rejected(&document);
    }
}
#[test]
fn authored_v2_number_tokens_preserve_scale_and_unary_minus_child() {
    let parser = Parser::embedded().unwrap();
    for token in [
        "1",
        "1.50",
        "0.00",
        "1.2300e4",
        "1e-1000000",
        "1e9999999999999999999",
    ] {
        let source = format!(
            "world App {{derived result = {token}}} create App as app build mainBuild {{world app}}"
        );
        let graph = resolve_application_program(
            &parser,
            &[("synthetic.garns".into(), source)],
            "synthetic.garns",
            128,
        )
        .unwrap();
        assert_eq!(
            literal(&graph).runtime_literal(),
            Some(&RuntimeLiteral::parse_number(token).unwrap())
        );
    }
    let source = "world App {derived result = -1.50} create App as app build mainBuild {world app}";
    let graph = resolve_application_program(
        &parser,
        &[("synthetic.garns".into(), source.into())],
        "synthetic.garns",
        128,
    )
    .unwrap();
    assert_eq!(
        literal(&graph).runtime_literal(),
        Some(&RuntimeLiteral::parse_number("1.50").unwrap())
    );
    let mut pending = vec![graph
        .worlds()
        .next()
        .unwrap()
        .declarations()
        .unwrap()
        .find(|node| node.name() == "result")
        .unwrap()
        .body()
        .unwrap()];
    let mut negate = false;
    while let Some(expression) = pending.pop() {
        negate |= expression.syntax_kind() == "negate";
        pending.extend(expression.children());
    }
    assert!(negate);
    for expression in ["1.5", "null"] {
        let source = format!(
            "world App {{derived result = {expression}}} create App as app build mainBuild {{world app}}"
        );
        assert!(resolve_application_program(
            &parser,
            &[("synthetic.garns".into(), source)],
            "synthetic.garns",
            128
        )
        .is_err());
    }
}

#[test]
fn null_descriptor_is_v2_only_and_type_references_are_not_runtime_constants() {
    let mut v1 = fixture(false);
    v1["version"] = json!(1);
    v1["nodes"][key(8)] = json!({"tag":"value","kind":"integer","value":"150"});
    v1["nodes"][key(55)] = declaration(
        "declaration",
        "null",
        "null",
        &["null"],
        json!({}),
        None,
        None,
        false,
    );
    let nodes = v1["nodes"].as_object_mut().unwrap();
    for node in nodes
        .values_mut()
        .filter(|node| node["tag"] == "declaration")
    {
        node.as_object_mut().unwrap().remove("owner");
        node.as_object_mut().unwrap().remove("component_view");
    }
    nodes.get_mut(&key(3)).unwrap()["details"]
        .as_object_mut()
        .unwrap()
        .remove("primary_view");
    nodes.get_mut(&key(3)).unwrap()["details"]
        .as_object_mut()
        .unwrap()
        .remove("lookups");
    for id in [100, 101, 12] {
        nodes.remove(&key(id));
    }
    rejected(&v1);
    let mut document = fixture(true);
    document["nodes"][key(30)] = declaration(
        "type",
        "record",
        "Row",
        &["app", "Row"],
        json!({"base_type":null,"requires":reference(1),"fields":reference(31)}),
        Some(3),
        Some(100),
        true,
    );
    document["nodes"][key(31)] = sequence(&[32]);
    document["nodes"][key(32)] = declaration(
        "field",
        "field",
        "nil",
        &["app", "Row", "nil"],
        json!({"declared_type":reference(7),"default_expressions":reference(1),"policy_expressions":reference(1)}),
        Some(30),
        Some(100),
        true,
    );
    document["nodes"][key(2)] = sequence(&[5, 30, 32]);
    document["nodes"][key(54)] = sequence(&[5, 30]);
    document["nodes"][key(100)]["members"] = reference(54);
    document["nodes"][key(12)] = sequence(&[101, 102]);
    document["nodes"][key(102)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":["Row"],"outcome":"found","selected_source":reference(30),"target":reference(30),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null});
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let field = graph
        .worlds()
        .next()
        .unwrap()
        .declarations()
        .unwrap()
        .find(|node| node.name() == "nil")
        .unwrap();
    let ty = field.declared_type().unwrap();
    assert_eq!(ty.kind().as_str(), "null");
    assert!(ty.alias_value().is_none());
}

#[test]
fn complete_v2_roots_cannot_hide_a_missing_literal_value_in_structural_syntax() {
    for null in [false, true] {
        let mut document = fixture(null);
        document["nodes"][key(6)]["view"] = json!("structural");
        document["nodes"][key(6)]["details"] = json!({});
        rejected(&document);
        document["nodes"][key(6)]["result_type"] = Value::Null;
        rejected(&document);
    }
}

#[test]
fn contextual_builtin_carriers_preserve_exact_builtin_formal_owners() {
    let parser = Parser::embedded().unwrap();
    let source = "world App {type Maybe = optional[null] type Names = list[Text]} create App as app build mainBuild {world app}";
    let live = resolve_application_program(
        &parser,
        &[("synthetic.garns".into(), source.into())],
        "synthetic.garns",
        128,
    )
    .unwrap();
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        let declarations = graph
            .worlds()
            .next()
            .unwrap()
            .declarations()
            .unwrap()
            .collect::<Vec<_>>();
        for (name, builtin, actual_name) in
            [("Maybe", "optional", "null"), ("Names", "list", "Text")]
        {
            let declaration = declarations
                .iter()
                .find(|declaration| declaration.name() == name)
                .unwrap();
            let carrier = declaration.base_type().unwrap();
            assert_eq!(carrier.name(), builtin);
            let (formal, actual) = carrier
                .bindings()
                .find(|(formal, _)| formal.name() == "T0")
                .unwrap();
            assert_eq!(formal.kind().as_str(), "parameter");
            assert!(formal.origin().is_none());
            assert_eq!(actual.declaration().unwrap().name(), actual_name);
        }
    }
}

#[test]
fn ordinary_callable_reference_prefixes_keep_their_actual_class_after_import() {
    let parser = Parser::embedded().unwrap();
    let source = "world App {predicate check(x:Integer)=x==1 predicate use()=check(1)} create App as app build mainBuild {world app}";
    let live = resolve_application_program(
        &parser,
        &[("synthetic.garns".into(), source.into())],
        "synthetic.garns",
        128,
    )
    .unwrap();
    let text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
        let callable = graph
            .worlds()
            .next()
            .unwrap()
            .declarations()
            .unwrap()
            .find(|node| node.name() == "use")
            .unwrap();
        let mut pending = vec![callable.body().unwrap()];
        let mut found = false;
        while let Some(expression) = pending.pop() {
            if expression.view() == "structural"
                && matches!(
                    expression.syntax_kind(),
                    "name" | "path" | "identifier" | "type_ref" | "callable_path" | "postfix_part"
                )
            {
                if let Some(reference) = expression.result_type() {
                    if reference.name() == "check" {
                        assert!(reference.parameters().is_some());
                        assert!(reference.fields().is_none());
                        found = true;
                    }
                }
            }
            pending.extend(expression.children());
        }
        assert!(
            found,
            "raw callable reference prefix must retain its real declaration result"
        );
    }
}
