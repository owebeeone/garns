//! Declaration errors must surface even without an arithmetic expression.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

#[test]
fn signatures_checked_in_library_and_selected_analysis() {
    let parser = Parser::embedded().unwrap();
    for (declaration, expected) in [
        ("public operator +(A, B): A", None),
        ("public operator -(N, B): A", None),
        ("public operator *(A, B): Integer", Some("E_TYPE")),
        ("public operator +(A, A): B", Some("E_TYPE")),
        (
            "public operator +(A, B): A public operator +(N, B): B",
            Some("E_DUPLICATE"),
        ),
    ] {
        let source = format!(
            "module M {{
                public intent A: Integer requires $ >= 0
                public intent B: Integer
                public alias N = A
                {declaration}
             }}
             world W {{ public create M as units }}
             create W as w build mainBuild {{world w}}"
        );
        let files = [("main.garns".to_owned(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(false, 128).unwrap(),
            docs.check(true, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
        ] {
            let diagnostics = report["diagnostics"].as_array().unwrap();
            if let Some(code) = expected {
                assert!(
                    diagnostics.iter().any(|d| d["code"] == code),
                    "{declaration}: {report}"
                );
            } else {
                assert!(diagnostics.is_empty(), "{declaration}: {report}");
                assert_eq!(report["passed"], true);
            }
        }
    }
}
