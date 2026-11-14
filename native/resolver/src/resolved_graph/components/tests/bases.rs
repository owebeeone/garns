use super::*;
fn named_bases() -> (Vec<Node>, Metadata) {
    let mut nodes = vec![
        node(
            "App",
            Kind::World,
            View::World {
                declarations: vec![8, 10, 9, 11],
            },
        ),
        node("AppDefinition", Kind::World, View::Base),
        node("Base", Kind::Module, View::Base),
        node("Base", Kind::Module, View::Base),
        node("BaseDefinition", Kind::Module, View::Base),
        node("T", Kind::Parameter, View::Base),
        node("Integer", Kind::BuiltinType, View::Type { fields: vec![] }),
        node("Text", Kind::BuiltinType, View::Type { fields: vec![] }),
        node("Row", Kind::Record, View::Type { fields: vec![10] }),
        node("Row", Kind::Record, View::Type { fields: vec![11] }),
        node("id", Kind::Field, View::Field { declared_type: 6 }),
        node("id", Kind::Field, View::Field { declared_type: 7 }),
    ];
    nodes[2].path = vec!["app".into(), "Base".into()];
    nodes[3].path = nodes[2].path.clone();
    let views = vec![
        ComponentView {
            member_lookup_status: "complete",
            projection_of: None,
            projection_members: vec![],
            role: "created_primary",
            component: Some(0),
            facade: 0,
            definition: 1,
            bindings: vec![],
            members: vec![],
            edges: vec![0, 1],
            lexical_scopes: vec![],
        },
        ComponentView {
            member_lookup_status: "complete",
            projection_of: None,
            projection_members: vec![],
            role: "owned_base",
            component: Some(0),
            facade: 2,
            definition: 4,
            bindings: vec![(5, Target::Declaration(6))],
            members: vec![5, 8],
            edges: vec![],
            lexical_scopes: vec![],
        },
        ComponentView {
            member_lookup_status: "complete",
            projection_of: None,
            projection_members: vec![],
            role: "owned_base",
            component: Some(0),
            facade: 3,
            definition: 4,
            bindings: vec![(5, Target::Declaration(7))],
            members: vec![5, 9],
            edges: vec![],
            lexical_scopes: vec![],
        },
    ];
    let mut left_type = found(0, 1, "member", "T", 6, None);
    left_type.selected_source = Some(5);
    let mut right_type = found(0, 2, "member", "T", 7, None);
    right_type.selected_source = Some(5);
    let mut metadata = Metadata {
        owners: vec![
            None,
            None,
            Some(0),
            Some(0),
            None,
            Some(4),
            None,
            None,
            Some(2),
            Some(3),
            Some(8),
            Some(9),
        ],
        declaration_views: vec![
            Some(0),
            None,
            Some(1),
            Some(2),
            None,
            None,
            None,
            None,
            Some(1),
            Some(2),
            Some(1),
            Some(2),
        ],
        views,
        edges: vec![
            ComponentEdge {
                source_view: 0,
                target_view: 1,
                role: "owned_base",
                alias: Some("left".into()),
                visibility: "public",
                origin: None,
                binding_formal: None,
            },
            ComponentEdge {
                source_view: 0,
                target_view: 2,
                role: "owned_base",
                alias: Some("right".into()),
                visibility: "public",
                origin: None,
                binding_formal: None,
            },
        ],
        lookups: vec![
            found(0, 0, "initial", "left", 2, Some(1)),
            found(0, 0, "initial", "right", 3, Some(2)),
            found(0, 1, "member", "Row", 8, None),
            found(0, 2, "member", "Row", 9, None),
            left_type,
            right_type,
            Lookup {
                root_world: 0,
                context_view: 0,
                mode: "initial",
                name: "Row".into(),
                outcome: "ambiguous",
                selected_source: None,
                target: None,
                continuation_view: None,
                candidates: vec![8, 9],
                unavailable_reason: None,
            },
            Lookup {
                root_world: 0,
                context_view: 0,
                mode: "initial",
                name: "T".into(),
                outcome: "ambiguous",
                selected_source: None,
                target: None,
                continuation_view: None,
                candidates: vec![5],
                unavailable_reason: None,
            },
        ],
        worlds: BTreeMap::from([(
            0,
            WorldMetadata {
                primary_view: 0,
                lookups: vec![0, 1, 2, 3, 4, 5, 6, 7],
            },
        )]),
        ..Metadata::default()
    };
    for context_view in [1, 2] {
        let row = metadata.lookups.len();
        metadata.lookups.push(Lookup {
            root_world: 0,
            context_view,
            mode: "member",
            name: "Surface".into(),
            outcome: "unavailable",
            selected_source: None,
            target: None,
            continuation_view: None,
            candidates: vec![],
            unavailable_reason: Some("unsupported"),
        });
        metadata.worlds.get_mut(&0).unwrap().lookups.push(row);
    }
    (nodes, metadata)
}

#[test]
fn named_bound_bases_share_creation_but_keep_facades_and_members_distinct() {
    let (nodes, metadata) = named_bases();
    metadata.validate(&nodes).unwrap();
    assert_eq!(metadata.views[1].component, metadata.views[2].component);
    assert_eq!(metadata.find(&nodes, 0, &["left".into()]).unwrap(), Some(2));
    assert_eq!(
        metadata.find(&nodes, 0, &["right".into()]).unwrap(),
        Some(3)
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["left".into(), "Row".into(), "id".into()])
            .unwrap(),
        Some(10)
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["right".into(), "Row".into(), "id".into()])
            .unwrap(),
        Some(11)
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["left".into(), "T".into()])
            .unwrap(),
        Some(6)
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["right".into(), "T".into()])
            .unwrap(),
        Some(7)
    );
    for name in ["T", "Row"] {
        assert_eq!(
            metadata.find(&nodes, 0, &[name.into()]).unwrap_err().code,
            "E_AMBIGUOUS"
        );
    }
    assert_eq!(metadata.owners[8], Some(2));
    assert_eq!(metadata.owners[9], Some(3));
}

#[test]
fn swapped_missing_continuations_and_base_ownership_fail_import_validation() {
    for corruption in 0..7 {
        let (nodes, mut metadata) = named_bases();
        match corruption {
            0 => metadata.lookups[0].continuation_view = Some(2),
            1 => metadata.lookups[0].continuation_view = None,
            2 => metadata.owners[8] = Some(0),
            3 => metadata.owners[0] = Some(2),
            4 => metadata.views[0].edges.clear(),
            5 => {
                metadata.edges[1].target_view = 1;
            }
            6 => {
                metadata.owners[4] = Some(2);
            }
            _ => {
                unreachable!();
            }
        }
        assert!(
            metadata.validate(&nodes).is_err(),
            "corruption {corruption}"
        );
    }
}
#[test]
fn uncreated_definition_inheritance_uses_definition_views_without_fake_creation() {
    let (mut nodes, mut metadata) = baseline();
    nodes.extend([
        node("DerivedDefinition", Kind::Module, View::Base),
        node("DerivedSource", Kind::Module, View::Base),
        node("BaseDefinition", Kind::Module, View::Base),
        node("BaseSource", Kind::Module, View::Base),
        node("Inherited", Kind::Record, View::Type { fields: vec![] }),
    ]);
    metadata.owners.extend([None, None, None, None, Some(10)]);
    metadata
        .declaration_views
        .extend([Some(1), None, Some(2), None, Some(2)]);
    metadata.views[0].lexical_scopes[0].members.push(8);
    metadata.views.extend([
        ComponentView {
            member_lookup_status: "complete",
            projection_of: None,
            projection_members: vec![],
            role: "definition",
            component: None,
            facade: 8,
            definition: 9,
            bindings: vec![],
            members: vec![],
            edges: vec![0],
            lexical_scopes: vec![],
        },
        ComponentView {
            member_lookup_status: "complete",
            projection_of: None,
            projection_members: vec![],
            role: "definition",
            component: None,
            facade: 10,
            definition: 11,
            bindings: vec![],
            members: vec![12],
            edges: vec![],
            lexical_scopes: vec![],
        },
    ]);
    metadata.edges.push(ComponentEdge {
        source_view: 1,
        target_view: 2,
        role: "owned_base",
        alias: None,
        visibility: "public",
        origin: None,
        binding_formal: None,
    });
    metadata.lookups.extend([
        found(0, 0, "initial", "DerivedDefinition", 8, Some(1)),
        found(0, 1, "member", "Inherited", 12, None),
    ]);
    metadata
        .worlds
        .get_mut(&0)
        .unwrap()
        .lookups
        .extend([4, 5, 6]);
    metadata.lookups.push(Lookup {
        root_world: 0,
        context_view: 1,
        mode: "member",
        name: "Surface".into(),
        outcome: "unavailable",
        selected_source: None,
        target: None,
        continuation_view: None,
        candidates: vec![],
        unavailable_reason: Some("unsupported"),
    });
    metadata.validate(&nodes).unwrap();
    assert_eq!(
        metadata
            .find(&nodes, 0, &["DerivedDefinition".into(), "Inherited".into()])
            .unwrap(),
        Some(12)
    );
    assert_eq!(metadata.inventory(&nodes, 0).unwrap(), vec![2, 3, 5]);
    assert!(metadata.views[1].component.is_none());
    assert!(metadata.views[2].component.is_none());
    assert_eq!(metadata.owners[12], Some(10));
    metadata.edges[0].target_view = 0;
    assert!(metadata.validate(&nodes).is_err());
}

#[test]
fn equal_actual_formal_ambiguity_requires_distinct_provider_contexts() {
    let (mut nodes, mut metadata) = named_bases();
    for (view, facade) in [(1, 2), (2, 3)] {
        metadata.views[view].role = "created_primary";
        metadata.views[view].component = Some(facade);
        metadata.views[view].bindings[0].1 = Target::Declaration(6);
        metadata.owners[facade] = None;
    }
    for edge in &mut metadata.edges {
        edge.role = "shared_base";
    }
    metadata.lookups[5].target = Some(6);
    nodes[11].view = View::Field { declared_type: 6 };
    metadata.validate(&nodes).unwrap();
    assert_eq!(
        metadata.find(&nodes, 0, &["T".into()]).unwrap_err().code,
        "E_AMBIGUOUS"
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["left".into(), "T".into()])
            .unwrap(),
        Some(6)
    );
    assert_eq!(
        metadata
            .find(&nodes, 0, &["right".into(), "T".into()])
            .unwrap(),
        Some(6)
    );
    metadata.edges[1].target_view = 1;
    let error = metadata.validate(&nodes).unwrap_err();
    assert!(error.message.contains("negative lookup payload"));
}

#[test]
fn removing_a_formal_binding_cannot_leave_single_candidate_ambiguity() {
    let (nodes, mut metadata) = named_bases();
    metadata.views[2].bindings.clear();
    let error = metadata.validate(&nodes).unwrap_err();
    assert!(
        error.message.contains("destination/continuation")
            || error.message.contains("negative lookup payload")
    );
}
