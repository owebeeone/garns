use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn assert_diagnostics(report: serde_json::Value, expected: Option<&str>, source: &str) {
    let errors = report["diagnostics"].as_array().unwrap();
    let codes = errors
        .iter()
        .map(|e| e["code"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(codes, expected.as_slice(), "{source} {errors:?}");
}

#[test]
fn inline_operation_fields_are_local_and_typed() {
    let parser = Parser::embedded().unwrap();
    for (operation, expected) in [
        ("f(x:{field:Text}) {}", None),
        ("f(x:{field:Text}) {returns {x.field}}", None),
        (
            "f(x:{ok:Boolean}, y:{ok:Text}) {authority {x.ok; y.ok == \"yes\"}}",
            None,
        ),
        ("f(x:{field:Missing}) {}", Some("E_NAME")),
        ("f(x:{field:Text}, x:Integer) {}", Some("E_DUPLICATE")),
        (
            "f(x:{field:Text} default 1) {}",
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
        ),
        ("f(x:{field:42}) {}", Some("E_TYPE")),
        ("f(x:{field:Text field:Boolean}) {}", Some("E_DUPLICATE")),
        ("f(x:{field:Text}) {returns {x.other}}", Some("E_MEMBER")),
        ("f(x:{field:Text}) {authority {x.field}}", Some("E_TYPE")),
        ("f(x:{field:Text}) {authority {x.other}}", Some("E_MEMBER")),
        (
            "f(x:{field:Text}) {returns {x.field.other}}",
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
        ),
        (
            "f(x:{field:Text optional}) {}",
            Some("E_NATIVE_REPORT_UNSUPPORTED"),
        ),
    ] {
        let source = format!("module M {{public operation {operation}}}");
        let files = [("main.garns".into(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let selected = format!(
            "world W {{public operation {operation}}} create W as w build mainBuild {{world w}}"
        );
        let selected_files = [("main.garns".into(), selected)];
        let app = ApplicationDocuments::parse(&parser, &selected_files).unwrap();
        for report in [
            docs.check(false, 128).unwrap(),
            docs.check(true, 128).unwrap(),
            app.analyze("main.garns", 128).unwrap(),
        ] {
            assert_diagnostics(report, expected, operation);
        }
    }
}

#[test]
fn inline_projection_retains_assignment_type() {
    let parser = Parser::embedded().unwrap();
    for (ty, expected) in [("Text", None), ("Boolean", Some("E_TYPE"))] {
        let source = format!(
            "world W {{record R {{label:Text}} keyless resource Rows of R {{}}
            operation add(x:{{field:{ty}}}) {{effects {{new Rows {{label=x.field}}}}}}}}
            create W as w build mainBuild {{world w}}"
        );
        let files = [("main.garns".into(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(true, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
        ] {
            assert_diagnostics(report, expected, ty);
        }
    }
}
