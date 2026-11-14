use super::*;

fn projected() -> (Vec<Node>, Metadata) {
    let (mut nodes, mut metadata) = baseline();
    nodes.extend([
        node("Data", Kind::Module, View::Base),
        node("DataDefinition", Kind::Module, View::Base),
        node("Public", Kind::NameAlias, View::Alias { target: 4 }),
        node("Private", Kind::NameAlias, View::Alias { target: 4 }),
        node("Data", Kind::Module, View::Base),
    ]);
    metadata.owners.extend([None, None, Some(8), Some(8), None]);
    metadata
        .declaration_views
        .extend([Some(1), None, Some(1), Some(1), Some(2)]);
    metadata.reference_links = vec![ReferenceLinks::default(); nodes.len()];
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
            members: vec![10, 11],
            edges: vec![],
            lexical_scopes: vec![],
        },
        ComponentView {
            member_lookup_status: "complete",
            projection_of: Some(1),
            projection_members: vec![
                ProjectionMember {
                    name: "Public".into(),
                    public_sources: vec![10],
                },
                ProjectionMember {
                    name: "Private".into(),
                    public_sources: vec![],
                },
            ],
            role: "surface_projection",
            component: None,
            facade: 12,
            definition: 9,
            bindings: vec![],
            members: vec![],
            edges: vec![],
            lexical_scopes: vec![],
        },
    ]);
    metadata
        .lookups
        .push(found(0, 0, "initial", "Data", 8, Some(1)));
    for view in [1, 2] {
        let mut public = found(0, view, "member", "Public", 4, None);
        public.selected_source = Some(10);
        metadata.lookups.push(public);
        metadata.lookups.push(Lookup {
            root_world: 0,
            context_view: view,
            mode: "member",
            name: "Private".into(),
            outcome: "inaccessible",
            selected_source: None,
            target: None,
            continuation_view: None,
            candidates: vec![11],
            unavailable_reason: None,
        });
        metadata
            .lookups
            .push(found(0, view, "member", "Surface", 12, Some(2)));
    }
    metadata.worlds.get_mut(&0).unwrap().lookups.extend(4..11);
    (nodes, metadata)
}

#[test]
fn projection_keeps_canonical_members_and_root_keyed_negatives() {
    let (nodes, metadata) = projected();
    metadata.validate(&nodes).unwrap();
    assert_eq!(
        metadata
            .find(&nodes, 0, &["Data".into(), "Surface".into()])
            .unwrap(),
        Some(12)
    );
    assert_eq!(
        metadata
            .find(
                &nodes,
                0,
                &["Data".into(), "Surface".into(), "Surface".into()]
            )
            .unwrap(),
        Some(12)
    );
    for prefix in [vec!["Data"], vec!["Data", "Surface"]] {
        let mut path: Vec<String> = prefix.iter().map(|part| (*part).into()).collect();
        path.push("Public".into());
        assert_eq!(metadata.find(&nodes, 0, &path).unwrap(), Some(4));
        *path.last_mut().unwrap() = "Private".into();
        assert_eq!(
            metadata.find(&nodes, 0, &path).unwrap_err().code,
            "E_VISIBILITY"
        );
    }
    assert_eq!(metadata.inventory(&nodes, 0).unwrap(), vec![2, 3, 5]);
}

#[test]
fn pending_projection_preserves_known_private_and_unknown_tail() {
    let (nodes, mut metadata) = projected();
    metadata.views[1].member_lookup_status = "pending";
    metadata.views[2].member_lookup_status = "pending";
    metadata.validate(&nodes).unwrap();
    for name in ["T", "Future"] {
        for path in [vec!["Data", name], vec!["Data", "Surface", name]] {
            let path = path.iter().map(|part| (*part).into()).collect::<Vec<_>>();
            let error = metadata.find(&nodes, 0, &path).unwrap_err();
            assert_eq!(error.code, "E_GRAPH_UNSUPPORTED");
            assert!(error.unsupported);
        }
    }
    assert_eq!(
        metadata
            .find(
                &nodes,
                0,
                &["Data".into(), "Surface".into(), "Private".into()]
            )
            .unwrap_err()
            .code,
        "E_VISIBILITY"
    );
}

#[test]
fn absent_known_projected_name_remains_absent_in_pending_universe() {
    let (nodes, mut metadata) = projected();
    metadata.views[1].member_lookup_status = "pending";
    metadata.views[2].member_lookup_status = "pending";
    metadata.lookups[9].outcome = "absent";
    metadata.lookups[9].candidates.clear();
    metadata.validate(&nodes).unwrap();
    assert_eq!(
        metadata
            .find(
                &nodes,
                0,
                &["Data".into(), "Surface".into(), "Private".into()]
            )
            .unwrap_err()
            .code,
        "E_MEMBER"
    );
}

#[test]
fn partition_rows_status_and_public_success_are_strict() {
    for corruption in 0..5 {
        let (nodes, mut metadata) = projected();
        match corruption {
            0 => {
                metadata.views[2].projection_members.pop();
            }
            1 => {
                metadata.worlds.get_mut(&0).unwrap().lookups.pop();
            }
            2 => {
                metadata.views[2].projection_members[0]
                    .public_sources
                    .clear();
            }
            3 => {
                metadata.views[2].projection_of = Some(2);
            }
            4 => {
                metadata.views[2].member_lookup_status = "pending";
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
fn rowless_resource_key_is_selectable_without_resource_fields() {
    let (mut nodes, mut metadata) = baseline();
    nodes.extend([
        node(
            "R",
            Kind::Target,
            View::CheckedResource {
                row_type: None,
                fields: vec![],
                identity_paths: None,
                constraints: vec![],
                target_name: None,
            },
        ),
        node("RDefinition", Kind::Target, View::Base),
        node("key", Kind::Field, View::Field { declared_type: 4 }),
        node("key", Kind::Field, View::Field { declared_type: 4 }),
    ]);
    metadata.owners.extend([Some(0), None, Some(8), None]);
    metadata
        .declaration_views
        .extend([Some(1), None, Some(1), None]);
    metadata.reference_links = vec![ReferenceLinks::default(); nodes.len()];
    metadata.reference_links[11] = ReferenceLinks {
        semantic_reference: None,
        referent: Some(10),
        role_owner: Some(8),
    };
    metadata.views[0].members.push(8);
    metadata.views.push(ComponentView {
        member_lookup_status: "complete",
        projection_of: None,
        projection_members: vec![],
        role: "definition",
        component: None,
        facade: 8,
        definition: 9,
        bindings: vec![],
        members: vec![10],
        edges: vec![],
        lexical_scopes: vec![],
    });
    let View::World { declarations } = &mut nodes[0].view else {
        unreachable!();
    };
    declarations.push(8);
    let mut key = found(0, 1, "member", "key", 11, None);
    key.selected_source = Some(10);
    metadata
        .lookups
        .extend([found(0, 0, "initial", "R", 8, Some(1)), key]);
    metadata.worlds.get_mut(&0).unwrap().lookups.extend(4..6);
    metadata.validate(&nodes).unwrap();
    metadata.validate_reference_links(&nodes).unwrap();
    metadata.validate_contextual_fields(&nodes).unwrap();
    assert_eq!(metadata.selectable_fields(&nodes, 8), vec![10]);
    assert_eq!(
        metadata
            .find(&nodes, 0, &["R".into(), "key".into()])
            .unwrap(),
        Some(11)
    );
    metadata.reference_links[11] = ReferenceLinks::default();
    assert!(metadata.validate_contextual_fields(&nodes).is_err());
}

#[test]
fn checked_projection_can_exclude_an_underlying_pending_remainder() {
    let (nodes, mut metadata) = projected();
    metadata.views[1].member_lookup_status = "pending";
    metadata.validate(&nodes).unwrap();
    assert_eq!(
        metadata
            .find(&nodes, 0, &["Data".into(), "Future".into()])
            .unwrap_err()
            .code,
        "E_GRAPH_UNSUPPORTED"
    );
    assert_eq!(
        metadata
            .find(
                &nodes,
                0,
                &["Data".into(), "Surface".into(), "Future".into()]
            )
            .unwrap_err()
            .code,
        "E_MEMBER"
    );
    assert_eq!(
        metadata
            .find(
                &nodes,
                0,
                &["Data".into(), "Surface".into(), "Private".into()]
            )
            .unwrap_err()
            .code,
        "E_VISIBILITY"
    );
}
