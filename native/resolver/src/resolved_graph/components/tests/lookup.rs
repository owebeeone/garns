use super::*;
#[test]
    fn missing_empty_extra_and_duplicate_lookup_tables_fail() {
        for corruption in 0..4 {
            let (nodes, mut metadata) = baseline();
            match corruption {
                0 => {
                    metadata.worlds.get_mut(&0).unwrap().lookups.remove(0);
                }
                1 => metadata.worlds.get_mut(&0).unwrap().lookups.clear(),
                2 => {
                    metadata
                        .lookups
                        .push(found(0, 0, "initial", "extra", 2, None));
                    metadata.worlds.get_mut(&0).unwrap().lookups.push(4);
                }
                3 => metadata.worlds.get_mut(&0).unwrap().lookups.push(0),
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
    fn reentering_primary_namespace_uses_member_mode_not_lexical_fallback() {
        let (nodes, mut metadata) = baseline();
        metadata.views[0].edges.push(0);
        metadata.edges.push(ComponentEdge {
            source_view: 0,
            target_view: 0,
            role: "shared_base",
            alias: Some("self".into()),
            visibility: "public",
            origin: None,
            binding_formal: None,
        });
        metadata.lookups.extend([
            found(0, 0, "initial", "self", 0, Some(0)),
            found(0, 0, "member", "self", 0, Some(0)),
            found(0, 0, "member", "Row", 2, None),
            found(0, 0, "member", "check", 5, None),
        ]);
        metadata.worlds.get_mut(&0).unwrap().lookups.extend(4..8);
        metadata.validate(&nodes).unwrap();
        assert_eq!(
            metadata
                .find(&nodes, 0, &["self".into(), "Row".into(), "id".into()])
                .unwrap(),
            Some(3)
        );
        assert_eq!(
            metadata
                .find(&nodes, 0, &["self".into(), "helper".into()])
                .unwrap_err()
                .code,
            "E_MEMBER"
        );
    }

    #[test]
    fn recursive_field_suffix_exposes_richer_namespace_completely() {
        let (mut nodes, mut metadata) = baseline();
        nodes.push(node("RowDefinition", Kind::Record, View::Base));
        metadata.owners.push(None);
        metadata.declaration_views.push(None);
        metadata.declaration_views[2] = Some(1);
        metadata.declaration_views[3] = Some(1);
        nodes[3].view = View::Field { declared_type: 2 };
        metadata.views.push(ComponentView {
                member_lookup_status: "complete",
                projection_of: None,
                projection_members: vec![],
            role: "definition",
            component: None,
            facade: 2,
            definition: 8,
            bindings: vec![],
            members: vec![3],
            edges: vec![],
            lexical_scopes: vec![],
        });
        metadata.lookups[0].continuation_view = Some(1);
        metadata.lookups.push(found(0, 1, "member", "id", 3, None));
        metadata.worlds.get_mut(&0).unwrap().lookups.push(4);
        metadata.validate(&nodes).unwrap();
        assert_eq!(
            metadata
                .find(
                    &nodes,
                    0,
                    &["Row".into(), "id".into(), "id".into(), "id".into()]
                )
                .unwrap(),
            Some(3)
        );
        metadata.worlds.get_mut(&0).unwrap().lookups.pop();
        assert!(metadata.validate(&nodes).is_err());
    }

    #[test]
    fn contextual_negative_and_unavailable_outcomes_stop_traversal() {
        for (outcome, reason, code, unsupported) in [
            ("inaccessible", None, "E_VISIBILITY", false),
            ("ambiguous", None, "E_AMBIGUOUS", false),
            ("unavailable", Some("pending"), "E_GRAPH_PENDING", true),
            (
                "unavailable",
                Some("unsupported"),
                "E_GRAPH_UNSUPPORTED",
                true,
            ),
        ] {
            let (mut nodes, mut metadata) = baseline();
            if outcome == "ambiguous" {
                nodes.push(node("Row", Kind::Record, View::Type { fields: vec![] }));
                metadata.owners.push(None);
                metadata.declaration_views.push(None);
                metadata.views[0].lexical_scopes[0].members.push(8);
            }
            metadata.lookups[0] = Lookup {
                root_world: 0,
                context_view: 0,
                mode: "initial",
                name: "Row".into(),
                outcome,
                selected_source: None,
                target: None,
                continuation_view: None,
                candidates: match outcome {
                    "inaccessible" => vec![2],
                    "ambiguous" => vec![2, 8],
                    _ => vec![],
                },
                unavailable_reason: reason,
            };
            metadata.validate(&nodes).unwrap();
            let error = metadata
                .find(&nodes, 0, &["Row".into(), "id".into()])
                .unwrap_err();
            assert_eq!(error.code, code);
            assert_eq!(error.unsupported, unsupported);
        }
    }
    #[test]
    fn scalar_alias_and_formal_destinations_require_exact_constant_relation() {
        let (mut nodes, mut metadata) = baseline();
        nodes.push(node(
            "answer",
            Kind::NameAlias,
            View::ValueAlias { value: 0 },
        ));
        nodes.push(node("constant", Kind::Value, View::Constant { value: 0 }));
        nodes.push(node("N", Kind::Parameter, View::Base));
        metadata.owners.extend([Some(0), None, Some(1)]);
        metadata.declaration_views.extend([Some(0), None, None]);
        metadata.views[0].members.extend([8, 10]);
        metadata.views[0].bindings.push((10, Target::Value(0)));
        let View::World { declarations } = &mut nodes[0].view else {
            unreachable!();
        };
        declarations.push(8);
        let mut alias = found(0, 0, "initial", "answer", 9, None);
        alias.selected_source = Some(8);
        let mut formal = found(0, 0, "initial", "N", 9, None);
        formal.selected_source = Some(10);
        metadata.lookups.extend([alias, formal]);
        metadata.worlds.get_mut(&0).unwrap().lookups.extend([4, 5]);
        metadata.validate(&nodes).unwrap();
        assert_eq!(
            metadata.find(&nodes, 0, &["answer".into()]).unwrap(),
            Some(9)
        );
        assert_eq!(metadata.find(&nodes, 0, &["N".into()]).unwrap(), Some(9));
        metadata.views[0].bindings[0].1 = Target::Value(1);
        assert!(metadata.validate(&nodes).is_err());
    }
    