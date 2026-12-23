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
fn open_member_and_default_obligations_still_block_publication() {
    let parser = Parser::embedded().unwrap();
    for body in [
        "record R[module M] {x:optional[M.Extra]}",
        "record R[type T] {x:optional[T] default null}",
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
