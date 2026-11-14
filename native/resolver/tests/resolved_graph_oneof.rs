//! Native Taut constraints on graph transport, not a second graph evaluator.

use garns_resolver::resolved_graph::{self, RootRequest, records as r};
use garns_syntax::Parser;

#[test]
fn all_tagged_graph_families_publish_native_oneof_descriptors() {
    for descriptor in [
        r::NodeRecord::descriptor(),
        r::DeclarationRecord::descriptor(),
        r::SequenceRecord::descriptor(),
        r::ExpressionRecord::descriptor(),
        r::ValueRecord::descriptor(),
        r::PendingSegment::descriptor(),
        r::PendingRecord::descriptor(),
    ] {
        assert_eq!(descriptor.oneofs().len(), 1, "{}", descriptor.name());
        assert!(!descriptor.oneofs()[0].virtual_group());
    }
    let node_names: Vec<_> = r::NodeRecord::descriptor().oneofs()[0]
        .members()
        .iter()
        .map(|member| member.member())
        .collect();
    assert_eq!(
        node_names,
        [
            "declaration",
            "binding",
            "sequence",
            "target_attachment",
            "expression",
            "call_argument",
            "syntax",
            "requirement",
            "value",
            "symbolic_input",
            "pending",
            "generic_dependency",
            "cause",
            "component_view",
            "component_edge",
            "lookup"
        ]
    );
    assert!(r::GraphDocument::default().is_valid());
}

#[test]
fn payload_free_views_and_false_values_follow_the_schema_rules() {
    assert!(r::DeclarationRecord::default().is_valid());
    assert!(r::ExpressionRecord::default().is_valid());
    let mut value = r::ValueRecord {
        kind: r::ValueKind::Boolean,
        boolean_value: Some(false),
        ..Default::default()
    };
    assert!(value.is_valid());
    value.integer_value = Some("0".to_owned());
    let report = value.validate();
    assert!(!report.is_valid());
    assert!(report.is_complete());
    assert_eq!(report.issues()[0].code(), "oneof.payload_unexpected");
    value.integer_value = None;
    value.boolean_value = None;
    assert_eq!(value.validate().issues()[0].code(), "oneof.payload_missing");
}

#[test]
fn name_expression_and_shared_pending_evaluation_arm_are_typed_cases() {
    let expression = r::ExpressionRecord {
        view: r::ExpressionView::Name,
        name_details: Some(r::NameExpressionDetails::default()),
        ..Default::default()
    };
    assert!(expression.is_valid());
    for operation in [r::PendingOperation::Value, r::PendingOperation::Expansion] {
        let mut pending = r::PendingRecord {
            operation,
            evaluation: Some(r::PendingEvaluationDetails::default()),
            ..Default::default()
        };
        assert!(pending.is_valid());
        pending.application = Some(r::PendingApplicationDetails::default());
        assert!(!pending.is_valid());
    }
}

#[test]
fn source_graph_reports_nested_oneof_errors_and_writer_rejects_them() {
    let parser = Parser::embedded().unwrap();
    let graph = resolved_graph::resolve_program(
        &parser,
        &[(
            "main.garns".to_owned(),
            include_str!("data/resolved_graph/shared_type.garns").to_owned(),
        )],
        &[RootRequest {
            file: "main.garns".to_owned(),
            selector: vec!["Data".to_owned(), "User".to_owned()],
        }],
        128,
    )
    .unwrap();
    assert!(graph.route_audit().root.is_empty());
    assert!(graph.route_audit().in_task.is_empty());
    assert!(graph.route_audit().scheduler["entry"] > 0);
    let mut document = graph.to_records().unwrap();
    let node = document
        .nodes
        .values_mut()
        .find(|node| node.declaration.is_some())
        .unwrap();
    node.sequence = Some(r::SequenceRecord {
        representation: r::SequenceKind::Items,
        items: Some(r::SequenceItems::default()),
        ..Default::default()
    });
    let local = document.validate_with_options(r::ValidationOptions { recursive: false });
    assert!(local.is_valid());
    let nested = document.validate();
    assert!(!nested.is_valid());
    assert!(
        nested
            .issues()
            .iter()
            .any(|issue| issue.code() == "oneof.payload_unexpected")
    );
    assert_eq!(
        resolved_graph::write_records(&document).unwrap_err().code(),
        "E_GRAPH_FORMAT"
    );
    for node in document.nodes.values_mut() {
        if node.declaration.is_some() {
            node.sequence = None;
        }
    }
    assert!(document.is_valid());
    assert!(!nested.is_valid(), "the old report is a snapshot");
    assert_eq!(
        resolved_graph::write_records(&document).unwrap(),
        graph.to_json().unwrap()
    );
}
