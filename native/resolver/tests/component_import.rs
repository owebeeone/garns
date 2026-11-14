//! Hand-authored synthetic v2 fixtures exercise import without source resolution.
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
    path: &[&str],
    mut details: Value,
    owner: Option<u64>,
    component_view: Option<u64>,
    authored: bool,
) -> Value {
    if view == "field" {
        details["default_expressions"] = reference(1);
        details["policy_expressions"] = reference(1);
    }

    json!({"tag":"declaration","view":view,"kind":kind,"name":name,"path":path,
        "origin":if authored {json!({"source":"s-0000000000000001","line":1,"column":1,"end_line":1,"end_column":2})} else {Value::Null},
        "bindings":reference(1),"arguments":reference(1),"template_requirements":reference(1),"target_scopes":reference(1),
        "alias_target":null,"constant_value":null,"details":details,
        "owner":owner.map(reference),"component_view":component_view.map(reference),"referent":null,"role_owner":null,"semantic_reference":null})
}
fn fixture() -> Value {
    let mut nodes = serde_json::Map::new();
    for (id, node) in [
        (1, sequence(&[])),
        (2, sequence(&[5, 6, 8, 9])),
        (
            3,
            declaration(
                "world",
                "world",
                "App",
                &["app", "App"],
                json!({"declarations":reference(2),"primary_view":reference(100),"lookups":reference(21)}),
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
                "type",
                "record",
                "Row",
                &["app", "Row"],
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
                &["app", "Row", "id"],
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
                &["Integer"],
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
                &["app", "Rows"],
                json!({"row_type":reference(5),"fields":reference(20),"identity_paths":null,"constraints":reference(1),"target_name":null}),
                Some(3),
                Some(100),
                true,
            ),
        ),
        (
            9,
            declaration(
                "callable",
                "host",
                "check",
                &["app", "check"],
                json!({"parameters":reference(1),"body":null,"implementation_kind":"external"}),
                Some(3),
                Some(100),
                true,
            ),
        ),
        (20, sequence(&[6])),
        (21, sequence(&[101, 102, 103])),
        (22, sequence(&[5, 8, 9])),
        (
            100,
            json!({"tag":"component_view","projection_of":null,"projection_members":[],"member_lookup_status":"complete","role":"created_primary","component":reference(3),"facade":reference(3),"definition":reference(4),"bindings":reference(1),"members":reference(22),"edges":reference(1),"lexical_scopes":[]}),
        ),
    ] {
        nodes.insert(key(id), node);
    }
    let mut contextual = nodes[&key(6)].clone();
    contextual["owner"] = Value::Null;
    contextual["component_view"] = Value::Null;
    contextual["referent"] = reference(6);
    contextual["role_owner"] = reference(8);
    nodes.insert(key(500), contextual);
    nodes.get_mut(&key(8)).unwrap()["component_view"] = reference(600);
    nodes.insert(
        key(601),
        declaration(
            "declaration",
            "target",
            "Rows",
            &["Rows"],
            json!({}),
            None,
            None,
            true,
        ),
    );
    nodes.insert(key(600), json!({"tag":"component_view","role":"definition","component":null,"facade":reference(8),"definition":reference(601),"bindings":reference(1),"members":reference(1),"edges":reference(1),"lexical_scopes":[],"projection_of":null,"projection_members":[],"member_lookup_status":"complete"}));
    nodes.insert(key(602), json!({"tag":"lookup","root_world":reference(3),"context_view":reference(600),"mode":"member","path":["id"],"outcome":"found","selected_source":reference(6),"target":reference(500),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null}));
    nodes.insert(key(21), sequence(&[101, 102, 103, 602]));
    for (id, name, target) in [(101, "Row", 5), (102, "Rows", 8), (103, "check", 9)] {
        nodes.insert(key(id),json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":[name],"outcome":"found","selected_source":reference(target),"target":reference(target),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null}));
    }
    nodes.get_mut(&key(102)).unwrap()["continuation_view"] = reference(600);
    json!({"format":"garns.resolved-graph","version":2,"state":"complete",
        "sources":[{"id":"s-0000000000000001","path":"synthetic.garns"}],
        "roots":[{"role":"world","selector":["app"],"source":"s-0000000000000001","state":"complete","node":reference(3),"diagnostics":[],"generic_dependencies":[]}],
        "nodes":nodes,"diagnostics":[],"generic_dependencies":[]})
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
fn fixed_v2_owned_world_imports_without_resolution_and_preserves_order() {
    let graph = ResolvedGraph::from_json(&fixture().to_string()).unwrap();
    let world = graph.worlds().next().unwrap();
    assert_eq!(
        world
            .declarations()
            .unwrap()
            .map(|node| node.name().to_owned())
            .collect::<Vec<_>>(),
        ["Row", "id", "Rows", "check"]
    );
    let text = graph.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
    assert!(graph.route_audit().scheduler.is_empty());
}

#[test]
fn v2_inventory_is_complete_exact_and_ordered() {
    for removed in 0..4 {
        let mut document = fixture();
        let items = document["nodes"][key(2)]["representation"]["items"]
            .as_array_mut()
            .unwrap();
        items.remove(removed);
        let length = items.len().to_string();
        document["nodes"][key(2)]["length"] = json!(length);
        rejected(&document);
    }
    for inventory in [&[][..], &[5, 6, 8, 9, 4], &[5, 6, 8, 9, 9], &[8, 6, 5, 9]] {
        let mut document = fixture();
        document["nodes"][key(2)] = sequence(inventory);
        rejected(&document);
    }
}

#[test]
fn v2_lookup_completeness_and_payloads_are_not_ordinary_name_misses() {
    for mutation in 0..6 {
        let mut document = fixture();
        match mutation {
            0 => {
                document["nodes"][key(21)] = sequence(&[]);
            }
            1 => {
                document["nodes"][key(21)] = sequence(&[102, 103, 602]);
            }
            2 => {
                document["nodes"][key(101)]["continuation_view"] = reference(100);
            }
            3 => {
                document["nodes"][key(101)]["target"] = reference(100);
            }
            4 => {
                document["nodes"][key(101)]["outcome"] = json!("inaccessible");
            }
            5 => {
                document["nodes"][key(21)] = sequence(&[101, 101, 102, 103, 602]);
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&document);
    }
}

#[test]
fn v2_owner_and_view_references_are_typed_and_acyclic() {
    for mutation in 0..5 {
        let mut document = fixture();
        match mutation {
            0 => {
                document["nodes"][key(6)]["owner"] = reference(100);
            }
            1 => {
                document["nodes"][key(5)]["component_view"] = reference(6);
            }
            2 => {
                document["nodes"][key(3)]["owner"] = reference(6);
            }
            3 => {
                document["nodes"][key(100)]["facade"] = reference(5);
            }
            4 => {
                document["nodes"][key(6)]["owner"] = reference(8);
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&document);
    }
}

fn shared_fixture() -> Value {
    let mut document = fixture();
    let nodes = document["nodes"].as_object_mut().unwrap();
    nodes.insert(key(10), declaration("world","world","Other",&["other","Other"],json!({"declarations":reference(2),"primary_view":reference(200),"lookups":reference(31)}),None,Some(200),true));
    nodes.insert(
        key(11),
        declaration(
            "declaration",
            "world",
            "Other",
            &["Other"],
            json!({}),
            None,
            None,
            true,
        ),
    );
    nodes.insert(key(30), sequence(&[201]));
    nodes.insert(key(31), sequence(&[202, 203, 204, 205]));
    nodes.insert(key(32), sequence(&[9]));
    nodes.insert(key(200),json!({"tag":"component_view","projection_of":null,"projection_members":[],"member_lookup_status":"complete","role":"created_primary","component":reference(10),"facade":reference(10),"definition":reference(11),"bindings":reference(1),"members":reference(1),"edges":reference(30),"lexical_scopes":[]}));
    nodes.insert(key(201),json!({"tag":"component_edge","source_view":reference(200),"target_view":reference(100),"role":"shared_base","alias":null,"visibility":"public","origin":null,"binding_formal":null}));
    for (id, name, target) in [(202, "Row", 5), (203, "Rows", 8), (204, "check", 9)] {
        nodes.insert(key(id),json!({"tag":"lookup","root_world":reference(10),"context_view":reference(200),"mode":"initial","path":[name],"outcome":"found","selected_source":reference(target),"target":reference(target),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null}));
    }
    nodes.get_mut(&key(203)).unwrap()["continuation_view"] = reference(600);
    let mut contextual_lookup = nodes[&key(602)].clone();
    contextual_lookup["root_world"] = reference(10);
    nodes.insert(key(205), contextual_lookup);
    document["roots"].as_array_mut().unwrap().push(json!({"role":"world","selector":["other"],"source":"s-0000000000000001","state":"complete","node":reference(10),"diagnostics":[],"generic_dependencies":[]}));
    document
}

#[test]
fn two_worlds_can_share_exact_provider_declarations_without_reownership() {
    let graph = ResolvedGraph::from_json(&shared_fixture().to_string()).unwrap();
    let worlds = graph.worlds().collect::<Vec<_>>();
    assert_eq!(worlds.len(), 2);
    let declarations = worlds
        .iter()
        .map(|world| world.declarations().unwrap().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    assert_ne!(worlds[0].identity(), worlds[1].identity());
    for (left, right) in declarations[0].iter().zip(&declarations[1]) {
        assert_eq!(left.identity(), right.identity());
    }
    let text = graph.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
}

#[test]
fn unused_alias_cycles_are_rejected_without_following_recursive_field_types() {
    let mut document = fixture();
    let mut left = declaration(
        "declaration",
        "name_alias",
        "Left",
        &["Left"],
        json!({}),
        None,
        None,
        true,
    );
    let mut right = declaration(
        "declaration",
        "name_alias",
        "Right",
        &["Right"],
        json!({}),
        None,
        None,
        true,
    );
    left["alias_target"] = reference(41);
    right["alias_target"] = reference(40);
    document["nodes"][key(40)] = left;
    document["nodes"][key(41)] = right;
    rejected(&document);
    let mut recursive = fixture();
    recursive["nodes"][key(6)]["details"]["declared_type"] = reference(5);
    recursive["nodes"][key(500)]["details"]["declared_type"] = reference(5);
    ResolvedGraph::from_json(&recursive.to_string()).unwrap();
}

fn named_bound_bases_fixture() -> Value {
    let mut document = fixture();
    let nodes = document["nodes"].as_object_mut().unwrap();
    for id in [5, 6, 8, 9, 20, 22, 101, 102, 103, 500, 600, 601, 602] {
        nodes.remove(&key(id));
    }
    nodes.insert(key(2), sequence(&[45, 46, 47, 48]));
    nodes.insert(
        key(21),
        sequence(&[301, 302, 303, 304, 305, 306, 307, 308, 313, 314]),
    );
    for (id, context) in [(313, 300), (314, 400)] {
        nodes.insert(key(id), json!({"tag":"lookup","root_world":reference(3),"context_view":reference(context),"mode":"member","path":["Surface"],"outcome":"unavailable","selected_source":null,"target":null,"continuation_view":null,"candidates":reference(1),"unavailable_reason":"unsupported"}));
    }
    nodes.insert(key(309), sequence(&[43]));
    nodes.insert(key(312), sequence(&[45, 47]));
    for (id, name, candidates) in [(307, "T", 309), (308, "Row", 312)] {
        nodes.insert(key(id), json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":[name],"outcome":"ambiguous","selected_source":null,"target":null,"continuation_view":null,"candidates":reference(candidates),"unavailable_reason":null}));
    }
    nodes.insert(key(23), sequence(&[310, 311]));
    nodes.get_mut(&key(100)).unwrap()["members"] = reference(1);
    nodes.get_mut(&key(100)).unwrap()["edges"] = reference(23);
    nodes.insert(
        key(42),
        declaration(
            "declaration",
            "module",
            "Base",
            &["Base"],
            json!({}),
            None,
            None,
            true,
        ),
    );
    nodes.insert(
        key(43),
        declaration(
            "declaration",
            "parameter",
            "T",
            &["Base", "T"],
            json!({}),
            Some(42),
            None,
            true,
        ),
    );
    nodes.insert(
        key(44),
        declaration(
            "type",
            "builtin_type",
            "Text",
            &["Text"],
            json!({"base_type":null,"requires":reference(1),"fields":reference(1)}),
            None,
            None,
            false,
        ),
    );
    for (
        facade,
        view,
        row,
        field,
        actual,
        binding,
        binding_seq,
        member_seq,
        field_seq,
        edge,
        alias,
    ) in [
        (40, 300, 45, 46, 7, 50, 52, 54, 60, 310, "left"),
        (41, 400, 47, 48, 44, 51, 53, 55, 61, 311, "right"),
    ] {
        nodes.insert(
            key(binding),
            json!({"tag":"binding","formal":reference(43),"actual":reference(actual)}),
        );
        nodes.insert(key(binding_seq), sequence(&[binding]));
        nodes.insert(key(member_seq), sequence(&[43, row]));
        nodes.insert(key(field_seq), sequence(&[field]));
        let mut facade_node = declaration(
            "declaration",
            "module",
            "Base",
            &["app", "Base"],
            json!({}),
            Some(3),
            Some(view),
            true,
        );
        facade_node["bindings"] = reference(binding_seq);
        nodes.insert(key(facade), facade_node);
        let mut row_node = declaration(
            "type",
            "record",
            "Row",
            &["app", "Base", "Row"],
            json!({"base_type":null,"requires":reference(1),"fields":reference(field_seq)}),
            Some(facade),
            Some(view),
            true,
        );
        row_node["bindings"] = reference(binding_seq);
        nodes.insert(key(row), row_node);
        let mut field_node = declaration(
            "field",
            "field",
            "id",
            &["app", "Base", "Row", "id"],
            json!({"declared_type":reference(actual)}),
            Some(row),
            Some(view),
            true,
        );
        field_node["bindings"] = reference(binding_seq);
        nodes.insert(key(field), field_node);
        nodes.insert(key(view),json!({"tag":"component_view","projection_of":null,"projection_members":[],"member_lookup_status":"complete","role":"owned_base","component":reference(3),"facade":reference(facade),"definition":reference(42),"bindings":reference(binding_seq),"members":reference(member_seq),"edges":reference(1),"lexical_scopes":[]}));
        nodes.insert(key(edge),json!({"tag":"component_edge","source_view":reference(100),"target_view":reference(view),"role":"owned_base","alias":alias,"visibility":"public","origin":null,"binding_formal":null}));
    }
    for (id, view, name, source, target, continuation) in [
        (301, 100, "left", 40, 40, Some(300)),
        (302, 100, "right", 41, 41, Some(400)),
        (303, 300, "T", 43, 7, None),
        (304, 300, "Row", 45, 45, None),
        (305, 400, "T", 43, 44, None),
        (306, 400, "Row", 47, 47, None),
    ] {
        nodes.insert(key(id),json!({"tag":"lookup","root_world":reference(3),"context_view":reference(view),"mode":if view==100 {"initial"} else {"member"},"path":[name],"outcome":"found","selected_source":reference(source),"target":reference(target),"continuation_view":continuation.map(reference),"candidates":reference(1),"unavailable_reason":null}));
    }
    document
}

#[test]
fn named_bound_base_facades_keep_same_creation_and_distinct_selected_members() {
    let graph = ResolvedGraph::from_json(&named_bound_bases_fixture().to_string()).unwrap();
    let world = graph.worlds().next().unwrap();
    let rows = world
        .declarations()
        .unwrap()
        .filter(|node| node.name() == "Row")
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].identity(), rows[1].identity());
    assert_eq!(rows[0].path(), rows[1].path());
    assert_eq!(
        rows[0]
            .fields()
            .unwrap()
            .next()
            .unwrap()
            .declared_type()
            .unwrap()
            .name(),
        "Integer"
    );
    assert_eq!(
        rows[1]
            .fields()
            .unwrap()
            .next()
            .unwrap()
            .declared_type()
            .unwrap()
            .name(),
        "Text"
    );
    for name in ["T", "Row"] {
        assert_eq!(
            world.lookup_path(&[name.into()]).unwrap_err().code(),
            "E_AMBIGUOUS"
        );
    }
    for mutation in 0..5 {
        let mut document = named_bound_bases_fixture();
        match mutation {
            0 => {
                document["nodes"][key(301)]["continuation_view"] = reference(400);
            }
            1 => {
                document["nodes"][key(301)]["continuation_view"] = Value::Null;
            }
            2 => {
                document["nodes"][key(45)]["owner"] = reference(3);
            }
            3 => {
                document["nodes"][key(53)] = sequence(&[]);
            }
            4 => {
                // The sole formal candidate is ambiguous only while its captured
                // actuals differ. Two equal actuals cannot justify that outcome.
                document["nodes"][key(51)]["actual"] = reference(7);
                document["nodes"][key(305)]["target"] = reference(7);
                document["nodes"][key(48)]["details"]["declared_type"] = reference(7);
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&document);
    }
}

#[test]
fn checked_scalar_alias_lookup_uses_constant_facade_without_changing_alias_api() {
    let mut document = fixture();
    let mut alias = declaration(
        "declaration",
        "name_alias",
        "Count",
        &["app", "Count"],
        json!({}),
        Some(3),
        Some(100),
        true,
    );
    alias["alias_target"] = reference(51);
    alias["constant_value"] = reference(51);
    let mut scalar = declaration(
        "declaration",
        "value",
        "42",
        &["42"],
        json!({}),
        None,
        None,
        false,
    );
    scalar["constant_value"] = reference(51);
    document["nodes"][key(50)] = alias;
    document["nodes"][key(51)] = json!({"tag":"value","kind":"integer","value":"42"});
    document["nodes"][key(52)] = scalar;
    document["nodes"][key(2)] = sequence(&[5, 6, 8, 9, 50]);
    document["nodes"][key(22)] = sequence(&[5, 8, 9, 50]);
    document["nodes"][key(21)] = sequence(&[101, 102, 103, 105, 602]);
    document["nodes"][key(105)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":["Count"],"outcome":"found","selected_source":reference(50),"target":reference(52),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null});
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let alias = graph
        .worlds()
        .next()
        .unwrap()
        .declarations()
        .unwrap()
        .last()
        .unwrap();
    assert_eq!(alias.name(), "Count");
    assert!(alias.alias_value().is_some());
    let text = graph.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
    document["nodes"][key(52)]["alias_target"] = reference(51);
    rejected(&document);
}

fn parameter_defaults_fixture() -> Value {
    let mut document = fixture();
    for (id, name) in [(50, "first"), (51, "second")] {
        let mut parameter = declaration(
            "field",
            "local",
            name,
            &["app", "check", name],
            json!({"declared_type":reference(7)}),
            Some(9),
            Some(100),
            true,
        );
        if id == 51 {
            parameter["details"]["default_expressions"] = reference(64);
        }
        document["nodes"][key(id)] = parameter;
    }
    document["nodes"][key(52)] = sequence(&[50, 51]);
    document["nodes"][key(9)]["details"]["parameters"] = reference(52);
    document["nodes"][key(60)] = json!({"tag":"expression","view":"name","syntax_kind":"identifier","children":reference(1),"result_type":reference(7),"syntax":reference(61),"details":{"referenced_declaration":reference(50)}});
    document["nodes"][key(61)] = json!({"tag":"syntax","form":"tree","kind":"identifier","text":null,"children":reference(63),"origin":null});
    document["nodes"][key(62)] = json!({"tag":"syntax","form":"token","kind":"VALUE_NAME","text":"first","children":reference(1),"origin":null});
    document["nodes"][key(63)] = sequence(&[62]);
    document["nodes"][key(64)] = sequence(&[60]);
    document
}
#[test]
fn parameter_defaults_preserve_expression_links_and_checked_local_owner() {
    let graph = ResolvedGraph::from_json(&parameter_defaults_fixture().to_string()).unwrap();
    let callable = graph
        .worlds()
        .next()
        .unwrap()
        .declarations()
        .unwrap()
        .find(|node| node.name() == "check")
        .unwrap();
    let parameters = callable.parameters().unwrap().collect::<Vec<_>>();
    assert!(parameters[0].default_expression().is_none());
    let default = parameters[1].default_expression().unwrap();
    assert_eq!(
        default.referenced_declaration().unwrap().identity(),
        parameters[0].identity()
    );
    let text = graph.to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&text).unwrap().to_json().unwrap(),
        text
    );
    // Defaults are already checked facts. Import preserves the currently
    // admitted self reference rather than imposing new default-order semantics.
    let mut self_reference = parameter_defaults_fixture();
    self_reference["nodes"][key(60)]["details"]["referenced_declaration"] = reference(51);
    ResolvedGraph::from_json(&self_reference.to_string()).unwrap();
    for mutation in 0..7 {
        let mut document = parameter_defaults_fixture();
        match mutation {
            0 => {
                document["nodes"][key(64)] = sequence(&[61]);
            }
            1 => {
                document["nodes"][key(60)]["result_type"] = Value::Null;
            }
            2 => {
                document["nodes"][key(6)]["details"]["default_expressions"] = reference(64);
            }
            3 => {
                let mut binder = declaration(
                    "field",
                    "local",
                    "binder",
                    &["app", "check", "binder"],
                    json!({"declared_type":reference(7)}),
                    Some(9),
                    Some(100),
                    true,
                );
                binder["details"]["default_expressions"] = reference(64);
                document["nodes"][key(53)] = binder;
            }
            4 => {
                document["nodes"][key(70)] = declaration(
                    "callable",
                    "host",
                    "other",
                    &["app", "other"],
                    json!({"parameters":reference(72),"body":null,"implementation_kind":"external"}),
                    Some(3),
                    Some(100),
                    true,
                );
                document["nodes"][key(71)] = declaration(
                    "field",
                    "local",
                    "x",
                    &["app", "other", "x"],
                    json!({"declared_type":reference(7)}),
                    Some(70),
                    Some(100),
                    true,
                );
                document["nodes"][key(72)] = sequence(&[71]);
                document["nodes"][key(2)] = sequence(&[5, 6, 8, 9, 70]);
                document["nodes"][key(22)] = sequence(&[5, 8, 9, 70]);
                document["nodes"][key(21)] = sequence(&[101, 102, 103, 106, 602]);
                document["nodes"][key(106)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":["other"],"outcome":"found","selected_source":reference(70),"target":reference(70),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null});
                document["nodes"][key(60)]["details"]["referenced_declaration"] = reference(71);
            }
            5 => {
                document["nodes"][key(64)] = sequence(&[60, 60]);
            }
            6 => {
                document["nodes"][key(51)]["details"]["policy_expressions"] = reference(64);
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&document);
    }
}

#[test]
fn only_known_uncaptured_intrinsic_formals_can_omit_an_origin() {
    for (builtin, formal_name) in [
        ("identity", "T0"),
        ("list", "T0"),
        ("set", "T0"),
        ("optional", "T0"),
        ("Patch", "T0"),
        ("object", "T0"),
        ("object", "T1"),
    ] {
        let mut document = fixture();
        document["nodes"][key(80)] = declaration(
            "declaration",
            "builtin_type",
            builtin,
            &[builtin],
            json!({}),
            None,
            None,
            false,
        );
        document["nodes"][key(81)] = declaration(
            "declaration",
            "parameter",
            formal_name,
            &[builtin, formal_name],
            json!({}),
            Some(80),
            None,
            false,
        );
        ResolvedGraph::from_json(&document.to_string()).unwrap();
    }
    for mutation in 0..7 {
        let mut document = fixture();
        document["nodes"][key(80)] = declaration(
            "declaration",
            "builtin_type",
            "optional",
            &["optional"],
            json!({}),
            None,
            None,
            false,
        );
        document["nodes"][key(81)] = declaration(
            "declaration",
            "parameter",
            "T0",
            &["optional", "T0"],
            json!({}),
            Some(80),
            None,
            false,
        );
        match mutation {
            0 => {
                document["nodes"][key(81)]["name"] = json!("T1");
                document["nodes"][key(81)]["path"] = json!(["optional", "T1"]);
            }
            1 => {
                document["nodes"][key(80)]["name"] = json!("unknown");
                document["nodes"][key(80)]["path"] = json!(["unknown"]);
            }
            2 => {
                document["nodes"][key(81)]["owner"] = reference(5);
            }
            3 => {
                document["nodes"][key(81)]["component_view"] = reference(100);
            }
            4 => {
                document["nodes"][key(81)]["owner"] = Value::Null;
            }
            5 => {
                document["nodes"][key(81)]["arguments"] = reference(20);
            }
            6 => {
                document["nodes"][key(80)]["origin"] = document["nodes"][key(3)]["origin"].clone();
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&document);
    }
}

fn reference_expression_fixture(result: u64, view: &str, syntax_kind: &str) -> Value {
    let mut document = fixture();
    let details = match view {
        "name" => json!({"referenced_declaration":reference(result)}),
        "call" => json!({"callee":reference(9),"arguments":reference(1)}),
        _ => json!({}),
    };
    document["nodes"][key(60)] = json!({"tag":"expression","view":view,"syntax_kind":syntax_kind,"children":reference(1),"result_type":reference(result),"syntax":reference(61),"details":details});
    document["nodes"][key(61)] = json!({"tag":"syntax","form":"tree","kind":syntax_kind,"text":null,"children":reference(63),"origin":null});
    document["nodes"][key(62)] = json!({"tag":"syntax","form":"token","kind":"VALUE_NAME","text":"check","children":reference(1),"origin":null});
    document["nodes"][key(63)] = sequence(&[62]);
    document["nodes"][key(64)] = sequence(&[60]);
    document
}
#[test]
fn only_scoped_reference_shapes_can_return_actual_namespace_or_callable_declarations() {
    for syntax in [
        "name",
        "path",
        "identifier",
        "type_ref",
        "callable_path",
        "postfix_part",
    ] {
        for result in [3, 9] {
            let document = reference_expression_fixture(result, "structural", syntax);
            ResolvedGraph::from_json(&document.to_string()).unwrap();
            let document = reference_expression_fixture(result, "name", syntax);
            ResolvedGraph::from_json(&document.to_string()).unwrap();
        }
    }
    for document in [
        reference_expression_fixture(9, "structural", "sum"),
        reference_expression_fixture(9, "name", "sum"),
        reference_expression_fixture(9, "call", "postfix_part"),
        reference_expression_fixture(6, "structural", "name"),
        reference_expression_fixture(4, "structural", "name"),
    ] {
        rejected(&document);
    }
    let mut mismatched = reference_expression_fixture(9, "name", "name");
    mismatched["nodes"][key(60)]["details"]["referenced_declaration"] = reference(7);
    rejected(&mismatched);
}

#[test]
fn pending_creation_descriptors_require_the_uncreated_definition_context() {
    let parser = garns_syntax::Parser::embedded().unwrap();
    let source = "module Leaf[type T] {} module Provider[type T] {public create Leaf[T] as leaf} create Provider[Text] as provider world App {public shared inherit provider} create App as app build mainBuild {world app}";
    let files = vec![("main.garns".into(), source.into())];
    let graph = garns_resolver::resolved_graph::resolve_application_program(
        &parser,
        &files,
        "main.garns",
        128,
    )
    .unwrap();
    let document: Value = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
    let nodes = document["nodes"].as_object().unwrap();
    let id = nodes
        .iter()
        .find(|(_, node)| {
            node["tag"] == "declaration"
                && node["kind"] == "instance"
                && node["name"] == "leaf"
                && node["alias_target"].is_null()
        })
        .unwrap()
        .0
        .clone();
    assert!(ResolvedGraph::from_json(&document.to_string()).is_ok());
    for corruption in 0..3 {
        let mut invalid = document.clone();
        match corruption {
            0 => {
                invalid["nodes"][&id]["owner"] = Value::Null;
            }
            1 => {
                invalid["nodes"][&id]["component_view"] = Value::Null;
            }
            2 => {
                invalid["nodes"][&id]["origin"] = Value::Null;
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

#[test]
fn record_field_expression_sequences_preserve_order_sharing_and_empty_defaults() {
    let mut document = fixture();
    document["nodes"][key(60)] = json!({"tag":"expression","view":"name","syntax_kind":"identifier","children":reference(1),"result_type":reference(7),"syntax":reference(61),"details":{"referenced_declaration":reference(6)}});
    document["nodes"][key(61)] = json!({"tag":"syntax","form":"tree","kind":"identifier","text":null,"children":reference(63),"origin":null});
    document["nodes"][key(62)] = json!({"tag":"syntax","form":"token","kind":"VALUE_NAME","text":"id","children":reference(1),"origin":null});
    document["nodes"][key(63)] = sequence(&[62]);
    document["nodes"][key(64)] = sequence(&[65, 60]);
    document["nodes"][key(65)] = json!({"tag":"expression","view":"structural","syntax_kind":"expression","children":reference(67),"result_type":reference(7),"syntax":reference(68),"details":{}});
    document["nodes"][key(66)] = sequence(&[60, 65]);
    document["nodes"][key(67)] = sequence(&[60]);
    document["nodes"][key(68)] = json!({"tag":"syntax","form":"tree","kind":"expression","text":null,"children":reference(69),"origin":null});
    document["nodes"][key(69)] = sequence(&[61]);
    document["nodes"][key(6)]["details"]["default_expressions"] = reference(64);
    document["nodes"][key(6)]["details"]["policy_expressions"] = reference(66);
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let field = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["Row".into(), "id".into()])
            .unwrap();
        let defaults = field.default_expressions().collect::<Vec<_>>();
        let policies = field.policy_expressions().collect::<Vec<_>>();
        assert_eq!(defaults.len(), 2);
        assert_eq!(policies.len(), 2);
        assert!(field.default_expression().is_none());
        assert_eq!(defaults[0].identity(), policies[1].identity());
        assert_eq!(defaults[1].identity(), policies[0].identity());
        let contextual = graph
            .worlds()
            .next()
            .unwrap()
            .find(&["Rows".into(), "id".into()])
            .unwrap();
        assert_ne!(contextual.identity(), field.identity());
        assert_eq!(
            contextual
                .default_expressions()
                .map(|expression| expression.identity())
                .collect::<Vec<_>>(),
            defaults
                .iter()
                .map(|expression| expression.identity())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            contextual
                .policy_expressions()
                .map(|expression| expression.identity())
                .collect::<Vec<_>>(),
            policies
                .iter()
                .map(|expression| expression.identity())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            defaults[1].referenced_declaration().unwrap().identity(),
            field.identity()
        );
    }
    for corruption in 0..3 {
        let mut invalid = document.clone();
        match corruption {
            0 => {
                invalid["nodes"][key(6)]["details"]["default_expressions"] = reference(7);
            }
            1 => {
                invalid["nodes"][key(64)] = sequence(&[61]);
            }
            2 => {
                invalid["nodes"][key(60)]["result_type"] = Value::Null;
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&invalid);
    }
    document["nodes"][key(6)]["details"]["default_expressions"] = reference(1);
    let policy_only = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let field = policy_only
        .worlds()
        .next()
        .unwrap()
        .find(&["Row".into(), "id".into()])
        .unwrap();
    assert_eq!(field.default_expressions().len(), 0);
    assert!(field.default_expression().is_none());
    assert_eq!(field.policy_expressions().len(), 2);
}

#[test]
fn nominal_signature_fields_keep_categories_ownership_and_checked_roots() {
    let mut document = fixture();
    document["nodes"].as_object_mut().unwrap().remove(&key(8));
    document["nodes"].as_object_mut().unwrap().remove(&key(500));
    for id in [600, 601, 602] {
        document["nodes"].as_object_mut().unwrap().remove(&key(id));
    }
    document["nodes"].as_object_mut().unwrap().remove(&key(102));
    document["nodes"][key(2)] = sequence(&[5, 9]);
    document["nodes"][key(22)] = sequence(&[5, 9]);
    document["nodes"][key(21)] = sequence(&[101, 103]);
    document["nodes"][key(5)]["kind"] = json!("signature");
    document["nodes"][key(60)] = json!({"tag":"expression","view":"name","syntax_kind":"identifier","children":reference(1),"result_type":reference(7),"syntax":reference(61),"details":{"referenced_declaration":reference(6)}});
    document["nodes"][key(61)] = json!({"tag":"syntax","form":"tree","kind":"identifier","text":null,"children":reference(63),"origin":null});
    document["nodes"][key(62)] = json!({"tag":"syntax","form":"token","kind":"VALUE_NAME","text":"id","children":reference(1),"origin":null});
    document["nodes"][key(63)] = sequence(&[62]);
    document["nodes"][key(64)] = sequence(&[60]);
    document["nodes"][key(6)]["details"]["default_expressions"] = reference(64);
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let signature = world.find(&["Row".into()]).unwrap();
        assert_eq!(signature.kind().as_str(), "signature");
        assert_eq!(
            world
                .declarations()
                .unwrap()
                .map(|declaration| declaration.name().to_owned())
                .collect::<Vec<_>>(),
            ["Row", "check"]
        );
        assert!(signature.base_type().is_none());
        let fields = signature.fields().unwrap().collect::<Vec<_>>();
        assert_eq!(fields.len(), 1);
        assert_eq!(
            world.find(&["Row".into(), "id".into()]).unwrap().identity(),
            fields[0].identity()
        );
        assert_eq!(
            fields[0]
                .default_expression()
                .unwrap()
                .referenced_declaration()
                .unwrap()
                .identity(),
            fields[0].identity()
        );
    }
    for corruption in 0..5 {
        let mut invalid = document.clone();
        match corruption {
            0 => {
                invalid["nodes"][key(5)]["kind"] = json!("name_alias");
            }
            1 => {
                invalid["nodes"][key(20)] = sequence(&[6, 9]);
            }
            2 => {
                invalid["nodes"][key(6)]["owner"] = reference(3);
            }
            3 => {
                invalid["nodes"][key(6)]["component_view"] = Value::Null;
            }
            4 => {
                invalid["nodes"][key(5)]["details"]["base_type"] = reference(7);
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&invalid);
    }
}

#[test]
fn nullable_field_routine_links_mean_no_checked_routines() {
    let mut document = fixture();
    document["nodes"][key(6)]["details"]["default_expressions"] = Value::Null;
    document["nodes"][key(6)]["details"]["policy_expressions"] = Value::Null;
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let field = graph
        .worlds()
        .next()
        .unwrap()
        .find(&["Row".into(), "id".into()])
        .unwrap();
    assert!(field.default_expression().is_none());
    assert_eq!(field.default_expressions().len(), 0);
    assert_eq!(field.policy_expressions().len(), 0);
}

#[test]
fn scalar_library_roots_round_trip_without_a_created_world() {
    let mut scalar = declaration(
        "declaration",
        "name_alias",
        "One",
        &["One"],
        json!({}),
        None,
        None,
        true,
    );
    scalar["alias_target"] = reference(4);
    scalar["constant_value"] = reference(4);
    let document = json!({"format":"garns.resolved-graph","version":2,"state":"complete",
        "sources":[{"id":"s-0000000000000001","path":"synthetic.garns"}],
        "roots":[{"role":"library","selector":["One"],"source":"s-0000000000000001","state":"complete","node":reference(3),"diagnostics":[],"generic_dependencies":[]}],
        "nodes":{key(1):sequence(&[]),key(3):scalar,key(4):{"tag":"value","kind":"integer","value":"1"}},
        "diagnostics":[],"generic_dependencies":[]});
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        assert_eq!(graph.worlds().count(), 0);
        let declaration = graph.roots().next().unwrap().declaration().unwrap();
        assert_eq!(declaration.name(), "One");
        assert!(matches!(
            declaration.constant_value().unwrap().constant(),
            garns_values::Constant::Integer(_)
        ));
    }
}

fn relation_fixture(kind: &str) -> Value {
    let mut document = fixture();
    let query = if kind == "view" {
        reference(700)
    } else {
        Value::Null
    };
    document["nodes"][key(51)] = declaration(
        "relation",
        kind,
        "Items",
        &["app", "Items"],
        json!({"declared_row":reference(5),"key_paths":[["id"]],"query":query,"forwarded_fields":reference(511)}),
        Some(3),
        Some(610),
        true,
    );
    let mut contextual = document["nodes"][key(6)].clone();
    contextual["owner"] = Value::Null;
    contextual["component_view"] = Value::Null;
    contextual["referent"] = reference(6);
    contextual["role_owner"] = reference(51);
    document["nodes"][key(501)] = contextual;
    document["nodes"][key(511)] = sequence(&[501]);
    document["nodes"][key(611)] = declaration(
        "declaration",
        kind,
        "Items",
        &["Items"],
        json!({}),
        None,
        None,
        true,
    );
    document["nodes"][key(610)] = json!({"tag":"component_view","role":"definition","component":null,"facade":reference(51),"definition":reference(611),"bindings":reference(1),"members":reference(1),"edges":reference(1),"lexical_scopes":[],"projection_of":null,"projection_members":[],"member_lookup_status":"complete"});
    document["nodes"][key(104)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":["Items"],"outcome":"found","selected_source":reference(51),"target":reference(51),"continuation_view":reference(610),"candidates":reference(1),"unavailable_reason":null});
    document["nodes"][key(612)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(610),"mode":"member","path":["id"],"outcome":"found","selected_source":reference(6),"target":reference(501),"continuation_view":null,"candidates":reference(1),"unavailable_reason":null});
    document["nodes"][key(2)] = sequence(&[5, 6, 8, 9, 51]);
    document["nodes"][key(22)] = sequence(&[5, 8, 9, 51]);
    document["nodes"][key(21)] = sequence(&[101, 102, 103, 602, 104, 612]);
    document["nodes"][key(700)] = json!({"tag":"expression","view":"structural","syntax_kind":"query_expr","children":reference(1),"result_type":reference(5),"syntax":reference(701),"details":{}});
    document["nodes"][key(701)] = json!({"tag":"syntax","form":"tree","kind":"query_expr","text":null,"children":reference(702),"origin":null});
    document["nodes"][key(702)] = sequence(&[703]);
    document["nodes"][key(703)] = json!({"tag":"syntax","form":"token","kind":"KW_SELECT","text":"select","children":reference(1),"origin":null});
    document
}

#[test]
fn relation_records_keep_generic_views_and_contextual_field_identity() {
    for kind in ["source", "view"] {
        let document = relation_fixture(kind);
        let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
        let text = graph.to_json().unwrap();
        for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
            let world = graph.worlds().next().unwrap();
            let relation = world.find(&["Items".into()]).unwrap();
            assert_eq!(relation.kind().as_str(), kind);
            assert!(relation.row_type().is_none());
            assert!(relation.resource_fields().is_none());
            assert!(relation.fields().is_none());
            let canonical = world.find(&["Row".into(), "id".into()]).unwrap();
            let selected = world.find(&["Items".into(), "id".into()]).unwrap();
            let resource = world.find(&["Rows".into(), "id".into()]).unwrap();
            assert_ne!(selected.identity(), canonical.identity());
            assert_ne!(selected.identity(), resource.identity());
            assert_eq!(selected.path(), canonical.path());
            assert_eq!(selected.origin(), canonical.origin());
            assert_eq!(
                selected.declared_type().unwrap().identity(),
                canonical.declared_type().unwrap().identity()
            );
            assert_eq!(
                world
                    .find(&["Rows".into()])
                    .unwrap()
                    .resource_fields()
                    .unwrap()
                    .next()
                    .unwrap()
                    .identity(),
                canonical.identity()
            );
            assert!(!world
                .declarations()
                .unwrap()
                .any(|declaration| declaration.identity() == selected.identity()));
        }
    }
}

#[test]
fn relation_and_contextual_field_records_are_strict_even_when_unused() {
    for corruption in 0..12 {
        let mut document = relation_fixture("source");
        match corruption {
            0 => {
                document["nodes"][key(51)]["details"]["key_paths"] = json!([]);
            }
            1 => {
                document["nodes"][key(51)]["details"]["key_paths"] = json!([["id"], ["id"]]);
            }
            2 => {
                document["nodes"][key(51)]["details"]["key_paths"] = json!([[""]]);
            }
            3 => {
                document["nodes"][key(51)]["details"]["key_paths"] = json!([["missing"]]);
            }
            4 => {
                document["nodes"][key(51)]["details"]["declared_row"] = reference(7);
            }
            5 => {
                document["nodes"][key(51)]["details"]["query"] = reference(700);
            }
            6 => {
                document["nodes"][key(511)] = sequence(&[6]);
            }
            7 => {
                document["nodes"][key(501)]["role_owner"] = reference(8);
            }
            8 => {
                document["nodes"][key(501)]["origin"]["column"] = json!(999);
            }
            9 => {
                document["nodes"][key(501)]["owner"] = reference(3);
            }
            10 => {
                document["nodes"][key(501)]["kind"] = json!("local");
            }
            11 => {
                document["nodes"].as_object_mut().unwrap().remove(&key(501));
                document["nodes"].as_object_mut().unwrap().remove(&key(612));
                document["nodes"][key(511)] = sequence(&[]);
                document["nodes"][key(21)] = sequence(&[101, 102, 103, 602, 104]);
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&document);
    }
    let mut view = relation_fixture("view");
    view["nodes"][key(51)]["details"]["query"] = Value::Null;
    rejected(&view);
}

fn rowless_resource_fixture() -> Value {
    let mut document = fixture();
    document["nodes"].as_object_mut().unwrap().remove(&key(500));
    document["nodes"][key(8)]["details"]["row_type"] = Value::Null;
    document["nodes"][key(8)]["details"]["fields"] = reference(1);
    let mut key_field = declaration(
        "field",
        "field",
        "key",
        &["app", "Rows", "key"],
        json!({"declared_type":reference(7)}),
        Some(8),
        Some(600),
        true,
    );
    key_field["origin"]["column"] = json!(50);
    key_field["origin"]["end_column"] = json!(60);
    document["nodes"][key(620)] = key_field.clone();
    key_field["owner"] = Value::Null;
    key_field["component_view"] = Value::Null;
    key_field["referent"] = reference(620);
    key_field["role_owner"] = reference(8);
    document["nodes"][key(621)] = key_field;
    document["nodes"][key(622)] = sequence(&[620]);
    document["nodes"][key(600)]["members"] = reference(622);
    document["nodes"][key(602)]["path"] = json!(["key"]);
    document["nodes"][key(602)]["selected_source"] = reference(620);
    document["nodes"][key(602)]["target"] = reference(621);
    document
}

#[test]
fn rowless_resource_key_uses_real_resource_owned_member_without_fabricated_row() {
    let document = rowless_resource_fixture();
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        let world = graph.worlds().next().unwrap();
        let resource = world.find(&["Rows".into()]).unwrap();
        assert!(resource.row_type().is_none());
        assert_eq!(resource.resource_fields().unwrap().len(), 0);
        let key = world.find(&["Rows".into(), "key".into()]).unwrap();
        assert_eq!(key.kind().as_str(), "field");
        assert_eq!(key.path(), &["app", "Rows", "key"]);
        assert_eq!(key.origin().unwrap().column, 50);
        assert_eq!(key.declared_type().unwrap().name(), "Integer");
        assert!(!world
            .declarations()
            .unwrap()
            .any(|declaration| declaration.name() == "key"));
    }
    for corruption in 0..4 {
        let mut invalid = document.clone();
        match corruption {
            0 => {
                invalid["nodes"].as_object_mut().unwrap().remove(&key(621));
                invalid["nodes"].as_object_mut().unwrap().remove(&key(602));
                invalid["nodes"][key(21)] = sequence(&[101, 102, 103]);
            }
            1 => {
                invalid["nodes"][key(8)]["details"]["fields"] = reference(622);
            }
            2 => {
                invalid["nodes"][key(620)]["owner"] = reference(5);
            }
            3 => {
                invalid["nodes"][key(621)]["origin"]["column"] = json!(51);
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&invalid);
    }
}

fn projection_fixture(pending: bool) -> Value {
    let mut document = fixture();
    document["nodes"][key(51)] = declaration(
        "declaration",
        "module",
        "Data",
        &["app", "Data"],
        json!({}),
        Some(3),
        Some(700),
        true,
    );
    document["nodes"][key(701)] = declaration(
        "declaration",
        "module",
        "Data",
        &["Data"],
        json!({}),
        None,
        None,
        true,
    );
    document["nodes"][key(52)] = declaration(
        "declaration",
        "parameter",
        "C",
        &["Data", "C"],
        json!({}),
        Some(701),
        None,
        true,
    );
    document["nodes"][key(702)] = sequence(&[52]);
    let status = if pending { "pending" } else { "complete" };
    document["nodes"][key(700)] = json!({"tag":"component_view","role":"definition","component":null,"facade":reference(51),"definition":reference(701),"bindings":reference(1),"members":reference(702),"edges":reference(1),"lexical_scopes":[],"projection_of":null,"projection_members":[],"member_lookup_status":status});
    document["nodes"][key(711)] = declaration(
        "declaration",
        "module",
        "Data",
        &["app", "Data"],
        json!({}),
        None,
        Some(710),
        true,
    );
    document["nodes"][key(710)] = json!({"tag":"component_view","role":"surface_projection","component":null,"facade":reference(711),"definition":reference(701),"bindings":reference(1),"members":reference(1),"edges":reference(1),"lexical_scopes":[],"projection_of":reference(700),"projection_members":[{"name":"C","public_sources":[]}],"member_lookup_status":status});
    document["nodes"][key(104)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(100),"mode":"initial","path":["Data"],"outcome":"found","selected_source":reference(51),"target":reference(51),"continuation_view":reference(700),"candidates":reference(1),"unavailable_reason":null});
    for (id, context) in [(720, 700), (721, 710)] {
        document["nodes"][key(id)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(context),"mode":"member","path":["Surface"],"outcome":"found","selected_source":reference(711),"target":reference(711),"continuation_view":reference(710),"candidates":reference(1),"unavailable_reason":null});
    }
    document["nodes"][key(723)] = sequence(&[52]);
    for (id, context) in [(724, 700), (725, 710)] {
        document["nodes"][key(id)] = json!({"tag":"lookup","root_world":reference(3),"context_view":reference(context),"mode":"member","path":["C"],"outcome":"inaccessible","selected_source":null,"target":null,"continuation_view":null,"candidates":reference(723),"unavailable_reason":null});
    }
    document["nodes"][key(22)] = sequence(&[5, 8, 9, 51]);
    document["nodes"][key(21)] = sequence(&[101, 102, 103, 602, 104, 720, 721, 724, 725]);
    document
}

#[test]
fn projection_and_pending_status_preserve_known_outcomes_and_unknown_remainders() {
    for pending in [false, true] {
        let document = projection_fixture(pending);
        let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
        let text = graph.to_json().unwrap();
        for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
            let world = graph.worlds().next().unwrap();
            let module = world.lookup_path(&["Data".into()]).unwrap().unwrap();
            let surface = world
                .lookup_path(&["Data".into(), "Surface".into()])
                .unwrap()
                .unwrap();
            assert_ne!(module.identity(), surface.identity());
            assert_eq!(module.name(), surface.name());
            assert_eq!(module.path(), surface.path());
            assert_eq!(
                surface.identity(),
                world
                    .lookup_path(&["Data".into(), "Surface".into(), "Surface".into()])
                    .unwrap()
                    .unwrap()
                    .identity()
            );
            for prefix in [vec!["Data"], vec!["Data", "Surface"]] {
                let mut private = prefix
                    .iter()
                    .map(|part| (*part).into())
                    .collect::<Vec<String>>();
                private.push("C".into());
                assert_eq!(
                    world.lookup_path(&private).unwrap_err().code(),
                    "E_VISIBILITY"
                );
                for unknown in ["T", "Future"] {
                    let mut path = prefix
                        .iter()
                        .map(|part| (*part).into())
                        .collect::<Vec<String>>();
                    path.push(unknown.into());
                    let error = world.lookup_path(&path).unwrap_err();
                    assert_eq!(
                        error.code(),
                        if pending {
                            "E_GRAPH_UNSUPPORTED"
                        } else {
                            "E_MEMBER"
                        }
                    );
                    assert_eq!(error.unsupported(), pending);
                }
            }
            assert_eq!(world.declarations().unwrap().count(), 4);
        }
    }
}

#[test]
fn projection_partition_and_status_cannot_hide_missing_known_rows() {
    for corruption in 0..6 {
        let mut document = projection_fixture(true);
        match corruption {
            0 => {
                document["nodes"][key(710)]["projection_of"] = reference(710);
            }
            1 => {
                document["nodes"][key(710)]["projection_members"] = json!([]);
                document["nodes"].as_object_mut().unwrap().remove(&key(725));
                document["nodes"][key(21)] = sequence(&[101, 102, 103, 602, 104, 720, 721, 724]);
            }
            2 => {
                document["nodes"][key(725)]["outcome"] = json!("found");
                document["nodes"][key(725)]["selected_source"] = reference(52);
                document["nodes"][key(725)]["target"] = reference(52);
                document["nodes"][key(725)]["candidates"] = reference(1);
            }
            3 => {
                document["nodes"][key(711)]["owner"] = reference(51);
            }
            4 => {
                document["nodes"][key(710)]["members"] = reference(702);
            }
            5 => {
                document["nodes"][key(710)]["member_lookup_status"] = json!("complete");
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&document);
    }
}

fn list_library_fixture() -> Value {
    let mut alias = declaration(
        "declaration",
        "name_alias",
        "Output",
        &["Output"],
        json!({}),
        None,
        None,
        true,
    );
    alias["alias_target"] = reference(8);
    alias["constant_value"] = reference(8);
    json!({"format":"garns.resolved-graph","version":2,"state":"complete",
        "sources":[{"id":"s-0000000000000001","path":"synthetic.garns"}],
        "roots":[{"role":"library","selector":["Output"],"source":"s-0000000000000001","state":"complete","node":reference(3),"diagnostics":[],"generic_dependencies":[]}],
        "nodes":{key(1):sequence(&[]),key(3):alias,
            key(4):{"tag":"value","kind":"list","element_type":{"scalar_kind":"integer","list_depth":"0"},"items":reference(5)},
            key(5):sequence(&[6,7]),key(6):{"tag":"value","kind":"integer","value":"1"},key(7):{"tag":"value","kind":"integer","value":"2"},
            key(8):{"tag":"value","kind":"list","element_type":{"scalar_kind":"integer","list_depth":"1"},"items":reference(9)},key(9):sequence(&[4,4])},
        "diagnostics":[],"generic_dependencies":[]})
}

#[test]
fn exact_typed_list_values_link_in_dependency_order_without_a_world() {
    let graph = ResolvedGraph::from_json(&list_library_fixture().to_string()).unwrap();
    let text = graph.to_json().unwrap();
    for graph in [graph, ResolvedGraph::from_json(&text).unwrap()] {
        assert_eq!(graph.worlds().count(), 0);
        let output = graph.roots().next().unwrap().declaration().unwrap();
        let value = output.constant_value().unwrap();
        assert_eq!(
            value.constant().type_identity(),
            garns_values::ConstantType {
                lists: 2,
                scalar: garns_values::Scalar::Integer
            }
        );
        let garns_values::Constant::List(outer) = value.constant() else {
            panic!("expected nested typed list");
        };
        assert_eq!(outer.items().len(), 2);
        assert_eq!(outer.items()[0], outer.items()[1]);
        let garns_values::Constant::List(inner) = &outer.items()[0] else {
            panic!("expected inner typed list");
        };
        assert_eq!(inner.items().len(), 2);
        assert!(
            matches!(&inner.items()[0], garns_values::Constant::Integer(value) if value.to_string() == "1")
        );
    }
    for depth in ["0", "3", "4294967294"] {
        let mut empty = list_library_fixture();
        empty["nodes"][key(3)]["alias_target"] = reference(4);
        empty["nodes"][key(3)]["constant_value"] = reference(4);
        empty["nodes"][key(4)]["element_type"]["list_depth"] = json!(depth);
        empty["nodes"][key(4)]["items"] = reference(1);
        // Remove the independent outer value whose retained type described the
        // original nonempty inner list; empty depth is a distinct typed value.
        empty["nodes"].as_object_mut().unwrap().remove(&key(8));
        empty["nodes"].as_object_mut().unwrap().remove(&key(9));
        let graph = ResolvedGraph::from_json(&empty.to_string()).unwrap();
        let value = graph
            .roots()
            .next()
            .unwrap()
            .declaration()
            .unwrap()
            .constant_value()
            .unwrap();
        assert_eq!(
            value.constant().type_identity().lists,
            depth.parse::<u32>().unwrap() + 1
        );
        let garns_values::Constant::List(list) = value.constant() else {
            panic!("expected typed empty list");
        };
        assert!(list.items().is_empty());
    }
}

#[test]
fn typed_lists_reject_cycles_wrong_kinds_and_unrepresentable_depths() {
    let mut empty_overflow = list_library_fixture();
    empty_overflow["nodes"][key(4)]["element_type"]["list_depth"] = json!(u32::MAX.to_string());
    empty_overflow["nodes"][key(4)]["items"] = reference(1);
    let error = ResolvedGraph::from_json(&empty_overflow.to_string()).unwrap_err();
    assert_eq!(error.code(), "E_GRAPH_FORMAT");
    assert!(error.to_string().contains("native u32 representation"));
    for depth in [
        "",
        "00",
        "+0",
        "-1",
        "4294967295",
        "4294967296",
        "999999999999999999999999999999999999",
    ] {
        let mut invalid = list_library_fixture();
        invalid["nodes"][key(4)]["element_type"]["list_depth"] = json!(depth);
        rejected(&invalid);
    }
    for corruption in 0..4 {
        let mut invalid = list_library_fixture();
        match corruption {
            0 => {
                invalid["nodes"][key(8)]["element_type"]["scalar_kind"] = json!("boolean");
            }
            1 => {
                invalid["nodes"][key(5)] = sequence(&[8]);
            }
            2 => {
                invalid["nodes"][key(5)] = sequence(&[3]);
            }
            3 => {
                invalid["nodes"][key(4)]["items"] = reference(6);
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&invalid);
    }
}

#[test]
fn world_roots_use_created_metadata_instead_of_library_display_path_matching() {
    let mut document = fixture();
    document["nodes"][key(3)]["path"] = json!(["App"]);
    let graph = ResolvedGraph::from_json(&document.to_string()).unwrap();
    assert_eq!(graph.worlds().count(), 1);
    assert_eq!(
        graph.roots().next().unwrap().declaration().unwrap().path(),
        &["App"]
    );
    for corruption in 0..3 {
        let mut invalid = document.clone();
        match corruption {
            0 => {
                invalid["roots"][0]["role"] = json!("library");
            }
            1 => {
                invalid["roots"][0]["selector"] = json!([]);
            }
            2 => {
                invalid["nodes"][key(100)]["role"] = json!("definition");
            }
            _ => {
                unreachable!();
            }
        }
        rejected(&invalid);
    }
    let mut library = list_library_fixture();
    library["roots"][0]["selector"] = json!(["wrong"]);
    rejected(&library);
    let mut raw_record = list_library_fixture();
    raw_record["nodes"][key(3)]["kind"] = json!("record");
    raw_record["nodes"][key(3)]["alias_target"] = Value::Null;
    raw_record["nodes"][key(3)]["constant_value"] = Value::Null;
    rejected(&raw_record);
}
