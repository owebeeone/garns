//! Diagnostics on concrete applications must retain both the written
//! arguments and the independent failures within a fixed signature.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn diagnostics(sources: &[(&str, &str)]) -> Vec<Value> {
    let parser = Parser::embedded().unwrap();
    let files = sources
        .iter()
        .map(|&(name, src)| (name.to_owned(), src.to_owned()))
        .collect::<Vec<_>>();
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let check = |strict| {
        docs.check(strict, 128).unwrap()["diagnostics"]
            .as_array()
            .unwrap()
            .clone()
    };
    let result = check(false);
    assert_eq!(check(true), result);
    result
}
fn codes(text: &str) -> Vec<String> {
    diagnostics(&[("main.garns", text)])
        .iter()
        .map(|d| d["code"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn concrete_argument_wins_over_forwarding_formal() {
    let mut files = vec![
        (
            "contract.garns",
            "export module Shape {public type Key=Text}",
        ),
        ("source.garns", "export module Source {}"),
        (
            "import.garns",
            r#"import "source.garns" as raw select {export Source as Input}"#,
        ),
        (
            "receiver.garns",
            r#"import "contract.garns" as schema select {Shape}
             export module Check[module Data:Shape.Surface] {}"#,
        ),
        (
            "bridge.garns",
            r#"import "receiver.garns" as c select {Check}
             export module Bridge[module Payload] {
create Check[Payload] as inner}"#,
        ),
    ];
    assert!(diagnostics(&files).is_empty());
    files.push((
        "main.garns",
        r#"import "import.garns" as upstream select {Input}
import "bridge.garns" as b select {Bridge}
create Bridge[Input] as one
create Bridge[Input] as two"#,
    ));
    let errors = diagnostics(&files);
    assert_eq!(errors.len(), 2, "{errors:?}");
    for (i, d) in errors.iter().enumerate() {
        assert_eq!(d["code"], "E_CONSTRAINT");
        assert_eq!(d["file"], "main.garns");
        assert_eq!(d["line"], 3 + i);
        assert_eq!(d["column"], 15);
        assert!(
            d["message"]
                .as_str()
                .unwrap()
                .contains("required member Key")
        );
        let notes = d["related"].as_array().unwrap();
        for (name, file) in [
            ("Shape", "contract.garns"),
            ("Key", "contract.garns"),
            ("Source", "source.garns"),
            ("Data", "receiver.garns"),
            ("argument Bridge.Payload", "main.garns"),
            ("argument Check.Data", "bridge.garns"),
        ] {
            assert!(
                notes
                    .iter()
                    .any(|note| note["declaration"] == name && note["file"] == file),
                "{notes:?}"
            );
        }
        assert!(
            notes
                .iter()
                .any(|note| note["declaration"] == "argument Check.Data" && note["column"] == 14)
        );
    }
    files[1].1 = "export module Source {public type Key=Text}";
    assert!(diagnostics(&files).is_empty());
}

#[test]
fn structural_member_needs_an_unapplied_family() {
    let prefix = "module Make[type T] {} module Concrete {} create Concrete as componentA
        module Contract[public module Maker[type T]] {}
        module Consumer[module M:Contract.Surface] {}";
    let mut errors=codes(&format!("{prefix}
        module Holder[public component Maker] {{}} create Holder[componentA] as holder create Consumer[holder] as useA"));
    errors.sort();
    assert_eq!(errors, ["E_CONSTRAINT", "E_FAMILY_ARGUMENT_KIND"]);
    assert!(codes(&format!("{prefix}
        module Holder[public module Maker[type A]] {{}} create Holder[Make] as holder create Consumer[holder] as useA")).is_empty());
}

fn probe(expr: &str) -> String {
    format!(
        "module Provider {{}} module Box[type T] {{}} alias Via[type T] = Box[T];
        module F[module M] {{}} specialize[module M] module F[M] requires supports({expr}) {{}}
        create F[Provider] as selected"
    )
}
#[test]
fn arity_does_not_suppress_independent_operands() {
    for receiver in ["Box", "list", "Via"] {
        assert_eq!(
            codes(&probe(&format!("{receiver}[M.unknown,AbsentType]"))),
            ["E_ARITY", "E_NAME"]
        );
        assert_eq!(
            codes(&probe(&format!("{receiver}[M,M]"))),
            ["E_ARITY", "E_ARGUMENT_KIND"]
        );
        assert_eq!(codes(&probe(&format!("{receiver}[Text,M]"))), ["E_ARITY"]);
        assert!(codes(&probe(&format!("{receiver}[M.unknown]"))).is_empty());
    }
}
#[test]
fn independent_argument_kinds_keep_both_sites() {
    let source = probe("object[M,1]");
    let errors = diagnostics(&[("main.garns", &source)]);
    assert_eq!(errors.len(), 2, "{errors:?}");
    let first = source.lines().nth(1).unwrap().find("[M,1]").unwrap() + 2;
    for (i, error) in errors.iter().enumerate() {
        assert_eq!(error["code"], "E_ARGUMENT_KIND");
        assert_eq!(error["column"], first + i * 2);
    }
    assert_eq!(codes(&probe("object[Text,1]")), ["E_ARGUMENT_KIND"]);
}
