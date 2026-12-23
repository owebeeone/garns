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
