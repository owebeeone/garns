use super::*;
#[test]
    fn inventory_excludes_lexical_helpers_and_runtime_parameters() {
        let (nodes, metadata) = baseline();
        metadata.validate(&nodes).unwrap();
        assert_eq!(metadata.inventory(&nodes, 0).unwrap(), vec![2, 3, 5]);
        assert_eq!(
            metadata
                .find(&nodes, 0, &["Row".into(), "id".into()])
                .unwrap(),
            Some(3)
        );
        assert_eq!(
            metadata.find(&nodes, 0, &["helper".into()]).unwrap(),
            Some(7)
        );
        assert_eq!(
            metadata
                .find(&nodes, 0, &["missing".into()])
                .unwrap_err()
                .code,
            "E_NAME"
        );
        assert_eq!(
            metadata
                .find(&nodes, 0, &["Row".into(), "id".into(), "missing".into()])
                .unwrap_err()
                .code,
            "E_MEMBER"
        );
    }

    #[test]
    fn every_inventory_omission_extra_duplicate_and_permutation_fails() {
        for corruption in 0..7 {
            let (mut nodes, metadata) = baseline();
            let View::World { declarations } = &mut nodes[0].view else {
                unreachable!();
            };
            match corruption {
                0..=2 => {
                    declarations.remove(corruption);
                }
                3 => declarations.clear(),
                4 => declarations.push(7),
                5 => declarations.push(2),
                6 => declarations.swap(0, 1),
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
    fn shared_provider_keeps_one_owner_and_identity_in_two_worlds() {
        let (mut nodes, mut metadata) = baseline();
        nodes.push(node(
            "Other",
            Kind::World,
            View::World {
                declarations: vec![2, 3, 5],
            },
        ));
        nodes.push(node("OtherDefinition", Kind::World, View::Base));
        metadata.owners.extend([None, None]);
        metadata.declaration_views.extend([Some(1), None]);
        metadata.views.push(ComponentView {
                member_lookup_status: "complete",
                projection_of: None,
                projection_members: vec![],
            role: "created_primary",
            component: Some(8),
            facade: 8,
            definition: 9,
            bindings: vec![],
            members: vec![],
            edges: vec![0],
            lexical_scopes: vec![],
        });
        metadata.edges.push(ComponentEdge {
            source_view: 1,
            target_view: 0,
            role: "shared_base",
            alias: None,
            visibility: "public",
            origin: None,
            binding_formal: None,
        });
        metadata.lookups.extend([
            found(8, 1, "initial", "Row", 2, None),
            found(8, 1, "initial", "check", 5, None),
        ]);
        metadata.worlds.insert(
            8,
            WorldMetadata {
                primary_view: 1,
                lookups: vec![4, 5],
            },
        );
        metadata.validate(&nodes).unwrap();
        assert_eq!(
            metadata.inventory(&nodes, 0).unwrap(),
            metadata.inventory(&nodes, 1).unwrap()
        );
        assert_eq!(
            metadata
                .find(&nodes, 8, &["Row".into(), "id".into()])
                .unwrap(),
            Some(3)
        );
        assert_eq!(metadata.owners[2], Some(0));
    }

    #[test]
    fn runtime_locals_are_typed_binders_not_template_formals_or_inventory_members() {
        let (mut nodes, mut metadata) = baseline();
        nodes[6].kind = Kind::Local;
        nodes.push(node("row", Kind::Local, View::Field { declared_type: 2 }));
        metadata.owners.push(Some(5));
        metadata.declaration_views.push(Some(0));
        metadata.validate(&nodes).unwrap();
        assert_eq!(metadata.inventory(&nodes, 0).unwrap(), vec![2, 3, 5]);
        metadata.views[0].bindings.push((8, Target::Declaration(2)));
        assert!(metadata.validate(&nodes).is_err());
    }
    