//! Direct generated lookup/payload checks. No handwritten GARNS-aware validator
//! or host/macro implementation is supplied by this test.

use garns_resolver::resolved_graph::{RootRequest, records as r, resolve_program};
use garns_syntax::Parser;

include!("data/resolved_graph/direct_rules_probe.rs");

fn document() -> r::GraphDocument {
    let parser = Parser::embedded().unwrap();
    let graph = resolve_program(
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
    graph.to_records().unwrap()
}

fn named(document: &r::GraphDocument, name: &str) -> String {
    document
        .nodes
        .iter()
        .find(|(_, node)| node.declaration.as_ref().is_some_and(|d| d.name == name))
        .unwrap()
        .0
        .clone()
}

fn field(document: &r::GraphDocument) -> r::FieldDetails {
    document.nodes[&named(document, "id")]
        .declaration
        .as_ref()
        .unwrap()
        .field
        .clone()
        .unwrap()
}

#[test]
fn real_scheduler_graph_passes_direct_generated_validation() {
    let document = document();
    for root in &document.roots {
        validate_required_type_root(&document, root).unwrap();
    }
    for node in document.nodes.values() {
        if let Some(declaration) = &node.declaration {
            validate_alias_reference(&document, declaration).unwrap();
            if let Some(field) = &declaration.field {
                validate_field_reference(&document, field).unwrap();
            }
        }
    }
    let details = r::FieldDetails {
        declared_type: r::NodeRef {
            node_id: named(&document, "User"),
        },
    };
    validate_field_reference(&document, &details).unwrap();
}

#[test]
fn missing_and_wrong_category_are_distinct_generated_failures() {
    let mut document = document();
    let missing = r::FieldDetails {
        declared_type: r::NodeRef {
            node_id: "absent".to_owned(),
        },
    };
    assert_eq!(
        validate_field_reference(&document, &missing),
        Err(ProbeGraphError::MissingTarget("FieldDetails.declared_type"))
    );
    let wrong = r::FieldDetails {
        declared_type: r::NodeRef {
            node_id: named(&document, "id"),
        },
    };
    assert_eq!(
        validate_field_reference(&document, &wrong),
        Err(ProbeGraphError::WrongTarget("FieldDetails.declared_type"))
    );
    document.nodes.insert(
        "value".to_owned(),
        r::NodeRecord {
            tag: r::NodeTag::Value,
            value: Some(r::ValueRecord::default()),
            ..r::NodeRecord::default()
        },
    );
    let wrong = r::FieldDetails {
        declared_type: r::NodeRef {
            node_id: "value".to_owned(),
        },
    };
    assert_eq!(
        validate_field_reference(&document, &wrong),
        Err(ProbeGraphError::WrongTarget("FieldDetails.declared_type"))
    );
}

#[test]
fn outer_and_nested_discriminators_reject_missing_extra_or_mismatched_payloads() {
    let baseline = document();
    let details = field(&baseline);
    let target = named(&baseline, "Integer");
    for mode in [
        "outer-missing",
        "outer-extra",
        "outer-mismatch",
        "nested-missing",
        "nested-extra",
        "nested-mismatch",
    ] {
        let mut document = baseline.clone();
        let node = document.nodes.get_mut(&target).unwrap();
        match mode {
            "outer-missing" => {
                node.declaration = None;
            }
            "outer-extra" => {
                node.value = Some(r::ValueRecord::default());
            }
            "outer-mismatch" => {
                node.tag = r::NodeTag::Expression;
            }
            "nested-missing" => {
                node.declaration.as_mut().unwrap().type_details = None;
            }
            "nested-extra" => {
                node.declaration.as_mut().unwrap().field = Some(r::FieldDetails::default());
            }
            "nested-mismatch" => {
                node.declaration.as_mut().unwrap().view = r::DeclarationView::Field;
            }
            _ => {
                unreachable!();
            }
        }
        assert!(
            matches!(
                validate_field_reference(&document, &details),
                Err(ProbeGraphError::InvalidPayload(_))
            ),
            "{mode}"
        );
    }
}

#[test]
fn explicit_null_policies_allow_absence_or_require_a_reference() {
    let document = document();
    let mut declaration = document.nodes[&named(&document, "User")]
        .declaration
        .clone()
        .unwrap();
    assert!(declaration.alias_target.is_none());
    validate_alias_reference(&document, &declaration).unwrap();
    declaration.alias_target = Some(r::NodeRef {
        node_id: named(&document, "Integer"),
    });
    validate_alias_reference(&document, &declaration).unwrap();
    declaration.alias_target = Some(r::NodeRef {
        node_id: "absent".to_owned(),
    });
    assert!(matches!(
        validate_alias_reference(&document, &declaration),
        Err(ProbeGraphError::MissingTarget(_))
    ));
    let mut root = document.roots[0].clone();
    root.node = None;
    assert_eq!(
        validate_required_type_root(&document, &root),
        Err(ProbeGraphError::NullReference("RootOutcome.node"))
    );
}

#[test]
fn validation_is_explicit_and_drafts_can_be_repaired_without_constructor_or_codec_checks() {
    let mut draft = document();
    let details = field(&draft);
    let type_id = named(&draft, "Integer");
    let payload = draft.nodes.get_mut(&type_id).unwrap().declaration.take();

    // This is a representable record with an invalid oneof. Neither mutation
    // nor the existing Taut record codec runs the new semantic validator.
    let encoded = draft.to_cbor();
    let decoded = r::GraphDocument::from_cbor(&encoded).unwrap();
    assert_eq!(decoded, draft);
    let before_validation = draft.clone();
    assert_eq!(
        validate_field_reference(&draft, &details),
        Err(ProbeGraphError::InvalidPayload("NodeRecord"))
    );
    assert_eq!(draft, before_validation);

    // Repair the same draft in place. Validation observes it without fixing,
    // freezing, re-resolving or retaining a stale successful result.
    draft.nodes.get_mut(&type_id).unwrap().declaration = payload;
    let repaired = draft.clone();
    validate_field_reference(&draft, &details).unwrap();
    assert_eq!(draft, repaired);

    // Later mutation invalidates the record again; callers choose when to check.
    draft.nodes.get_mut(&type_id).unwrap().declaration = None;
    assert!(matches!(
        validate_field_reference(&draft, &details),
        Err(ProbeGraphError::InvalidPayload("NodeRecord"))
    ));
}
