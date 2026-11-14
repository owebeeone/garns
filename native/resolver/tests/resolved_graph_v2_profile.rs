//! Versioned projection tests over generated Taut records, without resolution.
use garns_resolver::resolved_graph::{read_records, write_records};
use serde_json::{Value, json};

fn reference(id: &str) -> Value {
    json!({"ref": id})
}

fn metadata_profile() -> Value {
    let empty = reference("n-0000000000000001");
    let declaration = reference("n-0000000000000002");
    let view = reference("n-0000000000000003");
    json!({
        "format":"garns.resolved-graph", "version":2, "state":"complete",
        "sources":[], "roots":[], "diagnostics":[], "generic_dependencies":[],
        "nodes": {
            "n-0000000000000001":{"tag":"sequence","length":"0","representation":{"kind":"items","items":[]}},
            "n-0000000000000002":{"tag":"declaration","view":"world","kind":"world","name":"App","path":["app","App"],"origin":null,"bindings":empty,"arguments":empty,"template_requirements":empty,"target_scopes":empty,"alias_target":null,"constant_value":null,"owner":null,"component_view":view,"referent":null,"role_owner":null,"semantic_reference":null,"details":{"declarations":empty,"primary_view":view,"lookups":empty}},
            "n-0000000000000003":{"tag":"component_view","role":"created_primary","component":declaration,"facade":declaration,"definition":declaration,"bindings":empty,"members":empty,"edges":empty,"lexical_scopes":[{"members":empty,"bindings":empty}],"projection_of":null,"projection_members":[],"member_lookup_status":"complete"},
            "n-0000000000000004":{"tag":"component_edge","source_view":view,"target_view":view,"role":"shared_base","alias":"provider","visibility":"public","origin":null,"binding_formal":null},
            "n-0000000000000005":{"tag":"lookup","root_world":declaration,"context_view":view,"mode":"initial","path":["provider"],"outcome":"found","selected_source":declaration,"target":declaration,"continuation_view":view,"candidates":empty,"unavailable_reason":null}
        }
    })
}

#[test]
fn component_record_families_round_trip_through_typed_v2_projection() {
    let profile = metadata_profile();
    let records = read_records(&profile.to_string()).unwrap();
    let world = records.nodes["n-0000000000000002"]
        .declaration
        .as_ref()
        .unwrap();
    assert!(world.component_view.is_some());
    assert!(world.world.as_ref().unwrap().primary_view.is_some());
    assert!(records.nodes["n-0000000000000003"].component_view.is_some());
    assert!(records.nodes["n-0000000000000004"].component_edge.is_some());
    assert!(records.nodes["n-0000000000000005"].lookup.is_some());
    assert_eq!(
        serde_json::from_str::<Value>(&write_records(&records).unwrap()).unwrap(),
        profile
    );
}

#[test]
fn nullable_field_routines_are_current_data_not_missing_field_adapters() {
    let mut profile = metadata_profile();
    let declaration = &mut profile["nodes"]["n-0000000000000002"];
    declaration["view"] = json!("field");
    declaration["kind"] = json!("local");
    declaration["details"] = json!({"declared_type":reference("n-0000000000000002"),"default_expressions":null,"policy_expressions":null});
    let records = read_records(&profile.to_string()).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&write_records(&records).unwrap()).unwrap(),
        profile
    );
    for key in ["default_expressions", "policy_expressions"] {
        let mut missing = profile.clone();
        missing["nodes"]["n-0000000000000002"]["details"]
            .as_object_mut()
            .unwrap()
            .remove(key);
        assert_eq!(
            read_records(&missing.to_string()).unwrap_err().code(),
            "E_GRAPH_FORMAT"
        );
    }
}

#[test]
fn current_generated_cbor_values_and_optional_field_bytes_round_trip() {
    use garns_resolver::resolved_graph::records as r;
    let reference = r::NodeRef {
        node_id: "n-0000000000000001".into(),
    };
    let field = r::FieldDetails {
        declared_type: reference.clone(),
        default_expressions: None,
        policy_expressions: None,
    };
    assert_eq!(r::FieldDetails::from_cbor(&field.to_cbor()).unwrap(), field);
    let mut bytes = vec![0xa3, 0x01, 0xa1, 0x01, 0x72];
    bytes.extend_from_slice(b"n-0000000000000001");
    bytes.extend_from_slice(&[0x02, 0xf6, 0x03, 0xf6]);
    assert_eq!(r::FieldDetails::decode(&bytes).unwrap(), field);
    let view = r::ComponentViewRecord {
        role: r::ComponentViewRole::Definition,
        component: None,
        facade: reference.clone(),
        definition: reference.clone(),
        bindings: reference.clone(),
        members: reference.clone(),
        edges: reference.clone(),
        lexical_scopes: vec![],
        projection_of: None,
        projection_members: vec![],
        member_lookup_status: r::MemberLookupStatus::Complete,
    };
    assert_eq!(
        r::ComponentViewRecord::from_cbor(&view.to_cbor()).unwrap(),
        view
    );
    let decimal = r::DecimalLiteralDetails {
        sign: r::DecimalSign::Negative,
        coefficient: "150".into(),
        exponent: "-2".into(),
    };
    assert_eq!(
        r::DecimalLiteralDetails::from_cbor(&decimal.to_cbor()).unwrap(),
        decimal
    );
    let null = r::NullLiteralDetails {};
    assert_eq!(
        r::NullLiteralDetails::from_cbor(&null.to_cbor()).unwrap(),
        null
    );
}

#[test]
fn current_metadata_requires_explicit_nullable_fields() {
    let profile = metadata_profile();
    for (node, field) in [
        ("n-0000000000000002", "owner"),
        ("n-0000000000000002", "referent"),
        ("n-0000000000000002", "role_owner"),
        ("n-0000000000000002", "semantic_reference"),
        ("n-0000000000000003", "projection_of"),
        ("n-0000000000000003", "projection_members"),
        ("n-0000000000000003", "member_lookup_status"),
        ("n-0000000000000003", "lexical_scopes"),
        ("n-0000000000000004", "binding_formal"),
        ("n-0000000000000005", "continuation_view"),
    ] {
        let mut missing = profile.clone();
        missing["nodes"][node]
            .as_object_mut()
            .unwrap()
            .remove(field);
        assert_eq!(
            read_records(&missing.to_string()).unwrap_err().code(),
            "E_GRAPH_FORMAT",
            "{field}"
        );
    }
}

#[test]
fn decimal_and_null_payloads_are_typed_v2_value_arms() {
    use garns_resolver::resolved_graph::records as r;
    let mut profile = metadata_profile();
    profile["nodes"]["n-0000000000000006"] = json!({"tag":"value","kind":"decimal_literal","value":{"sign":"positive","coefficient":"150","exponent":"-2"}});
    profile["nodes"]["n-0000000000000007"] =
        json!({"tag":"value","kind":"null_literal","value":{}});
    let records = read_records(&profile.to_string()).unwrap();
    let decimal = records.nodes["n-0000000000000006"].value.as_ref().unwrap();
    assert_eq!(decimal.kind, r::ValueKind::DecimalLiteral);
    let payload = decimal.decimal_literal.as_ref().unwrap();
    assert_eq!(payload.sign, r::DecimalSign::Positive);
    assert_eq!(payload.coefficient, "150");
    assert_eq!(payload.exponent, "-2");
    assert!(
        records.nodes["n-0000000000000007"]
            .value
            .as_ref()
            .unwrap()
            .null_literal
            .is_some()
    );
    assert_eq!(
        r::GraphDocument::from_cbor(&records.to_cbor()).unwrap(),
        records
    );
    assert_eq!(
        serde_json::from_str::<Value>(&write_records(&records).unwrap()).unwrap(),
        profile
    );
}

#[test]
fn literal_projection_rejects_missing_null_and_wrong_tuple_payloads() {
    for (kind, payload) in [
        ("null_literal", Value::Null),
        ("null_literal", json!({"value":null})),
        ("decimal_literal", json!({"coefficient":"1","exponent":"0"})),
        (
            "decimal_literal",
            json!({"sign":"positive","coefficient":"1","exponent":0}),
        ),
        (
            "decimal_literal",
            json!({"sign":"unknown","coefficient":"1","exponent":"0"}),
        ),
        (
            "decimal_literal",
            json!({"sign":"positive","coefficient":"1","exponent":"0","extra":true}),
        ),
    ] {
        let mut profile = metadata_profile();
        profile["nodes"]["n-0000000000000006"] = json!({"tag":"value","kind":kind,"value":payload});
        assert_eq!(
            read_records(&profile.to_string()).unwrap_err().code(),
            "E_GRAPH_FORMAT",
            "{kind}: {payload}"
        );
    }
}

#[test]
fn unsupported_versions_reject_minimal_envelopes_before_record_linking() {
    for version in [
        json!(-1),
        json!(0),
        json!(1),
        json!(3),
        json!("2"),
        json!(true),
        Value::Null,
    ] {
        let error = read_records(&json!({"version":version}).to_string()).unwrap_err();
        assert_eq!(error.code(), "E_GRAPH_FORMAT");
        assert!(error.to_string().contains("unsupported graph version"));
    }
    let mut records = read_records(&metadata_profile().to_string()).unwrap();
    records.version = 1;
    assert!(
        write_records(&records)
            .unwrap_err()
            .to_string()
            .contains("unsupported graph version")
    );
}

#[test]
fn reviewed_relation_reference_projection_and_absent_shapes_round_trip() {
    use garns_resolver::resolved_graph::records as r;
    let mut profile = metadata_profile();
    let declaration = &mut profile["nodes"]["n-0000000000000002"];
    declaration["view"] = json!("relation");
    declaration["kind"] = json!("source");
    declaration["details"] = json!({"declared_row":reference("n-0000000000000002"),"key_paths":[["id"]],"query":null,"forwarded_fields":reference("n-0000000000000001")});
    declaration["semantic_reference"] = reference("n-0000000000000002");
    let view = &mut profile["nodes"]["n-0000000000000003"];
    view["role"] = json!("surface_projection");
    view["projection_of"] = reference("n-0000000000000003");
    view["projection_members"] = json!([{"name":"private","public_sources":[]}]);
    view["member_lookup_status"] = json!("pending");
    let lookup = &mut profile["nodes"]["n-0000000000000005"];
    lookup["outcome"] = json!("absent");
    lookup["selected_source"] = Value::Null;
    lookup["target"] = Value::Null;
    lookup["continuation_view"] = Value::Null;
    let records = read_records(&profile.to_string()).unwrap();
    assert!(
        records.nodes["n-0000000000000002"]
            .declaration
            .as_ref()
            .unwrap()
            .relation
            .is_some()
    );
    assert_eq!(
        records.nodes["n-0000000000000003"]
            .component_view
            .as_ref()
            .unwrap()
            .member_lookup_status,
        r::MemberLookupStatus::Pending
    );
    assert_eq!(
        records.nodes["n-0000000000000005"]
            .lookup
            .as_ref()
            .unwrap()
            .outcome,
        r::LookupOutcome::Absent
    );
    assert_eq!(
        r::GraphDocument::from_cbor(&records.to_cbor()).unwrap(),
        records
    );
    assert_eq!(
        serde_json::from_str::<Value>(&write_records(&records).unwrap()).unwrap(),
        profile
    );
    for paths in [
        json!([]),
        json!([[]]),
        json!([["id"], ["id"]]),
        json!([[""]]),
    ] {
        let mut malformed = profile.clone();
        malformed["nodes"]["n-0000000000000002"]["details"]["key_paths"] = paths;
        assert_eq!(
            read_records(&malformed.to_string()).unwrap_err().code(),
            "E_GRAPH_FORMAT"
        );
    }
}

#[test]
fn list_types_preserve_compact_canonical_depth_without_recursive_expansion() {
    use garns_resolver::resolved_graph::records as r;
    for depth in ["0".to_owned(), "3".to_owned(), "9".repeat(1000)] {
        let mut profile = metadata_profile();
        profile["nodes"]["list"] = json!({"tag":"value","kind":"list","element_type":{"scalar_kind":"integer","list_depth":depth},"items":reference("n-0000000000000001")});
        let records = read_records(&profile.to_string()).unwrap();
        let details = records.nodes["list"]
            .value
            .as_ref()
            .unwrap()
            .list_value
            .as_ref()
            .unwrap();
        assert_eq!(details.element_type.list_depth, depth);
        assert_eq!(
            r::GraphDocument::from_cbor(&records.to_cbor()).unwrap(),
            records
        );
        assert_eq!(
            serde_json::from_str::<Value>(&write_records(&records).unwrap()).unwrap(),
            profile
        );
    }
    for depth in [
        json!(""),
        json!("00"),
        json!("01"),
        json!("-1"),
        json!("+1"),
        json!("1e3"),
        json!("١"),
        json!(0),
    ] {
        let mut profile = metadata_profile();
        profile["nodes"]["list"] = json!({"tag":"value","kind":"list","element_type":{"scalar_kind":"integer","list_depth":depth},"items":reference("n-0000000000000001")});
        assert_eq!(
            read_records(&profile.to_string()).unwrap_err().code(),
            "E_GRAPH_FORMAT"
        );
    }
}

#[test]
fn declared_pending_records_and_compact_sequences_preserve_their_links() {
    use garns_resolver::resolved_graph::records as r;
    let mut profile = metadata_profile();
    let empty = reference("n-0000000000000001");
    profile["state"] = json!("pending");
    profile["generic_dependencies"] = json!([reference("dependency")]);
    profile["nodes"]["slice"] = json!({"tag":"sequence","length":"0","representation":{"kind":"slice","source":empty,"start":"0"}});
    profile["nodes"]["concat"] = json!({"tag":"sequence","length":"0","representation":{"kind":"concat","parts":[empty,reference("slice")]}});
    profile["nodes"]["requirement"] =
        json!({"tag":"requirement","role":"family","expression":reference("expr"),"origin":null});
    profile["nodes"]["symbolic"] = json!({"tag":"symbolic_input","formal":reference("n-0000000000000002"),"role":"type","constraint":null,"origin":null});
    profile["nodes"]["evaluation"] = json!({"tag":"pending","operation":"value","symbolic_inputs":empty,"origin":null,"details":{"syntax":reference("syntax"),"bindings":empty}});
    profile["nodes"]["application"] = json!({"tag":"pending","operation":"application","symbolic_inputs":empty,"origin":null,"details":{"family":reference("n-0000000000000002"),"segments":[{"kind":"known","items":empty},{"kind":"expansion","expansion":reference("evaluation")}]}});
    profile["nodes"]["cause"] =
        json!({"tag":"cause","kind":"pending","label":"synthetic","origin":null,"causes":empty});
    profile["nodes"]["dependency"] = json!({"tag":"generic_dependency","pending":reference("application"),"symbolic_inputs":empty,"dependents":empty,"origin":null,"causes":empty});
    let records = read_records(&profile.to_string()).unwrap();
    assert_eq!(
        r::GraphDocument::from_cbor(&records.to_cbor()).unwrap(),
        records
    );
    assert_eq!(
        serde_json::from_str::<Value>(&write_records(&records).unwrap()).unwrap(),
        profile
    );
}
