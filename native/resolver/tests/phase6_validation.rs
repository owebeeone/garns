use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn verify(body: &str, code: Option<&str>) {
    verify_modes(body, code, code, i64::from(code.is_some()));
}

fn verify_modes(body: &str, library: Option<&str>, selected: Option<&str>, strict_exit: i64) {
    let parser = Parser::embedded().unwrap();
    let source = format!("world W {{{body}}} create W as w build mainBuild {{world w}}");
    let files = [("a".into(), source)];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for (report, code, exit) in [
        (docs.check(true, 128).unwrap(), library, strict_exit),
        (
            docs.analyze("a", 128).unwrap(),
            selected,
            i64::from(selected.is_some()),
        ),
    ] {
        assert_eq!(report["exit_code"], exit, "{body}: {report}");
        let codes = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["code"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            codes,
            code.into_iter().collect::<Vec<_>>(),
            "{body}: {report}"
        );
    }
}

#[test]
fn exact_signature_fields() {
    for (actual, optional) in [
        ("value:Text", false),
        ("use Text as value {optional}", true),
        ("value:optional Text", true),
        ("value:Maybe", true),
    ] {
        for (required, wants_optional) in [("Text", false), ("optional[Text]", true)] {
            verify(
                &format!(
                    "type Maybe=optional[Text] signature Shape {{value:{required}}} record R conforms Shape {{{actual}}}"
                ),
                (optional != wants_optional).then_some("E_CONFORMANCE"),
            );
        }
    }
}

#[test]
fn unchanged_type_binding() {
    verify("type T[type U]=T[U]", Some("E_ALIAS_CYCLE"));
    verify("type T[type U,type V]=T[U,V]", Some("E_ALIAS_CYCLE"));
    // Existing open bindings stay incomplete until instantiated.
    for body in [
        "type T[type U]=T[list[U]]",
        "type T[type U]=list[T[U]]",
        "type T[type U,type V]=T[V,U]",
    ] {
        verify_modes(body, None, None, 3);
    }
    verify("type T[type U]=Text|list[T[U]]", None);
}

#[test]
fn live_questions() {
    for (kind, query, ok) in [
        ("question", "union {S bounded 2; S}", false),
        ("question", "union {S bounded 2; S bounded 3}", false),
        ("question", "S", false),
        ("question", "S bounded 0", false),
        ("question", "S bounded 1.5", false),
        ("question", "S as s bounded 1.5", false),
        ("question", "from S as s show id=s.id", false),
        ("question", "from S as s show id=s.id bounded 1.5", false),
        ("question", "S where true bounded 1.5", false),
        ("question", "S where true bounded 1", true),
        ("question", "from S as s show id=s.id bounded 5", true),
        ("question", "first_of {S bounded 1; S bounded 2}", false),
        ("question", "first_of {S bounded 1; S}", false),
        ("question", "S bounded 1", true),
        ("query", "S", true),
    ] {
        verify(
            &format!(
                "record R {{id:Text}} source S of R {{key(id)}} {kind} read() {{select {{{query}}}}}"
            ),
            (!ok).then_some("E_COLLECTION_LIVE_BOUND"),
        );
    }
}

#[test]
fn body_contract() {
    verify(
        "signature S {x:Text} record R {conforms S x:optional Text}",
        Some("E_CONFORMANCE"),
    );
    verify(
        "signature S {x:optional Text} record R {conforms S x:optional Text}",
        None,
    );
}

#[test]
fn bound_record_contract() {
    verify(
        "signature S {x:Text} record R[type T] conforms S {x:T} record Use {v:R[optional Text]}",
        Some("E_CONFORMANCE"),
    );
    verify(
        "signature S {x:Text} record R[type T] conforms S {x:T} record Use {v:R[Text]}",
        None,
    );
}

#[test]
fn trait_family_is_not_a_signature() {
    verify(
        "value Pair[type T] {value:T} intent TextPair=Pair[Text] trait Wrapped[intent S:Pair] {use S as pair} record Good conforms Wrapped[TextPair] {}",
        None,
    );
}

#[test]
fn live_view() {
    for (query, ok) in [
        ("first_of {V bounded 1; V bounded 2}", false),
        ("V", false),
        ("V where true bounded 1.5", false),
        ("V bounded 5", true),
    ] {
        verify(
            &format!(
                "record R {{id:Text}} source S of R {{key(id)}} view V of R {{key(id) select {{from S as s show id=s.id}}}} question read() {{select {{{query}}}}}"
            ),
            (!ok).then_some("E_COLLECTION_LIVE_BOUND"),
        );
    }
}

#[test]
fn structural_controls() {
    verify(
        "signature S {x:list[optional Text]} record R conforms S {x:list[optional Text]}",
        None,
    );
    for field in ["y:Text", "x:Integer", "x:optional[list[optional Text]]"] {
        verify(
            &format!("signature S {{x:list[optional Text]}} record R conforms S {{{field}}}"),
            Some("E_CONFORMANCE"),
        );
    }
    verify_modes(
        "signature S {function f():Text} record R {conforms S}",
        None,
        Some("E_NATIVE_REPORT_UNSUPPORTED"),
        0,
    );
}

#[test]
fn resources_are_not_live_sources() {
    verify(
        "record R {id:Text} resource Rows of R {identity(id) supplied} question read() {select {from Rows as s show id=s.id bounded 1.5}}",
        Some("E_NATIVE_REPORT_UNSUPPORTED"),
    );
    verify(
        "record R {id:Text} source S of R {key(id)} query read() {select {S where true bounded 1.5}}",
        Some("E_NATIVE_REPORT_UNSUPPORTED"),
    );
    verify(
        "record R {id:Text} resource Rows of R {identity(id) supplied} question read() {select {Rows}}",
        None,
    );
}

#[test]
fn forwarded_type_packs() {
    verify("type T[...U]=T[U...]", Some("E_ALIAS_CYCLE"));
    verify("type T[type X,...U]=T[X,U...]", Some("E_ALIAS_CYCLE"));
    verify_modes("type T[...U]=T[list[U]...]", None, None, 3);
    verify_modes("type T[type X,...U]=T[list[X],U...]", None, None, 3);
}

#[test]
fn shadowed_question_source() {
    for (selection, other) in [
        ("S", ""),
        ("(S)", ""),
        ("((S))", "query lookup() {select {S}}"),
        ("S bounded 3", "query lookup() {select {S}}"),
    ] {
        let parser = Parser::embedded().unwrap();
        let source = format!(
            "world W {{record R {{id:Text}} source S of R {{key(id)}} question read(S:Text) {{select {{{selection}}}}} {other}}} create W as w build mainBuild {{world w}}"
        );
        let files = [("a".into(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(true, 128).unwrap(),
            docs.analyze("a", 128).unwrap(),
        ] {
            assert_eq!(
                report["diagnostics"],
                serde_json::json!([]),
                "{selection}: {report}"
            );
            let read = report["read_dependencies"]
                .as_array()
                .unwrap()
                .iter()
                .find(|entry| entry["read"]["name"] == "read")
                .unwrap();
            assert_eq!(
                read["direct_dependencies"],
                serde_json::json!([]),
                "{selection}: {report}"
            );
            if report["mode"] == "analysis" && other.is_empty() {
                assert_eq!(report["exit_code"], 1);
                assert_eq!(
                    report["reference_groups"][0]["diagnostic"]["code"],
                    "E_REFERENCE_RELATION"
                );
            } else {
                assert_eq!(report["exit_code"], 0, "{selection}: {report}");
            }
        }
    }
    for selection in ["S where true", "from S as s show id=s.id"] {
        verify(
            &format!(
                "record R {{id:Text}} source S of R {{key(id)}} question read(S:Text) {{select {{{selection}}}}}"
            ),
            Some("E_MEMBER"),
        );
    }
}
