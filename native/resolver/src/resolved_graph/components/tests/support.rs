
    use super::*;

    fn node(name: &str, kind: Kind, view: View) -> Node {
        Node {
            name: name.into(),
            kind,
            path: vec![name.into()],
            origin: Some(Origin {
                file: "synthetic.garns".into(),
                line: 1,
                column: 1,
                end_line: Some(1),
                end_column: Some(2),
            }),
            view,
            context: Context::default(),
        }
    }
    fn found(
        world: usize,
        view: usize,
        mode: &'static str,
        name: &str,
        target: usize,
        continuation: Option<usize>,
    ) -> Lookup {
        Lookup {
            root_world: world,
            context_view: view,
            mode,
            name: name.into(),
            outcome: "found",
            selected_source: Some(target),
            target: Some(target),
            continuation_view: continuation,
            candidates: vec![],
            unavailable_reason: None,
        }
    }
    fn baseline() -> (Vec<Node>, Metadata) {
        let nodes = vec![
            node(
                "App",
                Kind::World,
                View::World {
                    declarations: vec![2, 3, 5],
                },
            ),
            node("AppDefinition", Kind::World, View::Base),
            node("Row", Kind::Record, View::Type { fields: vec![3] }),
            node("id", Kind::Field, View::Field { declared_type: 4 }),
            node("Integer", Kind::BuiltinType, View::Type { fields: vec![] }),
            node(
                "check",
                Kind::Host,
                View::Callable {
                    parameters: vec![6],
                    body: None,
                    implementation_kind: "external",
                },
            ),
            node("x", Kind::Parameter, View::Field { declared_type: 4 }),
            node(
                "helper",
                Kind::Host,
                View::Callable {
                    parameters: vec![],
                    body: None,
                    implementation_kind: "external",
                },
            ),
        ];
        let metadata = Metadata {
            owners: vec![None, None, Some(0), Some(2), None, Some(0), Some(5), None],
            declaration_views: vec![
                Some(0),
                None,
                Some(0),
                Some(0),
                None,
                Some(0),
                Some(0),
                None,
            ],
            views: vec![ComponentView {
                member_lookup_status: "complete",
                projection_of: None,
                projection_members: vec![],
                role: "created_primary",
                component: Some(0),
                facade: 0,
                definition: 1,
                bindings: vec![],
                members: vec![2, 5],
                edges: vec![],
                lexical_scopes: vec![LexicalScope {
                    members: vec![4, 7],
                    bindings: vec![],
                }],
            }],
            lookups: vec![
                found(0, 0, "initial", "Row", 2, None),
                found(0, 0, "initial", "check", 5, None),
                found(0, 0, "initial", "Integer", 4, None),
                found(0, 0, "initial", "helper", 7, None),
            ],
            worlds: BTreeMap::from([(
                0,
                WorldMetadata {
                    primary_view: 0,
                    lookups: vec![0, 1, 2, 3],
                },
            )]),
            ..Metadata::default()
        };
        (nodes, metadata)
    }

    