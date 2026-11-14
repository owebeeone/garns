use super::*;
#[test]
    fn unused_alias_only_cycles_are_malformed_but_field_type_cycles_are_valid() {
        let (mut nodes, mut metadata) = baseline();
        nodes.push(node("a", Kind::NameAlias, View::Alias { target: 9 }));
        nodes.push(node("b", Kind::NameAlias, View::Alias { target: 8 }));
        metadata.owners.extend([None, None]);
        metadata.declaration_views.extend([None, None]);
        assert!(metadata.validate(&nodes).is_err());
        nodes[9].view = View::Alias { target: 2 };
        nodes[3].view = View::Field { declared_type: 2 };
        metadata.validate(&nodes).unwrap();
    }
    #[test]
    fn callable_body_cannot_borrow_another_callables_runtime_binder() {
        let (mut nodes, mut metadata) = baseline();
        nodes[6].kind = Kind::Local;
        nodes.push(node(
            "other",
            Kind::Host,
            View::Callable {
                parameters: vec![],
                body: Some(0),
                implementation_kind: "garns",
            },
        ));
        metadata.owners.push(None);
        metadata.declaration_views.push(None);
        let expressions = vec![ExpressionNode {
            identity_owner: None,
            syntax: 0,
            children: vec![],
            result_type: Some(4),
            details: ExpressionDetails::Name(6),
        }];
        metadata.validate(&nodes).unwrap();
        assert!(
            metadata
                .validate_expression_locals(&nodes, &expressions)
                .is_err()
        );
        nodes[8].view = View::Callable {
            parameters: vec![],
            body: None,
            implementation_kind: "external",
        };
        nodes[5].view = View::Callable {
            parameters: vec![6],
            body: Some(0),
            implementation_kind: "garns",
        };
        metadata
            .validate_expression_locals(&nodes, &expressions)
            .unwrap();
    }
