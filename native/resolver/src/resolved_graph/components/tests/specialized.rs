use super::*;

fn checked_views() -> (Vec<Node>, Metadata) {
    let (mut nodes, mut metadata) = baseline();
    nodes.extend([
        node(
            "Constrained",
            Kind::Type,
            View::CheckedType {
                fields: vec![],
                base_type: 2,
                requires: vec![1],
            },
        ),
        node(
            "Valid",
            Kind::Concept,
            View::Concept {
                condition: 0,
                constant_value: None,
            },
        ),
        node(
            "Rows",
            Kind::Target,
            View::CheckedResource {
                row_type: Some(8),
                fields: vec![3],
                identity_paths: Some(vec![vec!["id".into()]]),
                constraints: vec![0],
                target_name: None,
            },
        ),
    ]);
    metadata.owners.extend([Some(0), Some(0), Some(0)]);
    metadata
        .declaration_views
        .extend([Some(0), Some(0), Some(0)]);
    metadata.views[0].members.extend([8, 9, 10]);
    metadata.lookups.extend([
        found(0, 0, "initial", "Constrained", 8, None),
        found(0, 0, "initial", "Valid", 9, None),
        found(0, 0, "initial", "Rows", 10, None),
    ]);
    metadata
        .worlds
        .get_mut(&0)
        .unwrap()
        .lookups
        .extend([4, 5, 6]);
    let View::World { declarations } = &mut nodes[0].view else {
        unreachable!();
    };
    declarations.extend([8, 9, 10]);
    (nodes, metadata)
}

#[test]
fn checked_nominal_carrier_and_resource_fields_preserve_exact_targets() {
    let (nodes, metadata) = checked_views();
    metadata.validate(&nodes).unwrap();
    assert_eq!(
        metadata.inventory(&nodes, 0).unwrap(),
        vec![2, 3, 5, 8, 9, 10]
    );
    assert_eq!(
        metadata.find(&nodes, 0, &["Constrained".into()]).unwrap(),
        Some(8)
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["Constrained".into(), "id".into()])
            .unwrap(),
        Some(3)
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["Rows".into(), "id".into()])
            .unwrap(),
        Some(3)
    );
    assert_eq!(
        metadata.find(&nodes, 0, &["Valid".into()]).unwrap(),
        Some(9)
    );
    assert_eq!(metadata.owners[3], Some(2));
}

#[test]
fn checked_resource_namespace_uses_explicit_fields_without_reownership() {
    let (mut nodes, mut metadata) = checked_views();
    nodes.push(node("RowsSource", Kind::Target, View::Base));
    metadata.owners.push(None);
    metadata.declaration_views.push(None);
    metadata.declaration_views[10] = Some(1);
    metadata.views.push(ComponentView {
                member_lookup_status: "complete",
                projection_of: None,
                projection_members: vec![],
        role: "definition",
        component: None,
        facade: 10,
        definition: 11,
        bindings: vec![],
        members: vec![],
        edges: vec![],
        lexical_scopes: vec![],
    });
    metadata.lookups[6].continuation_view = Some(1);
    metadata.lookups.push(found(0, 1, "member", "id", 3, None));
    metadata.worlds.get_mut(&0).unwrap().lookups.push(7);
    metadata.validate(&nodes).unwrap();
    assert_eq!(
        metadata.domain(&nodes, 1, "member")["id"],
        BTreeSet::from([3])
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["Rows".into(), "id".into()])
            .unwrap(),
        Some(3)
    );
    assert_eq!(metadata.owners[3], Some(2));
    let View::CheckedResource { fields, .. } = &mut nodes[10].view else {
        unreachable!();
    };
    fields.clear();
    assert!(metadata.validate(&nodes).is_err());
}

#[test]
fn checked_type_namespace_does_not_invent_carrier_member_entries() {
    let (mut nodes, mut metadata) = checked_views();
    nodes.push(node("ConstrainedSource", Kind::Type, View::Base));
    metadata.owners.push(None);
    metadata.declaration_views.push(None);
    metadata.declaration_views[8] = Some(1);
    metadata.views.push(ComponentView {
                member_lookup_status: "complete",
                projection_of: None,
                projection_members: vec![],
        role: "definition",
        component: None,
        facade: 8,
        definition: 11,
        bindings: vec![],
        members: vec![],
        edges: vec![],
        lexical_scopes: vec![],
    });
    metadata.lookups[4].continuation_view = Some(1);
    metadata.validate(&nodes).unwrap();
    assert!(metadata.domain(&nodes, 1, "member").is_empty());
    assert_eq!(
        metadata
            .find(&nodes, 0, &["Constrained".into(), "id".into()])
            .unwrap_err()
            .code,
        "E_MEMBER"
    );
}

#[test]
fn checked_type_and_concept_roots_validate_exact_input_owner() {
    let (mut nodes, metadata) = checked_views();
    let mut expressions = vec![
        ExpressionNode {
            identity_owner: None,
            syntax: 0,
            children: vec![],
            result_type: None,
            details: ExpressionDetails::Structural,
        },
        ExpressionNode {
            identity_owner: None,
            syntax: 0,
            children: vec![],
            result_type: Some(8),
            details: ExpressionDetails::ValidationInput(8),
        },
    ];
    metadata
        .validate_expression_locals(&nodes, &expressions)
        .unwrap();
    expressions[1].details = ExpressionDetails::ValidationInput(9);
    assert!(
        metadata
            .validate_expression_locals(&nodes, &expressions)
            .is_err()
    );
    expressions[1].details = ExpressionDetails::ValidationInput(8);
    nodes[9].view = View::Concept {
        condition: 99,
        constant_value: None,
    };
    assert!(
        metadata
            .validate_expression_locals(&nodes, &expressions)
            .is_err()
    );
}

#[test]
fn nominal_carrier_cycles_are_rejected_without_traversing_record_fields() {
    let (mut nodes, metadata) = checked_views();
    nodes[8].view = View::CheckedType {
        fields: vec![],
        base_type: 8,
        requires: vec![],
    };
    assert!(metadata.validate(&nodes).is_err());
    nodes[8].view = View::CheckedType {
        fields: vec![],
        base_type: 2,
        requires: vec![],
    };
    nodes[3].view = View::Field { declared_type: 8 };
    metadata.validate(&nodes).unwrap();
    assert_eq!(
        metadata
            .find(&nodes, 0, &["Rows".into(), "id".into(), "id".into()])
            .unwrap(),
        Some(3)
    );
}

#[test]
fn richer_data_namespace_inventory_excludes_typed_runtime_locals() {
    let (mut nodes, mut metadata) = baseline();
    nodes.extend([
        node("RowSource", Kind::Record, View::Base),
        node("input", Kind::Local, View::Field { declared_type: 4 }),
    ]);
    metadata.owners.extend([None, Some(2)]);
    metadata.declaration_views.extend([None, Some(1)]);
    metadata.declaration_views[2] = Some(1);
    metadata.declaration_views[3] = Some(1);
    metadata.views.push(ComponentView {
                member_lookup_status: "complete",
                projection_of: None,
                projection_members: vec![],
        role: "definition",
        component: None,
        facade: 2,
        definition: 8,
        bindings: vec![],
        members: vec![3, 9],
        edges: vec![],
        lexical_scopes: vec![],
    });
    metadata.lookups[0].continuation_view = Some(1);
    metadata.lookups.extend([
        found(0, 1, "member", "id", 3, None),
        Lookup {
            root_world: 0,
            context_view: 1,
            mode: "member",
            name: "input".into(),
            outcome: "inaccessible",
            selected_source: None,
            target: None,
            continuation_view: None,
            candidates: vec![9],
            unavailable_reason: None,
        },
    ]);
    metadata.worlds.get_mut(&0).unwrap().lookups.extend([4, 5]);
    metadata.validate(&nodes).unwrap();
    assert_eq!(metadata.inventory(&nodes, 0).unwrap(), vec![2, 3, 5]);
}
