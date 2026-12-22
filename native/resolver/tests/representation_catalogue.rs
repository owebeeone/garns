//! Catalogue backend labels are static paths. Mappings require further checks.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

#[test]
fn catalogue_admits_only_empty_backends_with_static_labels() {
    let parser = Parser::embedded().unwrap();
    for (body, error) in [
        ("", None),
        ("backend Local {}", None),
        ("backend Local {} backend Remote.Db {}", None),
        ("backend Local[Text] {}", Some("E_STATIC_PATH")),
        (
            "backend Local {} backend Remote {default representation for Text=Missing}",
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
        ),
        (
            "backend Local {layout Text=Missing()}",
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
        ),
    ] {
        let files = [(
            "main.garns".into(),
            format!("representation_catalogue C {{ {body} }}"),
        )];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let report = docs.check(true, 128).unwrap();
        let diagnostics = report["diagnostics"].as_array().unwrap();
        assert_eq!(report["passed"], error.is_none(), "{body}: {diagnostics:?}");
        assert_eq!(
            diagnostics.len(),
            usize::from(error.is_some()),
            "{body}: {diagnostics:?}"
        );
        if let Some(code) = error {
            assert_eq!(diagnostics[0]["code"], code, "{body}");
        }
    }
}
