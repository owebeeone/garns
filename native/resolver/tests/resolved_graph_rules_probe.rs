//! Feasibility probe: authored Taut-side metadata -> generated macro invocation
//! -> compiled checks over real scheduler-produced graph records.
//! This does not install a new production validator or semantic evaluator.

use std::collections::BTreeMap;

use garns_resolver::resolved_graph::{RootRequest, records as r, resolve_program};
use garns_syntax::Parser;

struct Expected {
    tag: Option<r::NodeTag>,
    view: Option<r::DeclarationView>,
    kind: Option<&'static str>,
}

type Nodes = BTreeMap<String, r::NodeRecord>;

type Check = Result<(), String>;

fn check_reference(nodes: &Nodes, reference: &r::NodeRef, expected: Expected) -> Check {
    let target = nodes
        .get(&reference.node_id)
        .ok_or_else(|| format!("missing graph target {}", reference.node_id))?;
    check_node_payload(target)?;
    if expected.tag.is_some_and(|tag| target.tag != tag) {
        return Err("wrong target node category".to_owned());
    }
    if expected.view.is_some() || expected.kind.is_some() {
        let declaration = target
            .declaration
            .as_ref()
            .ok_or_else(|| "expected a declaration target".to_owned())?;
        if expected.view.is_some_and(|view| declaration.view != view) {
            return Err("wrong target declaration view".to_owned());
        }
        if expected.kind.is_some_and(|kind| declaration.kind != kind) {
            return Err("wrong target declaration kind".to_owned());
        }
    }
    Ok(())
}

// The schema decides presence; the rule metadata decides target predicates.
// The macro supplies repetitive Rust plumbing, not compiler resolution rules.
macro_rules! graph_reference_field {
    (required, $record:ident, $field:ident, $nodes:ident, $expected:expr) => {
        check_reference($nodes, &$record.$field, $expected)?;
    };
    (optional, $record:ident, $field:ident, $nodes:ident, $expected:expr) => {
        if let Some(reference) = &$record.$field {
            check_reference($nodes, reference, $expected)?;
        }
    };
}

macro_rules! graph_reference_rule {
    ($name:ident: $record:ident { $($presence:ident $field:ident => $expected:expr,)* }) => {
        fn $name(record: &r::$record, nodes: &Nodes) -> Check {
            $(graph_reference_field!($presence, record, $field, nodes, $expected);)*
            Ok(())
        }
    };
}

macro_rules! graph_tagged_payload {
    ($name:ident: $record:ident, $discriminator:ident, $tag:ident { $($field:ident => $variant:ident,)* }) => {
        fn $name(record: &r::$record) -> Check {
            let count = 0 $(+ usize::from(record.$field.is_some()))*;
            let selected_present = match record.$discriminator {
                $(r::$tag::$variant => record.$field.is_some(),)*
            };
            if count != 1 || !selected_present {
                return Err("missing, extra or mismatched tagged graph payload".to_owned());
            }
            Ok(())
        }
    };
}

include!("data/resolved_graph/rules_probe.rs");

fn source_records() -> r::GraphDocument {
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

fn record_id(document: &r::GraphDocument, name: &str) -> String {
    document
        .nodes
        .iter()
        .find(|(_, node)| node.declaration.as_ref().is_some_and(|d| d.name == name))
        .unwrap()
        .0
        .clone()
}

#[test]
fn generated_checks_accept_the_real_scheduler_graph_and_reject_wrong_type_links() {
    let document = source_records();
    let integer = record_id(&document, "Integer");
    let field = record_id(&document, "id");
    let record = record_id(&document, "User");
    for node in document.nodes.values() {
        check_node_payload(node).unwrap();
        if let Some(field) = node.declaration.as_ref().and_then(|d| d.field.as_ref()) {
            check_field_type(field, &document.nodes).unwrap();
        }
    }
    // Both scalar and authored record types are legitimate targets.
    for id in [integer, record] {
        check_field_type(
            &r::FieldDetails {
                declared_type: r::NodeRef { node_id: id },
            },
            &document.nodes,
        )
        .unwrap();
    }
    for id in [field, "missing".to_owned()] {
        let failure = check_field_type(
            &r::FieldDetails {
                declared_type: r::NodeRef { node_id: id },
            },
            &document.nodes,
        );
        assert!(failure.is_err());
    }
}

#[test]
fn binding_rules_distinguish_formal_kind_from_actual_identity() {
    let mut document = source_records();
    let actual = r::NodeRef {
        node_id: record_id(&document, "Integer"),
    };
    let record = record_id(&document, "User");
    let mut formal = document.nodes[&record].declaration.clone().unwrap();
    formal.kind = "parameter".to_owned();
    formal.view = r::DeclarationView::Declaration;
    formal.type_details = None;
    document.nodes.insert(
        "formal".to_owned(),
        r::NodeRecord {
            declaration: Some(formal),
            ..r::NodeRecord::default()
        },
    );
    let binding = r::BindingRecord {
        formal: r::NodeRef {
            node_id: "formal".to_owned(),
        },
        actual: actual.clone(),
    };
    check_binding(&binding, &document.nodes).unwrap();
    let wrong_formal = r::BindingRecord {
        formal: actual.clone(),
        actual: actual.clone(),
    };
    assert!(check_binding(&wrong_formal, &document.nodes).is_err());
    let missing_actual = r::BindingRecord {
        actual: r::NodeRef {
            node_id: "absent".to_owned(),
        },
        ..binding
    };
    assert!(check_binding(&missing_actual, &document.nodes).is_err());
}

#[test]
fn nullable_reference_presence_is_inferred_from_the_taut_field() {
    let document = source_records();
    let id = record_id(&document, "User");
    let mut alias = document.nodes[&id].declaration.clone().unwrap();
    assert!(alias.alias_target.is_none());
    check_alias(&alias, &document.nodes).unwrap();
    alias.alias_target = Some(r::NodeRef { node_id: id });
    check_alias(&alias, &document.nodes).unwrap();
    alias.alias_target = Some(r::NodeRef {
        node_id: "missing".to_owned(),
    });
    assert!(check_alias(&alias, &document.nodes).is_err());
}

#[test]
fn tagged_rule_rejects_missing_extra_and_wrong_arms_without_discarding_them() {
    let document = source_records();
    let id = record_id(&document, "User");
    let valid = document.nodes[&id].clone();
    check_node_payload(&valid).unwrap();
    let mut missing = valid.clone();
    missing.declaration = None;
    assert!(check_node_payload(&missing).is_err());
    let mut extra = valid.clone();
    extra.value = Some(r::ValueRecord::default());
    assert!(check_node_payload(&extra).is_err());
    let mut mismatched = valid;
    mismatched.tag = r::NodeTag::Value;
    assert!(check_node_payload(&mismatched).is_err());
}
