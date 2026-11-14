use super::super::components::{Metadata, ReferenceLinks};
use super::*;

fn node(name: &str, kind: Kind, view: View, arguments: Vec<Target>) -> Node {
    Node {
        name: name.into(),
        kind,
        path: vec![name.into()],
        origin: None,
        view,
        context: Context {
            arguments,
            ..Context::default()
        },
    }
}
fn nested() -> Data {
    let mut nodes = vec![
        node(
            "Boolean",
            Kind::BuiltinType,
            View::Type { fields: vec![] },
            vec![],
        ),
        node(
            "<constant>",
            Kind::Value,
            View::Constant { value: 0 },
            vec![],
        ),
        node(
            "<constant>",
            Kind::Value,
            View::Constant { value: 1 },
            vec![],
        ),
        node(
            "Box",
            Kind::Module,
            View::Base,
            vec![Target::Declaration(1)],
        ),
        node(
            "Box",
            Kind::Module,
            View::Base,
            vec![Target::Declaration(2)],
        ),
        node(
            "C",
            Kind::Concept,
            View::Concept {
                condition: 0,
                constant_value: None,
            },
            vec![Target::Declaration(3)],
        ),
        node(
            "C",
            Kind::Concept,
            View::Concept {
                condition: 0,
                constant_value: None,
            },
            vec![Target::Declaration(4)],
        ),
        node("N", Kind::Parameter, View::Base, vec![]),
    ];
    nodes[3].context.bindings = vec![(7, Target::Declaration(1))];
    nodes[4].context.bindings = vec![(7, Target::Declaration(2))];
    nodes[1].origin = Some(Origin {
        file: "synthetic.garns".into(),
        line: 1,
        column: 1,
        end_line: None,
        end_column: None,
    });
    nodes[2].origin = Some(Origin {
        file: "synthetic.garns".into(),
        line: 2,
        column: 1,
        end_line: None,
        end_column: None,
    });
    let mut metadata = Metadata {
        owners: vec![None; 8],
        declaration_views: vec![None; 8],
        reference_links: vec![ReferenceLinks::default(); 8],
        ..Metadata::default()
    };
    metadata.reference_links[4].semantic_reference = Some(3);
    metadata.reference_links[6].semantic_reference = Some(5);
    Data {
        identity: Arc::new(()),
        nodes,
        values: vec![Constant::integer(1), Constant::integer(1)],
        constant_identities: vec![0, 0],
        runtime_literals: vec![],
        field_expressions: Default::default(),
        requirements: Vec::new(),
        declaration_requirements: Default::default(),
        declaration_target_scopes: Default::default(),
        packs: vec![],
        expressions: vec![ExpressionNode {
            identity_owner: Some(5),
            syntax: 0,
            children: vec![],
            result_type: Some(0),
            details: ExpressionDetails::Structural,
        }],
        syntax: vec![SyntaxNode {
            identity: None,
            kind: "true".into(),
            text: None,
            children: vec![],
            origin: None,
        }],
        roots: vec![],
        diagnostics: vec![],
        audit: RouteAudit::default(),
        work: Work::default(),
        imported_text: None,
        metadata,
    }
}

#[test]
fn nested_occurrences_preserve_origins_with_semantic_equality() {
    let data = nested();
    validate(&data).unwrap();
    assert!(equivalent(&data, 1, 2));
    assert!(equivalent(&data, 3, 4));
    assert!(equivalent(&data, 5, 6));
    assert_ne!(data.nodes[1].origin, data.nodes[2].origin);
}

#[test]
fn typed_constants_binding_keys_and_order_cannot_be_forged() {
    for corruption in 0..4 {
        let mut data = nested();
        match corruption {
            0 => {
                data.values[1] = Constant::Boolean(true);
            }
            1 => {
                data.nodes[4].context.bindings.clear();
            }
            2 => {
                data.nodes[6].context.arguments.push(Target::Declaration(4));
            }
            3 => {
                data.nodes[4].name = "Other".into();
            }
            _ => {
                unreachable!();
            }
        }
        assert!(validate(&data).is_err(), "corruption {corruption}");
    }
}

#[test]
fn chains_self_links_and_owned_occurrences_fail() {
    for corruption in 0..4 {
        let mut data = nested();
        match corruption {
            0 => {
                data.metadata.reference_links[4].semantic_reference = Some(4);
            }
            1 => {
                data.metadata.reference_links[3].semantic_reference = Some(4);
            }
            2 => {
                data.metadata.owners[4] = Some(5);
            }
            3 => {
                data.metadata.reference_links[7].semantic_reference = Some(7);
            }
            _ => {
                unreachable!();
            }
        }
        assert!(validate(&data).is_err(), "corruption {corruption}");
    }
}

#[test]
fn body_syntax_and_normalized_result_links_are_checked() {
    let mut data = nested();
    data.syntax.push(SyntaxNode {
        identity: None,
        kind: "false".into(),
        text: None,
        children: vec![],
        origin: None,
    });
    data.expressions.push(ExpressionNode {
        identity_owner: Some(6),
        syntax: 1,
        children: vec![],
        result_type: Some(0),
        details: ExpressionDetails::Structural,
    });
    data.nodes[6].view = View::Concept {
        condition: 1,
        constant_value: None,
    };
    assert!(validate(&data).is_err());
    data.syntax[1].kind = "true".into();
    validate(&data).unwrap();
    data.expressions[1].result_type = None;
    assert!(validate(&data).is_err());
}

#[test]
fn declaration_requirements_and_scopes_keep_semantic_facets_and_public_getters() {
    let mut data = nested();
    data.requirements = vec![
        RequirementNode {
            role: "family",
            expression: 0,
            origin: None,
        },
        RequirementNode {
            role: "family",
            expression: 0,
            origin: None,
        },
    ];
    data.declaration_requirements.insert(5, vec![0]);
    data.declaration_requirements.insert(6, vec![1]);
    data.declaration_target_scopes.insert(
        5,
        vec![Attachment {
            module: 3,
            owner_path: vec!["app".into()],
            origin: None,
        }],
    );
    data.declaration_target_scopes.insert(
        6,
        vec![Attachment {
            module: 4,
            owner_path: vec!["app".into()],
            origin: None,
        }],
    );
    validate(&data).unwrap();
    let data = Arc::new(data);
    let occurrence = Declaration {
        data: data.clone(),
        node: 6,
    };
    let requirement = occurrence.template_requirements().next().unwrap();
    assert_eq!(requirement.role(), "family");
    assert_eq!(
        requirement.expression().result_type().unwrap().name(),
        "Boolean"
    );
    let scope = occurrence.target_scopes().next().unwrap();
    assert_eq!(scope.owner_path(), &["app"]);
    assert_eq!(
        scope.module().identity(),
        Declaration { data, node: 3 }.identity()
    );
}

#[test]
fn declaration_facet_corruption_is_rejected_even_for_unused_records() {
    for corruption in 0..5 {
        let mut data = nested();
        data.requirements.push(RequirementNode {
            role: "family",
            expression: 0,
            origin: None,
        });
        data.requirements.push(RequirementNode {
            role: "family",
            expression: 0,
            origin: None,
        });
        data.declaration_requirements.insert(5, vec![0]);
        data.declaration_requirements.insert(6, vec![1]);
        match corruption {
            0 => {
                data.requirements[1].role = "unknown";
            }
            1 => {
                data.requirements[1].role = "local";
            }
            2 => {
                data.requirements[1].expression = 999;
            }
            3 => {
                data.declaration_requirements.insert(6, vec![1, 1]);
            }
            4 => {
                data.declaration_target_scopes.insert(
                    5,
                    vec![Attachment {
                        module: 0,
                        owner_path: vec!["app".into()],
                        origin: None,
                    }],
                );
            }
            _ => {
                unreachable!();
            }
        }
        assert!(validate(&data).is_err(), "corruption {corruption}");
    }
}
