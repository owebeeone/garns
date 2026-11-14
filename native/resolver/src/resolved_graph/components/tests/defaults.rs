use super::*;

fn value_expression(details: ExpressionDetails) -> ExpressionNode {
    ExpressionNode {
        identity_owner: Some(5),
        syntax: 0,
        children: vec![],
        result_type: Some(4),
        details,
    }
}

#[test]
fn declared_parameter_default_is_checked_without_reinterpreting_source_order() {
    let (mut nodes, metadata) = baseline();
    nodes[6].kind = Kind::Local;
    // The checker supplies this self-reference as a typed local fact. Import
    // verifies its owner, rather than inventing an earlier-parameter rule.
    let expressions = vec![value_expression(ExpressionDetails::Name(6))];
    metadata.validate(&nodes).unwrap();
    metadata
        .validate_parameter_defaults(&nodes, &expressions, [(6, 0)])
        .unwrap();
    metadata
        .validate_expression_locals(&nodes, &expressions)
        .unwrap();
}

#[test]
fn defaults_cannot_target_body_locals_nondeclarations_or_nonvalue_roots() {
    let (mut nodes, mut metadata) = baseline();
    nodes[6].kind = Kind::Local;
    nodes.push(node(
        "body_local",
        Kind::Local,
        View::Field { declared_type: 4 },
    ));
    metadata.owners.push(Some(5));
    metadata.declaration_views.push(Some(0));
    let mut expressions = vec![value_expression(ExpressionDetails::Structural)];
    for target in [8, 4, 99] {
        assert!(
            metadata
                .validate_parameter_defaults(&nodes, &expressions, [(target, 0)])
                .is_err()
        );
    }
    assert!(
        metadata
            .validate_parameter_defaults(&nodes, &expressions, [(6, 99)])
            .is_err()
    );
    assert!(
        metadata
            .validate_parameter_defaults(&nodes, &expressions, [(6, 0), (6, 0)])
            .is_err()
    );
    expressions[0].result_type = None;
    assert!(
        metadata
            .validate_parameter_defaults(&nodes, &expressions, [(6, 0)])
            .is_err()
    );
}

#[test]
fn default_traversal_checks_local_owner_but_permits_checked_lexical_helpers() {
    let (mut nodes, mut metadata) = baseline();
    nodes[6].kind = Kind::Local;
    nodes.push(node(
        "other_parameter",
        Kind::Local,
        View::Field { declared_type: 4 },
    ));
    nodes[7].view = View::Callable {
        parameters: vec![8],
        body: None,
        implementation_kind: "external",
    };
    metadata.owners.push(Some(7));
    metadata.declaration_views.push(None);
    let mut expressions = vec![
        value_expression(ExpressionDetails::Structural),
        value_expression(ExpressionDetails::Name(8)),
    ];
    expressions[0].children.push(1);
    metadata.validate(&nodes).unwrap();
    assert!(
        metadata
            .validate_parameter_defaults(&nodes, &expressions, [(6, 0)])
            .is_err()
    );
    expressions[1].details = ExpressionDetails::Name(7);
    metadata
        .validate_parameter_defaults(&nodes, &expressions, [(6, 0)])
        .unwrap();
    expressions[0].identity_owner = Some(7);
    assert!(
        metadata
            .validate_parameter_defaults(&nodes, &expressions, [(6, 0)])
            .is_err()
    );
}
