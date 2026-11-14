//! Existing Taut facet records preserve checked contracts without evaluation.
use garns_resolver::resolved_graph::ResolvedGraph;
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
    mut details: Value,
    owner: Option<u64>,
    context: Option<u64>,
    authored: bool,
) -> Value {
    if view == "field" {
        details["default_expressions"] = reference(1);
        details["policy_expressions"] = reference(1);
    }

    let path = if owner.is_some() {
        vec!["app", name]
    } else {
        vec![name]
    };
    json!({"tag":"declaration","view":view,"kind":kind,"name":name,"path":path,"origin":if authored {json!({"source":"s-0000000000000001","line":1,"column":1,"end_line":1,"end_column":2})} else {Value::Null},"bindings":reference(1),"arguments":reference(1),"template_requirements":reference(1),"target_scopes":reference(1),"alias_target":null,"constant_value":null,"owner":owner.map(reference),"component_view":context.map(reference),"referent":null,"role_owner":null,"semantic_reference":null,"details":details})
}
fn fixture() -> Value {
    let mut nodes = serde_json::Map::new();
    for (id, node) in [
        (1, sequence(&[])),
        (2, sequence(&[5, 6, 8, 30, 40])),
        (20, sequence(&[6])),
        (21, sequence(&[101, 102, 103, 104])),
        (22, sequence(&[5, 8, 30, 40])),
        (
            3,
            declaration(
                "world",
                "world",
                "App",
                json!({"declarations":reference(2),"primary_view":reference(100),"lookups":reference(21)}),
                None,
                Some(100),
                true,
            ),
        ),
        (
            4,
            declaration("declaration", "world", "App", json!({}), None, None, true),
        ),
        (
            5,
            declaration(
                "type",
                "record",
                "Row",
                json!({"base_type":null,"requires":reference(1),"fields":reference(20)}),
                Some(3),
                Some(100),
                true,
            ),
        ),
        (
            6,
            declaration(
                "field",
                "field",
                "id",
                json!({"declared_type":reference(7)}),
                Some(5),
                Some(100),
                true,
            ),
        ),
        (
            7,
            declaration(
                "type",
                "builtin_type",
                "Integer",
                json!({"base_type":null,"requires":reference(1),"fields":reference(1)}),
                None,
                None,
                false,
            ),
        ),
        (
            8,
            declaration(
                "resource",
                "target",
                "Rows",
                json!({"row_type":reference(5),"fields":reference(20),"identity_paths":[["id"]],"constraints":reference(66),"target_name":reference(90)}),
                Some(3),
                Some(100),
                true,
            ),
        ),
        (
            30,
            declaration(
                "type",
                "type",
                "Bounded",
                json!({"base_type":reference(7),"requires":reference(60),"fields":reference(1)}),
                Some(3),
                Some(100),
                true,
            ),
        ),
        (
            40,
            declaration(
                "concept",
                "concept",
                "Ready",
                json!({"condition":reference(32)}),
                Some(3),
                Some(100),
                true,
            ),
        ),
        (
            31,
            json!({"tag":"expression","view":"structural","syntax_kind":"comparison","children":reference(61),"result_type":reference(70),"syntax":reference(50),"details":{}}),
        ),
        (
            32,
            json!({"tag":"expression","view":"literal","syntax_kind":"true","children":reference(1),"result_type":reference(70),"syntax":reference(51),"details":{"value":reference(35)}}),
        ),
        (
            33,
            json!({"tag":"expression","view":"validation_input","syntax_kind":"validation_input","children":reference(1),"result_type":reference(7),"syntax":reference(52),"details":{"validation_owner":reference(30)}}),
        ),
        (
            34,
            json!({"tag":"expression","view":"literal","syntax_kind":"number","children":reference(1),"result_type":reference(7),"syntax":reference(53),"details":{"value":reference(36)}}),
        ),
        (35, json!({"tag":"value","kind":"boolean","value":true})),
        (
            36,
            json!({"tag":"value","kind":"decimal_literal","value":{"sign":"positive","coefficient":"0","exponent":"0"}}),
        ),
        (60, sequence(&[31])),
        (61, sequence(&[33, 34])),
        (62, sequence(&[52, 54, 53])),
        (63, sequence(&[55])),
        (64, sequence(&[56])),
        (65, sequence(&[57])),
        (66, sequence(&[58])),
        (67, sequence(&[59, 80, 81, 86])),
        (84, sequence(&[82])),
        (85, sequence(&[83])),
        (
            70,
            declaration(
                "type",
                "builtin_type",
                "Boolean",
                json!({"base_type":null,"requires":reference(1),"fields":reference(1)}),
                None,
                None,
                false,
            ),
        ),
        (
            90,
            json!({"tag":"target_attachment","module":reference(91),"owner_path":["app","Rows"],"origin":null}),
        ),
        (
            91,
            declaration(
                "declaration",
                "module",
                "Provider",
                json!({}),
                None,
                None,
                true,
            ),
        ),
        (
            100,
            json!({"tag":"component_view","projection_of":null,"projection_members":[],"member_lookup_status":"complete","role":"created_primary","component":reference(3),"facade":reference(3),"definition":reference(4),"bindings":reference(1),"members":reference(22),"edges":reference(1),"lexical_scopes":[]}),
        ),
    ] {
        nodes.insert(key(id), node);
    }
    nodes.get_mut(&key(3)).unwrap()["path"] = json!(["app", "App"]);
    nodes.get_mut(&key(6)).unwrap()["path"] = json!(["app", "Row", "id"]);
    let mut contextual = nodes[&key(6)].clone();
    contextual["owner"] = Value::Null;
    contextual["component_view"] = Value::Null;
    contextual["referent"] = reference(6);
    contextual["role_owner"] = reference(8);
    nodes.insert(key(500), contextual);
    nodes.get_mut(&key(8)).unwrap()["component_view"] = reference(600);
    nodes.insert(
        key(601),
        declaration("declaration", "target", "Rows", json!({}), None, None, true),
    );
    nodes.insert(key(600), json!({"tag":"component_view","role":"definition","component":null,"facade":reference(8),"definition":reference(601),"bindings":reference(1),"members":reference(1),"edges":reference(1),"lexical_scopes":[],"projection_of":null,"projection_members":[],"member_lookup_status":"complete"}));
    nodes.insert(key(602), json!({"tag":"lookup","root_world":reference(3),"context_view":reference(600),"mode":"member","path":["id"],"outcome":"found","selected_source":reference(6),"target":reference(500),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null}));
    nodes.insert(key(21), sequence(&[101, 102, 103, 104, 602]));
    for (id, kind, children) in [
        (50, "comparison", 62),
        (51, "true", 63),
        (52, "validation_input", 64),
        (53, "number", 65),
        (58, "unique_clause", 67),
        (81, "path", 84),
        (82, "name", 85),
    ] {
        nodes.insert(key(id),json!({"tag":"syntax","form":"tree","kind":kind,"text":null,"children":reference(children),"origin":null}));
    }
    for (id, kind, text) in [
        (54, "GTE", ">="),
        (55, "KW_TRUE", "true"),
        (56, "DOLLAR", "$"),
        (57, "NUMBER", "0"),
        (59, "KW_UNIQUE", "unique"),
        (80, "LPAR", "("),
        (83, "VALUE_NAME", "id"),
        (86, "RPAR", ")"),
    ] {
        nodes.insert(key(id),json!({"tag":"syntax","form":"token","kind":kind,"text":text,"children":reference(1),"origin":null}));
    }
    for (id, name, target) in [
        (101, "Row", 5),
        (102, "Rows", 8),
        (103, "Bounded", 30),
        (104, "Ready", 40),
    ] {
        nodes.insert(key(id),json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":[name],"outcome":"found","selected_source":reference(target),"target":reference(target),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null}));
    }
    nodes.get_mut(&key(102)).unwrap()["continuation_view"] = reference(600);
    json!({"format":"garns.resolved-graph","version":2,"state":"complete","sources":[{"id":"s-0000000000000001","path":"synthetic.garns"}],"roots":[{"role":"world","selector":["app"],"source":"s-0000000000000001","state":"complete","node":reference(3),"diagnostics":[],"generic_dependencies":[]}],"nodes":nodes,"diagnostics":[],"generic_dependencies":[]})
}
#[test]
fn checked_facets_round_trip_all_specialized_links_without_resolution() {
    let graph = ResolvedGraph::from_json(&fixture().to_string()).unwrap();
    let world = graph.worlds().next().unwrap();
    let declarations = world.declarations().unwrap().collect::<Vec<_>>();
    let bounded = declarations
        .iter()
        .find(|node| node.name() == "Bounded")
        .unwrap();
    assert_eq!(bounded.base_type().unwrap().name(), "Integer");
    let requirement = bounded.requires().unwrap().next().unwrap();
    let input = requirement
        .children()
        .find(|expression| expression.view() == "validation_input")
        .unwrap();
    assert_eq!(
        input.validation_owner().unwrap().identity(),
        bounded.identity()
    );
    assert_eq!(input.result_type().unwrap().name(), "Integer");
    let concept = declarations
        .iter()
        .find(|node| node.name() == "Ready")
        .unwrap();
    assert_eq!(concept.condition().unwrap().view(), "literal");
    let resource = declarations
        .iter()
        .find(|node| node.name() == "Rows")
        .unwrap();
    let constraint = resource.constraints().unwrap().next().unwrap();
    assert_eq!(constraint.kind(), "unique_clause");
    assert_eq!(constraint.children().next().unwrap().text(), Some("unique"));
    let attachment = resource.target_name().unwrap();
    assert_eq!(attachment.module().name(), "Provider");
    assert_eq!(attachment.owner_path(), ["app", "Rows"]);
    let text = graph.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
    assert!(graph.route_audit().scheduler.is_empty());
}
#[test]
fn facets_reject_wrong_reference_categories_and_do_not_drop_payloads() {
    for mutation in 0..7 {
        let mut document = fixture();
        match mutation {
            0 => {
                document["nodes"][key(30)]["details"]["base_type"] = reference(35);
            }
            1 => {
                document["nodes"][key(30)]["details"]["requires"] = reference(20);
            }
            2 => {
                document["nodes"][key(40)]["details"]["condition"] = reference(50);
            }
            3 => {
                document["nodes"][key(8)]["details"]["constraints"] = reference(60);
            }
            4 => {
                document["nodes"][key(90)]["module"] = reference(5);
            }
            5 => {
                document["nodes"][key(90)]["owner_path"] = json!(["wrong"]);
            }
            6 => {
                document["nodes"][key(33)]["details"]["validation_owner"] = reference(5);
            }
            _ => {
                unreachable!();
            }
        }
        assert_eq!(
            ResolvedGraph::from_json(&document.to_string())
                .unwrap_err()
                .code(),
            "E_GRAPH_FORMAT"
        );
    }
}

#[test]
fn concept_boolean_constants_preserve_false_and_never_become_alias_values() {
    for value in [false, true] {
        let mut document = fixture();
        document["nodes"][key(40)]["constant_value"] = reference(35);
        document["nodes"][key(35)]["value"] = json!(value);
        if !value {
            document["nodes"][key(32)]["syntax_kind"] = json!("false");
            document["nodes"][key(51)]["kind"] = json!("false");
            document["nodes"][key(55)]["kind"] = json!("KW_FALSE");
            document["nodes"][key(55)]["text"] = json!("false");
        }
        let live = ResolvedGraph::from_json(&document.to_string()).unwrap();
        let text = live.to_json().unwrap();
        for graph in [live, ResolvedGraph::from_json(&text).unwrap()] {
            let concept = graph
                .worlds()
                .next()
                .unwrap()
                .declarations()
                .unwrap()
                .find(|node| node.name() == "Ready")
                .unwrap();
            assert_eq!(
                concept.constant_value().unwrap().constant(),
                &garns_resolver::resolved_graph::Constant::Boolean(value)
            );
            assert!(concept.alias_target().is_none());
            assert!(concept.alias_value().is_none());
        }
    }
    for mutation in 0..3 {
        let mut document = fixture();
        document["nodes"][key(40)]["constant_value"] = reference(35);
        match mutation {
            0 => {
                document["nodes"][key(40)]["constant_value"] = reference(36);
            }
            1 => {
                document["nodes"][key(35)] = json!({"tag":"value","kind":"integer","value":"1"});
            }
            2 => {
                document["nodes"][key(40)]["alias_target"] = reference(5);
            }
            _ => {
                unreachable!();
            }
        }
        assert_eq!(
            ResolvedGraph::from_json(&document.to_string())
                .unwrap_err()
                .code(),
            "E_GRAPH_FORMAT"
        );
    }
}

#[test]
fn source_constant_observations_require_matching_origin_and_owner_path() {
    let parser = garns_syntax::Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App[value N:Integer] {concept Positive=evaluate(N>0)} create App[1] as app build mainBuild {world app}".into())];
    let graph = garns_resolver::resolved_graph::resolve_application_program(
        &parser,
        &files,
        "main.garns",
        128,
    )
    .unwrap();
    let document: Value = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
    let id = document["nodes"]
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, node)| {
            node["tag"] == "declaration"
                && node["name"] == "<constant>"
                && !node["origin"].is_null()
        })
        .unwrap()
        .0
        .clone();
    ResolvedGraph::from_json(&document.to_string()).unwrap();
    for corruption in 0..4 {
        let mut invalid = document.clone();
        match corruption {
            0 => {
                invalid["nodes"][&id]["origin"] = Value::Null;
            }
            1 => {
                invalid["nodes"][&id]["origin"]["column"] = json!(999);
            }
            2 => {
                invalid["nodes"][&id]["owner"] = Value::Null;
            }
            3 => {
                invalid["nodes"][&id]["path"] = json!(["wrong", "<constant>"]);
            }
            _ => {
                unreachable!();
            }
        }
        assert_eq!(
            ResolvedGraph::from_json(&invalid.to_string())
                .unwrap_err()
                .code(),
            "E_GRAPH_FORMAT",
            "corruption {corruption}"
        );
    }
}

fn concept_application_fixture() -> Value {
    let mut document = fixture();
    let mut selected = declaration(
        "concept",
        "concept",
        "Selected",
        json!({"condition":reference(32)}),
        Some(3),
        Some(100),
        true,
    );
    selected["arguments"] = reference(130);
    let mut scalar = declaration(
        "declaration",
        "value",
        "<constant>",
        json!({}),
        None,
        None,
        false,
    );
    scalar["constant_value"] = reference(35);
    document["nodes"][key(120)] = scalar;
    document["nodes"][key(130)] = sequence(&[7, 120, 7]);
    document["nodes"][key(41)] = selected;
    document["nodes"][key(2)] = sequence(&[5, 6, 8, 30, 40, 41]);
    document["nodes"][key(22)] = sequence(&[5, 8, 30, 40, 41]);
    document["nodes"][key(21)] = sequence(&[101, 102, 103, 104, 105, 602]);
    document["nodes"][key(105)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":["Selected"],"outcome":"found","selected_source":reference(41),"target":reference(41),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null});
    document["nodes"][key(40)]["details"]["condition"] = reference(280);
    document["nodes"][key(280)] = json!({"tag":"expression","view":"concept_application","syntax_kind":"path","children":reference(1),"result_type":reference(70),"syntax":reference(281),"details":{"concept":reference(41),"arguments":reference(130)}});
    document["nodes"][key(281)] = json!({"tag":"syntax","form":"tree","kind":"path","text":null,"children":reference(282),"origin":null});
    document["nodes"][key(282)] = sequence(&[283, 284, 285]);
    for (id, kind, text) in [
        (283, "TYPE_NAME", "Selected"),
        (284, "LSQB", "["),
        (285, "RSQB", "]"),
    ] {
        document["nodes"][key(id)] = json!({"tag":"syntax","form":"token","kind":kind,"text":text,"children":reference(1),"origin":null});
    }
    document
}

#[test]
fn concept_applications_preserve_selected_concept_and_ordered_argument_declarations() {
    for bare in [false, true] {
        let mut document = concept_application_fixture();
        if bare {
            document["nodes"][key(280)]["syntax_kind"] = json!("identifier");
            document["nodes"][key(281)]["kind"] = json!("identifier");
            document["nodes"][key(282)] = sequence(&[283]);
        }
        let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
        let text = graph.to_json().unwrap();
        for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
            let world = graph.worlds().next().unwrap();
            let application = world.find(&["Ready".into()]).unwrap().condition().unwrap();
            assert_eq!(application.view(), "concept_application");
            assert_eq!(application.result_type().unwrap().name(), "Boolean");
            let selected = application.concept().unwrap();
            assert_eq!(
                selected.identity(),
                world.find(&["Selected".into()]).unwrap().identity()
            );
            let arguments = application.concept_arguments().collect::<Vec<_>>();
            let captured = selected
                .arguments()
                .map(|argument| argument.declaration().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(arguments.len(), 3);
            assert_eq!(
                arguments
                    .iter()
                    .map(|argument| argument.identity())
                    .collect::<Vec<_>>(),
                captured
                    .iter()
                    .map(|argument| argument.identity())
                    .collect::<Vec<_>>()
            );
            assert_eq!(arguments[0].identity(), arguments[2].identity());
            assert_eq!(arguments[1].kind().as_str(), "value");
            assert!(matches!(
                arguments[1].constant_value().unwrap().constant(),
                garns_values::Constant::Boolean(true)
            ));
        }
    }
}

#[test]
fn concept_application_payloads_cannot_invent_argument_or_result_categories() {
    for corruption in 0..9 {
        let mut document = concept_application_fixture();
        match corruption {
            0 => {
                document["nodes"][key(280)]["details"]["concept"] = reference(5);
            }
            1 => {
                document["nodes"][key(280)]["result_type"] = reference(7);
            }
            2 => {
                document["nodes"][key(280)]["result_type"] = Value::Null;
            }
            3 => {
                document["nodes"][key(131)] = sequence(&[120, 7, 7]);
                document["nodes"][key(280)]["details"]["arguments"] = reference(131);
            }
            4 => {
                document["nodes"][key(280)]["details"]["arguments"] = reference(1);
            }
            5 => {
                document["nodes"][key(131)] = sequence(&[7, 35, 7]);
                document["nodes"][key(280)]["details"]["arguments"] = reference(131);
            }
            6 => {
                document["nodes"][key(280)]["syntax_kind"] = json!("arithmetic");
                document["nodes"][key(281)]["kind"] = json!("arithmetic");
            }
            7 => {
                document["nodes"][key(41)]["arguments"] = reference(1);
            }
            8 => {
                document["version"] = json!(1);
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
            "corruption {corruption}"
        );
    }
}

#[test]
fn duplicate_constant_payload_records_share_public_identity_without_merging_occurrences() {
    fn references(graph: &ResolvedGraph) -> Vec<garns_resolver::resolved_graph::Declaration> {
        let condition = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["Positive".into()])
            .unwrap()
            .condition()
            .unwrap();
        let mut pending = vec![condition];
        let mut found = Vec::new();
        while let Some(expression) = pending.pop() {
            if let Some(declaration) = expression.referenced_declaration() {
                if declaration.name() == "<constant>" && declaration.origin().is_some() {
                    found.push(declaration);
                }
            }
            pending.extend(expression.children());
        }
        assert_eq!(found.len(), 2);
        assert_ne!(found[0].origin(), found[1].origin());
        found
    }
    let parser = garns_syntax::Parser::embedded().unwrap();
    let files = vec![("main.garns".into(), "world App[value N:Integer] {concept Positive=evaluate(N>N-1)} create App[1] as app build mainBuild {world app}".into())];
    let live = garns_resolver::resolved_graph::resolve_application_program(
        &parser,
        &files,
        "main.garns",
        128,
    )
    .unwrap();
    let original_text = live.to_json().unwrap();
    for graph in [live, ResolvedGraph::from_json(&original_text).unwrap()] {
        let constants = references(&graph);
        assert_eq!(constants[0].identity(), constants[1].identity());
    }
    let mut document: Value = serde_json::from_str(&original_text).unwrap();
    let occurrences = document["nodes"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, node)| {
            node["tag"] == "declaration"
                && node["name"] == "<constant>"
                && !node["origin"].is_null()
        })
        .map(|(id, node)| (id.clone(), node["origin"].clone()))
        .collect::<Vec<_>>();
    assert_eq!(occurrences.len(), 2);
    assert_ne!(occurrences[0].0, occurrences[1].0);
    assert_ne!(occurrences[0].1, occurrences[1].1);
    let value_id = document["nodes"][&occurrences[0].0]["constant_value"]["ref"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        document["nodes"][&occurrences[1].0]["constant_value"]["ref"],
        value_id
    );
    let duplicate_id = key(0xffff_ffff_fffe_0001);
    document["nodes"][&duplicate_id] = document["nodes"][&value_id].clone();
    document["nodes"][&occurrences[1].0]["constant_value"] = json!({"ref":duplicate_id});
    for different_payload in [false, true] {
        let mut candidate = document.clone();
        if different_payload {
            candidate["nodes"][&duplicate_id]["value"] = json!("2");
        }
        let imported = ResolvedGraph::from_json(&candidate.to_string()).unwrap();
        let constants = references(&imported);
        assert_eq!(
            constants[0].identity() == constants[1].identity(),
            !different_payload
        );
        let preserved: Value = serde_json::from_str(&imported.to_json().unwrap()).unwrap();
        for (id, origin) in &occurrences {
            assert_eq!(preserved["nodes"][id]["origin"], *origin);
        }
        assert_eq!(
            preserved["nodes"][&occurrences[0].0]["constant_value"]["ref"],
            value_id
        );
        assert_eq!(
            preserved["nodes"][&occurrences[1].0]["constant_value"]["ref"],
            duplicate_id
        );
    }
}

#[test]
fn only_the_current_version_is_accepted_before_record_linking() {
    for version in [0, 1, 3, 999] {
        let error = ResolvedGraph::from_json(&json!({"version":version}).to_string()).unwrap_err();
        assert_eq!(error.code(), "E_GRAPH_FORMAT");
        assert!(
            error.to_string().contains("unsupported graph version"),
            "{error}"
        );
    }
}

fn semantic_occurrence_fixture() -> Value {
    let mut document = concept_application_fixture();
    let mut argument = document["nodes"][key(7)].clone();
    argument["semantic_reference"] = reference(7);
    document["nodes"][key(143)] = argument;
    let mut constant = document["nodes"][key(120)].clone();
    constant["origin"] =
        json!({"source":"s-0000000000000001","line":1,"column":100,"end_line":1,"end_column":101});
    document["nodes"][key(144)] = constant;
    document["nodes"][key(132)] = sequence(&[143, 144, 143]);
    let mut concept = document["nodes"][key(41)].clone();
    concept["owner"] = Value::Null;
    concept["component_view"] = Value::Null;
    concept["semantic_reference"] = reference(41);
    concept["arguments"] = reference(132);
    document["nodes"][key(142)] = concept;
    document["nodes"][key(280)]["details"]["concept"] = reference(142);
    document["nodes"][key(280)]["details"]["arguments"] = reference(132);
    document
}

#[test]
fn semantic_occurrences_keep_nested_observations_and_canonical_identity() {
    let document = semantic_occurrence_fixture();
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let canonical = world.find(&["Selected".into()]).unwrap();
        let application = world.find(&["Ready".into()]).unwrap().condition().unwrap();
        let occurrence = application.concept().unwrap();
        assert_eq!(occurrence.identity(), canonical.identity());
        let actuals = occurrence
            .arguments()
            .map(|actual| actual.declaration().unwrap())
            .collect::<Vec<_>>();
        let canonical_actuals = canonical
            .arguments()
            .map(|actual| actual.declaration().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(actuals.len(), canonical_actuals.len());
        for (actual, canonical) in actuals.iter().zip(&canonical_actuals) {
            assert_eq!(actual.identity(), canonical.identity());
        }
        assert_eq!(actuals[1].origin().unwrap().column, 100);
        assert!(canonical_actuals[1].origin().is_none());
        assert_eq!(
            application
                .concept_arguments()
                .map(|actual| actual.identity())
                .collect::<Vec<_>>(),
            actuals
                .iter()
                .map(|actual| actual.identity())
                .collect::<Vec<_>>()
        );
        let output: Value = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
        assert_eq!(
            output["nodes"][key(142)]["semantic_reference"],
            reference(41)
        );
        assert_eq!(
            output["nodes"][key(143)]["semantic_reference"],
            reference(7)
        );
    }
}

#[test]
fn semantic_occurrences_reject_chains_forged_facets_and_changed_actuals() {
    for corruption in 0..9 {
        let mut document = semantic_occurrence_fixture();
        match corruption {
            0 => {
                document["nodes"][key(142)]["semantic_reference"] = reference(142);
            }
            1 => {
                document["nodes"][key(142)]["semantic_reference"] = reference(7);
            }
            2 => {
                document["nodes"][key(145)] = document["nodes"][key(142)].clone();
                document["nodes"][key(142)]["semantic_reference"] = reference(145);
            }
            3 => {
                document["nodes"][key(160)] = json!({"tag":"value","kind":"integer","value":"1"});
                document["nodes"][key(144)]["constant_value"] = reference(160);
            }
            4 => {
                document["nodes"][key(132)] = sequence(&[144, 143, 143]);
            }
            5 => {
                document["nodes"][key(142)]["details"]["condition"] = reference(280);
            }
            6 => {
                document["nodes"][key(144)]["semantic_reference"] = reference(120);
            }
            7 => {
                document["nodes"][key(22)] = sequence(&[5, 8, 30, 40, 41, 142]);
            }
            8 => {
                document["nodes"][key(170)] =
                    json!({"tag":"binding","formal":reference(171),"actual":reference(143)});
                document["nodes"][key(171)] = declaration(
                    "declaration",
                    "parameter",
                    "T",
                    json!({}),
                    Some(172),
                    None,
                    true,
                );
                document["nodes"][key(172)] = declaration(
                    "declaration",
                    "module",
                    "Family",
                    json!({}),
                    None,
                    None,
                    true,
                );
                document["nodes"][key(173)] = sequence(&[170]);
                document["nodes"][key(142)]["bindings"] = reference(173);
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
            "corruption {corruption}"
        );
    }
}

#[test]
fn literal_payloads_do_not_manufacture_missing_type_observations() {
    let mut document = fixture();
    document["nodes"][key(801)] = document["nodes"][key(32)].clone();
    document["nodes"][key(802)] = document["nodes"][key(34)].clone();
    for id in [801, 802] {
        document["nodes"][key(id)]["result_type"] = Value::Null;
    }
    document["nodes"][key(803)] = sequence(&[801, 802]);
    document["nodes"][key(800)] = json!({"tag":"expression","view":"structural","syntax_kind":"conjunction","children":reference(803),"result_type":reference(70),"syntax":reference(810),"details":{}});
    document["nodes"][key(810)] = json!({"tag":"syntax","form":"tree","kind":"conjunction","text":null,"children":reference(811),"origin":null});
    document["nodes"][key(811)] = sequence(&[51, 812, 53]);
    document["nodes"][key(812)] = json!({"tag":"syntax","form":"token","kind":"KW_AND","text":"and","children":reference(1),"origin":null});
    document["nodes"][key(40)]["details"]["condition"] = reference(800);
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let condition = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["Ready".into()])
            .unwrap()
            .condition()
            .unwrap();
        assert_eq!(condition.result_type().unwrap().name(), "Boolean");
        let literals = condition.children().collect::<Vec<_>>();
        assert_eq!(literals.len(), 2);
        for literal in &literals {
            assert_eq!(literal.view(), "literal");
            assert!(literal.result_type().is_none());
        }
        assert!(matches!(
            literals[0].value(),
            Some(garns_values::Constant::Boolean(true))
        ));
        assert!(
            matches!(literals[1].runtime_literal(), Some(garns_resolver::resolved_graph::RuntimeLiteral::Decimal { coefficient, .. }) if coefficient == "0")
        );
    }
    let mut integer_payload = document.clone();
    integer_payload["nodes"][key(813)] = json!({"tag":"value","kind":"integer","value":"0"});
    integer_payload["nodes"][key(802)]["details"]["value"] = reference(813);
    assert_eq!(
        ResolvedGraph::from_json(&integer_payload.to_string())
            .unwrap_err()
            .code(),
        "E_GRAPH_FORMAT"
    );
    for (literal, wrong_type) in [(801, 7), (802, 70)] {
        let mut invalid = document.clone();
        invalid["nodes"][key(literal)]["result_type"] = reference(wrong_type);
        assert_eq!(
            ResolvedGraph::from_json(&invalid.to_string())
                .unwrap_err()
                .code(),
            "E_GRAPH_FORMAT"
        );
    }
}

fn requirement_attachment_fixture() -> Value {
    let mut document = fixture();
    document["nodes"][key(40)]["path"] = json!(["app", "inner", "Ready"]);
    document["nodes"][key(40)]["template_requirements"] = reference(903);
    document["nodes"][key(40)]["target_scopes"] = reference(900);
    document["nodes"][key(900)] = sequence(&[901, 902]);
    document["nodes"][key(901)] = json!({"tag":"target_attachment","module":reference(91),"owner_path":["app"],"origin":{"source":"s-0000000000000001","line":1,"column":12,"end_line":1,"end_column":13}});
    document["nodes"][key(902)] = json!({"tag":"target_attachment","module":reference(92),"owner_path":["app","inner"],"origin":{"source":"s-0000000000000001","line":1,"column":22,"end_line":1,"end_column":23}});
    document["nodes"][key(92)] = declaration(
        "declaration",
        "module",
        "Other",
        json!({}),
        None,
        None,
        true,
    );
    document["nodes"][key(903)] = sequence(&[904, 905]);
    for (id, role, column) in [(904, "family", 50), (905, "local", 80)] {
        document["nodes"][key(id)] = json!({"tag":"requirement","role":role,"expression":reference(32),"origin":{"source":"s-0000000000000001","line":1,"column":column,"end_line":1,"end_column":column+1}});
    }
    document
}

#[test]
fn requirements_and_target_scopes_preserve_checked_order_and_origins() {
    let document = requirement_attachment_fixture();
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let declaration = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["Ready".into()])
            .unwrap();
        let requirements = declaration.template_requirements().collect::<Vec<_>>();
        assert_eq!(
            requirements
                .iter()
                .map(|requirement| requirement.role())
                .collect::<Vec<_>>(),
            ["family", "local"]
        );
        assert_eq!(
            requirements
                .iter()
                .map(|requirement| requirement.origin().unwrap().column)
                .collect::<Vec<_>>(),
            [50, 80]
        );
        assert_eq!(
            requirements[0].expression().result_type().unwrap().name(),
            "Boolean"
        );
        let scopes = declaration.target_scopes().collect::<Vec<_>>();
        assert_eq!(
            scopes
                .iter()
                .map(|scope| scope.module().name().to_owned())
                .collect::<Vec<_>>(),
            ["Provider", "Other"]
        );
        assert_eq!(scopes[0].owner_path(), &["app"]);
        assert_eq!(scopes[1].owner_path(), &["app", "inner"]);
        assert_eq!(scopes[0].origin().unwrap().column, 12);
        assert_eq!(scopes[1].origin().unwrap().column, 22);
    }
}

#[test]
fn requirements_and_target_scopes_reject_wrong_unused_links_and_order() {
    for corruption in 0..8 {
        let mut document = requirement_attachment_fixture();
        match corruption {
            0 => {
                document["nodes"][key(904)]["expression"] = reference(5);
            }
            1 => {
                document["nodes"][key(906)] = document["nodes"][key(904)].clone();
                document["nodes"][key(906)]["expression"] = reference(5);
            }
            2 => {
                document["nodes"][key(903)] = sequence(&[905, 904]);
            }
            3 => {
                document["nodes"][key(901)]["module"] = reference(5);
            }
            4 => {
                document["nodes"][key(902)]["owner_path"] = json!(["app"]);
            }
            5 => {
                document["nodes"][key(900)] = sequence(&[902, 901]);
            }
            6 => {
                document["nodes"][key(901)]["owner_path"] = json!(["wrong"]);
            }
            7 => {
                document["nodes"][key(903)] = sequence(&[904, 904]);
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
            "corruption {corruption}"
        );
    }
}
