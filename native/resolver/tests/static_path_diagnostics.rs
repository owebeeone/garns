use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn check(source: &str, offending: &str, expected: &[&str]) {
    let parser = Parser::embedded().unwrap();
    let files = [("main".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = docs.check(false, 128).unwrap();
    let diagnostics = report["diagnostics"].as_array().unwrap();
    let codes: Vec<_> = diagnostics
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, expected, "{source}: {diagnostics:?}");
    if !offending.is_empty() {
        let prefix = source.split_once(offending).unwrap().0;
        let line = prefix.matches('\n').count() + 1;
        let column = prefix.rsplit('\n').next().unwrap().len() + 1;
        assert!(
            diagnostics.iter().any(|d| d["code"] == "E_STATIC_PATH"
                && d["line"] == line
                && d["column"] == column),
            "{diagnostics:?}"
        );
    }
}

#[test]
fn static_alias_and_owner_paths_stop_before_semantic_resolution() {
    for path in ["A()", "A[0]", "A[Integer]"] {
        check(
            &format!("module A[type T]{{}}\nalias {path} as B"),
            path,
            &["E_STATIC_PATH"],
        );
    }
    check(
        "module A{} module B{shared inherit A()}",
        "A()",
        &["E_STATIC_PATH"],
    );
    check(
        "world App{} create App as app build mainBuild{world app()}",
        "app()",
        &["E_STATIC_PATH"],
    );
    check(
        "module P{} module F[module M]{} specialize[module M] module F[M]{alias M() as Invalid} create F[P] as selected",
        "M()",
        &["E_STATIC_PATH"],
    );
}

#[test]
fn malformed_field_and_key_paths_do_not_imply_unknown_members() {
    for label in ["x()", "x[0]", "x[Integer]"] {
        check(
            &format!(
                "module M {{\nrecord R{{x:Integer}}\noperation P(){{effects{{new R{{{label} =1}}}}}}}}"
            ),
            label,
            &["E_STATIC_PATH"],
        );
    }
    check(
        "module M{record R{x:Integer} resource Rows of R{identity(x()) supplied}}",
        "x()",
        &["E_STATIC_PATH"],
    );
    check(
        "module M{record R{x:Integer} source S of R{key(x[0])}}",
        "x[0]",
        &["E_STATIC_PATH", "E_COLLECTION_KEY"],
    );
}

#[test]
fn depends_retains_the_root_contract_and_checks_legal_siblings() {
    for path in ["S[Integer]", "S[0]"] {
        let source = format!(
            "module M{{record R{{x:Integer}} source S of R{{key(x)}} query Read(){{depends{{{path}}} select{{S}}}}}}"
        );
        check(&source, path, &["E_DEPENDS_ROOT", "E_STATIC_PATH"]);
        check(
            &source.replace(path, &format!("{path}; Missing")),
            path,
            &["E_DEPENDS_ROOT", "E_STATIC_PATH", "E_NAME"],
        );
    }
    check(
        "module M{record R{x:Integer} source S of R{key(x)} query Read(){depends{S} select{S}}}",
        "",
        &[],
    );
}

#[test]
fn legal_application_and_other_fields_still_report_their_own_errors() {
    check(
        "module A[type T]{} alias A[0] as B alias Applied=A[0];",
        "A[0]",
        &["E_STATIC_PATH", "E_ARGUMENT_KIND"],
    );
    check(
        "module M{record R{x:Integer} resource Rows of R{identity(x(),absent) supplied}}",
        "x()",
        &["E_STATIC_PATH", "E_MEMBER"],
    );
    check(
        "module M{record R{x:Integer} operation P(){effects{new R{x() =1,absent=1}}}}",
        "x()",
        &["E_STATIC_PATH", "E_MEMBER"],
    );
    check("module A{} alias A as B create B as selected", "", &[]);
}

#[test]
fn independent_declaration_errors_and_dotted_paths() {
    check(
        "module A{} module B{shared inherit A() public type X=Missing}",
        "A()",
        &["E_STATIC_PATH", "E_NAME"],
    );
    check(
        "world App{} create App as app build mainBuild{world app()} module B{public type X=Missing}",
        "app()",
        &["E_STATIC_PATH", "E_NAME"],
    );
    check(
        "module M{record Address{x:Integer} record R{address:Address} operation P(){effects{new R{address.x=1}}}}",
        "",
        &[],
    );
    check(
        "module A{} create A as app deployment mainDeployment{binding app[0] with read}",
        "app[0]",
        &["E_STATIC_PATH", "E_CONFIGURATION_KIND"],
    );
}

#[test]
fn forwarding_cannot_reactivate_an_invalid_static_alias() {
    check(
        "module A[type T]{} alias A[0] as B create B as b",
        "A[0]",
        &["E_STATIC_PATH"],
    );
    check(
        "module A[type T]{} module M{shared inherit A[0] as Alias public type X=Alias.Key}",
        "A[0]",
        &["E_STATIC_PATH"],
    );
}
