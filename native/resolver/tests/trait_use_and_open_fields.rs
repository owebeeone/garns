//! Reachable field declarations are checked in their owner's frame.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;

fn documents<'a>(parser: &'a Parser, members: &str) -> ApplicationDocuments<'a> {
    let text = format!("world App {{ {members} }} create App as app build mainBuild {{world app}}");
    ApplicationDocuments::parse(parser, &[("main".into(), text)]).unwrap()
}

fn checked(docs: &ApplicationDocuments<'_>) -> [ResolvedGraph; 2] {
    for report in [
        docs.check(true, 128).unwrap(),
        docs.analyze("main", 128).unwrap(),
    ] {
        assert_eq!(report["passed"], true, "{}", report["diagnostics"]);
        assert_eq!(
            report["complete"], true,
            "{}",
            report["dependent_obligations"]
        );
    }
    let live = docs.checked_graph("main", 128).unwrap();
    let wire = live.to_json().unwrap();
    let restored = ResolvedGraph::from_json(&wire).unwrap();
    assert_eq!(wire, restored.to_json().unwrap());
    [live, restored]
}

#[test]
fn resource_use_and_trait_siblings_are_checked() {
    let parser = Parser::embedded().unwrap();
    for member in ["use Text as x", "use Text as x {optional} requires true"] {
        let docs = documents(
            &parser,
            &format!(
                "trait T {{id:Text}} record R {{id:Text}} resource Rows of R {{identity(id) supplied {member}}}"
            ),
        );
        for graph in checked(&docs) {
            let world = graph.worlds().next().unwrap();
            let rows = world.find(&["Rows".into()]).unwrap();
            let fields = rows.resource_fields().unwrap().collect::<Vec<_>>();
            assert_eq!(fields.len(), 1);
            assert_eq!(fields[0].name(), "id");
            let t = world.find(&["T".into()]).unwrap();
            assert_eq!(
                t.fields()
                    .unwrap()
                    .next()
                    .unwrap()
                    .declared_type()
                    .unwrap()
                    .name(),
                "Text"
            );
        }
    }
}

#[test]
fn invalid_inventory_fields_are_hard_errors() {
    let parser = Parser::embedded().unwrap();
    for (member, error) in [
        ("trait T {id:Missing}", "E_NAME"),
        ("trait T[type A] {id:Missing}", "E_NAME"),
        ("trait T {use Missing as id}", "E_NAME"),
        ("trait T {id:Text assigned Missing on insert}", "E_NAME"),
        ("use Text as x {assigned Missing on insert}", "E_NAME"),
        ("trait T {id:42}", "E_TYPE"),
        ("trait T {id:Text default 42}", "E_CONSTANT_OPERAND_TYPE"),
        ("use Missing as x", "E_NAME"),
        ("use 42 as x", "E_TYPE"),
        ("use Text as x requires Missing", "E_NAME"),
        ("use Text as x requires Missing()", "E_NAME"),
        ("use Text as x {default 42}", "E_CONSTANT_OPERAND_TYPE"),
    ] {
        let text = if member.starts_with("trait") {
            format!("{member} record R {{id:Text}} resource Rows of R {{identity(id) supplied}}")
        } else {
            format!("record R {{id:Text}} resource Rows of R {{identity(id) supplied {member}}}")
        };
        let docs = documents(&parser, &text);
        for report in [
            docs.check(true, 128).unwrap(),
            docs.analyze("main", 128).unwrap(),
        ] {
            assert!(
                report["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == error),
                "{member}: {}",
                report["diagnostics"]
            );
        }
        assert!(docs.checked_graph("main", 128).is_err(), "{member}");
    }
}

#[test]
fn retain_open_fields_separately_from_concrete_applications() {
    let parser = Parser::embedded().unwrap();
    for kind in ["optional", "list", "set"] {
        for rows in [
            "",
            "resource Rows of R[Text] {identity(id) supplied} query q(){select {Rows}}",
        ] {
            let docs = documents(
                &parser,
                &format!("record R[type T] {{id:T x:{kind}[T]}} {rows}"),
            );
            for graph in checked(&docs) {
                let world = graph.worlds().next().unwrap();
                let check = |r: garns_resolver::resolved_graph::Declaration, expected: &str| {
                    let mut fields = r.fields().unwrap();
                    let id = fields.next().unwrap().declared_type().unwrap();
                    let x = fields.next().unwrap().declared_type().unwrap();
                    assert_eq!(id.name(), expected);
                    assert_eq!(x.name(), kind);
                    assert_eq!(
                        x.arguments()
                            .next()
                            .unwrap()
                            .declaration()
                            .unwrap()
                            .identity(),
                        id.identity()
                    );
                };
                check(world.find(&["R".into()]).unwrap(), "T");
                if !rows.is_empty() {
                    check(
                        world.find(&["Rows".into()]).unwrap().row_type().unwrap(),
                        "Text",
                    );
                }
            }
        }
    }
}

#[test]
fn open_optional_default_needs_no_payload_conversion() {
    let parser = Parser::embedded().unwrap();
    let docs = documents(&parser, "record R[type T] {x:optional[T] default null}");
    for graph in checked(&docs) {
        let world = graph.worlds().next().unwrap();
        let record = world.find(&["R".into()]).unwrap();
        let field = record.fields().unwrap().next().unwrap();
        let ty = field.declared_type().unwrap();
        assert_eq!(ty.name(), "optional");
        let item = ty.arguments().next().unwrap().declaration().unwrap();
        assert_eq!(item.name(), "T");
    }
}

#[test]
fn open_member_and_default_obligations_still_block_publication() {
    let parser = Parser::embedded().unwrap();
    for body in [
        "record R[module M] {x:optional[M.Extra]}",
        "record R[type T] {x:optional[T] default 1}",
    ] {
        let docs = documents(&parser, body);
        assert_eq!(
            docs.checked_graph("main", 128).unwrap_err().code(),
            "E_INCOMPLETE",
            "{body}"
        );
    }
}

#[test]
fn generic_traits_and_use_fields_retain_their_types() {
    let parser = Parser::embedded().unwrap();
    for (text, expected) in [
        ("trait T[type A] {id:A}", "A"),
        ("trait T {use Text as id}", "Text"),
        ("trait T[type A] {use A as id}", "A"),
    ] {
        let docs = documents(&parser, text);
        for graph in checked(&docs) {
            let world = graph.worlds().next().unwrap();
            let ty = world.find(&["T".into()]).unwrap();
            let field = ty.fields().unwrap().next().unwrap();
            assert_eq!(field.name(), "id");
            assert_eq!(field.declared_type().unwrap().name(), expected);
        }
    }
}

#[test]
fn compound_open_fields_preserve_order_and_formal_identity() {
    let parser = Parser::embedded().unwrap();
    let docs = documents(
        &parser,
        "record R[type T] {id:T x:object[Text,T] y:T|Text z:list[T|Text]} resource Rows of R[Integer] {identity(id) supplied} query q(){select {Rows}}",
    );
    for graph in checked(&docs) {
        let world = graph.worlds().next().unwrap();
        for (row, expected) in [
            (world.find(&["R".into()]).unwrap(), "T"),
            (
                world.find(&["Rows".into()]).unwrap().row_type().unwrap(),
                "Integer",
            ),
        ] {
            let mut fields = row.fields().unwrap().map(|f| f.declared_type().unwrap());
            let id = fields.next().unwrap();
            assert_eq!(id.name(), expected);
            let object = fields.next().unwrap();
            assert_eq!(object.name(), "object");
            let mut args = object.arguments();
            assert_eq!(args.next().unwrap().declaration().unwrap().name(), "Text");
            assert_eq!(
                args.next().unwrap().declaration().unwrap().identity(),
                id.identity()
            );
            let union = fields.next().unwrap();
            let list = fields.next().unwrap();
            assert_eq!(list.name(), "list");
            assert_eq!(
                list.arguments()
                    .next()
                    .unwrap()
                    .declaration()
                    .unwrap()
                    .identity(),
                union.identity()
            );
            let pack = union.arguments().next().unwrap();
            let mut arms = pack.items().unwrap();
            assert_eq!(
                arms.next().unwrap().declaration().unwrap().identity(),
                id.identity()
            );
            assert_eq!(arms.next().unwrap().declaration().unwrap().name(), "Text");
            assert_eq!(arms.len(), 0);
        }
    }
}

#[test]
fn assignment_policies_resolve_in_the_field_scope() {
    let parser = Parser::embedded().unwrap();
    for field in [
        "x:Text assigned EXPR on insert",
        "use Text as x {assigned EXPR on insert}",
    ] {
        for (expr, error) in [
            ("\"ok\"", None),
            ("Missing", Some("E_NAME")),
            ("Missing()", Some("E_NAME")),
            ("clock.unknown()", Some("E_MEMBER")),
            ("clock.next(id)", None),
            ("clock.next((id))", None),
            (r#"clock.next(id ++ "a")"#, None),
            (r#"clock.next(true?"a":"b")"#, None),
            (r#"clock.next(true?clock.next((id)):"b")"#, None),
            (r#"clock.next(id ++ Missing)"#, Some("E_NAME")),
            (r#"clock.next(false?Missing:"b")"#, Some("E_NAME")),
            (r#"clock.next(id ++ 1)"#, Some("E_TYPE")),
            (r#"clock.next(true?"a":2)"#, Some("E_CONSTANT_OPERAND_TYPE")),
        ] {
            let body = format!(
                "signature Clock {{function next(id:Text):Text}} requires context clock:Clock record R {{id:Text {}}}",
                field.replace("EXPR", expr)
            );
            let docs = documents(&parser, &body);
            if let Some(error) = error {
                for report in [
                    docs.check(true, 128).unwrap(),
                    docs.analyze("main", 128).unwrap(),
                ] {
                    assert!(
                        report["diagnostics"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .any(|d| d["code"] == error),
                        "{body}: {}",
                        report["diagnostics"]
                    );
                }
                assert!(docs.checked_graph("main", 128).is_err());
            } else {
                checked(&docs);
            }
        }
    }
}

fn invalid(docs: &ApplicationDocuments<'_>, source: &str, code: &str) {
    for report in [
        docs.check(true, 128).unwrap(),
        docs.analyze("main", 128).unwrap(),
    ] {
        assert!(
            report["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == code),
            "{source}: {}",
            report["diagnostics"]
        );
    }
    assert_eq!(
        docs.checked_graph("main", 128).unwrap_err().code(),
        code,
        "{source}"
    );
}

#[test]
fn relationship_blocks_check_each_policy_in_the_owner_frame() {
    let parser = Parser::embedded().unwrap();
    for modifier in ["assigned Missing on insert", "default Missing"] {
        for (header, field, extension) in [
            ("", "identity parent:identity[Rows]", ""),
            ("", "", "identity parent:Rows"),
            ("trait A", "identity parent:Rows", ""),
        ] {
            let row = if header.is_empty() {
                "record R"
            } else {
                header
            };
            let extra = if header.is_empty() {
                ""
            } else {
                "record R {id:Text}"
            };
            let block = format!("{{{modifier}}}");
            let policy = |member: &str| {
                if member.is_empty() {
                    String::new()
                } else {
                    format!("{member} {block}")
                }
            };
            let source = format!(
                "{row} {{id:Text {}}} {extra} resource Rows of R {{identity(id) supplied {}}}",
                policy(field),
                policy(extension)
            );
            invalid(&documents(&parser, &source), &source, "E_NAME");
        }
    }
}

#[test]
fn guarded_traits_check_guards_and_independent_member_declarations() {
    let parser = Parser::embedded().unwrap();
    for (members, code) in [
        ("id:T", None),
        ("id:Text derived x:Text=id", None),
        ("identity parent:Rows", None),
        ("id:Text derived x:Text=Missing", Some("E_MEMBER")),
        ("identity parent:Missing", Some("E_NAME")),
        ("id:Text rule: 1", Some("E_COLLECTION_TYPE")),
    ] {
        let source = format!(
            "trait A[type T] requires evaluate(true) {{{members}}} record R {{id:Text}} resource Rows of R {{identity(id) supplied}}"
        );
        let docs = documents(&parser, &source);
        if let Some(code) = code {
            invalid(&docs, &source, code);
        } else {
            checked(&docs);
        }
    }
    let source = "trait A[type T] requires evaluate(Missing) {id:T}";
    invalid(&documents(&parser, source), source, "E_NAME");
}

#[test]
fn each_field_form_checks_runtime_inputs_both_branches_and_all_set_items() {
    let parser = Parser::embedded().unwrap();
    for (ty, policy, error) in [
        ("Text", r#"assigned id ++ "x" on insert"#, None),
        (
            "Text",
            r#"assigned id ++ Missing on insert"#,
            Some("E_NAME"),
        ),
        ("Text", "assigned id ++ 3 on insert", Some("E_TYPE")),
        ("Text", r#"default true?"a":"b""#, None),
        ("Text", r#"default false?"a":"b""#, None),
        ("Text", r#"default true?"a":Missing"#, Some("E_NAME")),
        (
            "Text",
            r#"default false?1:"b""#,
            Some("E_CONSTANT_OPERAND_TYPE"),
        ),
        ("Text", r#"default 1?"a":"b""#, Some("E_TYPE")),
        ("Integer", "assigned true?1:2 on insert", None),
        (
            "Integer",
            "assigned false?Missing:2 on insert",
            Some("E_NAME"),
        ),
        ("set[Text]", r#"default {"a","b"}"#, None),
        (
            "set[Text]",
            r#"default {"a",1}"#,
            Some("E_CONSTANT_OPERAND_TYPE"),
        ),
        ("set[Text]", r#"default {"a",Missing}"#, Some("E_NAME")),
    ] {
        let field = format!("x:{ty} {policy}");
        let usage = format!("use {ty} as x {{{policy}}}");
        for body in [
            format!("record R {{id:Text {field}}}"),
            format!("record R {{id:Text {usage}}}"),
            format!("trait A {{id:Text {field}}}"),
            format!("trait A {{id:Text {usage}}}"),
            format!("record R {{id:Text}} resource Rows of R {{identity(id) supplied {usage}}}"),
        ] {
            let docs = documents(&parser, &body);
            if let Some(code) = error {
                invalid(&docs, &body, code);
            } else {
                checked(&docs);
            }
        }
    }
}

#[test]
fn field_callbacks_contribute_selected_edges_in_the_declaring_frame() {
    let parser = Parser::embedded().unwrap();
    for (field, calls) in [
        (r#"x:Text default clock.next("a")"#, 1),
        (r#"x:Text assigned clock.next("a") on insert"#, 1),
        (r#"x:Text default true?clock.next("a"):"x""#, 1),
        (r#"x:Text assigned clock.next(id) ++ "x" on insert"#, 1),
        ("x:Text default clock.next(id)", 1),
        ("x:Text assigned clock.next(id) on insert", 1),
        ("x:list[Text] assigned [clock.next(id),id] on insert", 1),
        // Coverage records a single edge per origin and target.
        ("x:Text default clock.next(clock.next(id))", 1),
    ] {
        let body = format!(
            "signature Clock {{function next(id:Text):Text}} requires context clock:Clock record R {{id:Text {field}}} resource Rows of R {{identity(id) supplied unique(id)}} query q(){{select {{Rows}}}}"
        );
        let docs = documents(&parser, &body);
        checked(&docs);
        let report = docs.analyze("main", 128).unwrap();
        assert_eq!(report["exit_code"], 0, "{field}: {}", report["diagnostics"]);
        let edges = report["reference_edges"].as_array().unwrap();
        for (name, count) in [("Rows", 1), ("next", calls)] {
            assert_eq!(
                edges.iter().filter(|e| e["target"]["name"] == name).count(),
                count,
                "{field}: {edges:?}"
            );
        }
    }
}

#[test]
fn runtime_list_items_use_the_element_type() {
    let parser = Parser::embedded().unwrap();
    for (field, error) in [
        ("x:list[Text] assigned [id] on insert", None),
        ("x:list[list[Text]] default [[id]]", None),
        ("x:list[Text] default [id, Missing]", Some("E_NAME")),
        (
            "x:list[Text] assigned [id,1] on insert",
            Some("E_CONSTANT_OPERAND_TYPE"),
        ),
        (
            "x:list[Text] assigned [id,Missing] on insert",
            Some("E_NAME"),
        ),
    ] {
        let body = format!(
            "record R {{id:Text {field}}} resource Rows of R {{identity(id) supplied unique(id)}} query q(){{select {{Rows}}}}"
        );
        let docs = documents(&parser, &body);
        if let Some(code) = error {
            invalid(&docs, &body, code);
        } else {
            checked(&docs);
        }
    }
}
