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

#[test]
fn primary_and_specialized_guards_preserve_each_name_once() {
    for header in [
        "module F[module M]",
        "module F[module M] {} specialize[module M] module F[M]",
    ] {
        for creation in ["", " create F[Provider] as selected"] {
            let source = format!(
                "module Provider {{}} {header} requires supports(object[Missing,Absent]) {{}}{creation}"
            );
            let errors = diagnostics(&[("main.garns", &source)]);
            assert_eq!(errors.len(), 2, "{source} {errors:?}");
            for (d, name) in errors.iter().zip(["Missing", "Absent"]) {
                assert_eq!(d["code"], "E_NAME");
                assert_eq!(d["column"], source.find(name).unwrap() + 1);
                assert_eq!(d["message"], format!("unresolved name {name}"));
                assert!(!d["related"].as_array().unwrap().is_empty(), "{d}");
            }
        }
    }
}

#[test]
fn nested_groups_do_not_hide_following_siblings() {
    for source in [
        "alias Test=object[object[Missing,Absent],Third];",
        "module F[module M] requires supports(object[object[Missing,Absent],Third]) {}",
        "module F[module M] requires supports(object[Missing,object[Absent,Third]]) {}",
    ] {
        let errors = diagnostics(&[("main.garns", source)]);
        assert_eq!(errors.len(), 3, "{source} {errors:?}");
        for (error, name) in errors.iter().zip(["Missing", "Absent", "Third"]) {
            assert_eq!(error["message"], format!("unresolved name {name}"));
        }
    }
}

#[test]
fn forwarding_trace_follows_unapplied_path_aliases() {
    for alias in ["alias Bridge as F", "alias Bridge as Mid alias Mid as F"] {
        let source = format!(
            "module Shape {{public type Key=Text}} module Source {{}}
            module Check[module Data:Shape.Surface] {{}}
            module Bridge[module Payload] {{create Check[Payload] as inner}}
            {alias}
create F[Source] as one
create F[Source] as two"
        );
        let errors = diagnostics(&[("main.garns", &source)]);
        assert_eq!(errors.len(), 2, "{errors:?}");
        for (i, error) in errors.iter().enumerate() {
            assert_eq!(error["code"], "E_CONSTRAINT");
            assert_eq!(error["line"], 5 + i);
            assert_eq!(error["column"], 10);
            let related = error["related"].as_array().unwrap();
            for name in [
                "Shape",
                "Key",
                "Source",
                "Data",
                "argument Bridge.Payload",
                "argument Check.Data",
            ] {
                assert!(
                    related.iter().any(|n| n["declaration"] == name),
                    "{related:?}"
                );
            }
        }
    }
}

#[test]
fn declaration_consumers_expand_each_argument_once() {
    let parser = Parser::embedded().unwrap();
    for body in [
        "module F[type T=object[Missing,Absent]] {}",
        "module F {public operation f(x:object[Missing,Absent]) {}}",
        "module F {public predicate p(x:object[Missing,Absent])=true}",
        "module F {public record Row {value:object[Missing,Absent]}}",
        "module F {public signature S {function f(x:object[Missing,Absent]):Text}}",
        "module F {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} public query q(x:object[Missing,Absent]) {select {Rows}}}",
    ] {
        for (tail, selected) in [
            ("", false),
            (" create F as f", false),
            (
                " world Test {public create F as f} create Test as app build mainBuild {world app}",
                true,
            ),
        ] {
            for invalid in [true, false] {
                let mut text = format!("{body}{tail}");
                if !invalid {
                    text = text.replace("Missing,Absent", "Text,Integer");
                }
                let docs =
                    ApplicationDocuments::parse(&parser, &[("main.garns".into(), text.clone())])
                        .unwrap();
                let mut reports = vec![
                    docs.check(false, 128).unwrap(),
                    docs.check(true, 128).unwrap(),
                ];
                if selected {
                    reports.push(docs.analyze("main.garns", 128).unwrap());
                }
                for report in reports {
                    let errors = report["diagnostics"].as_array().unwrap();
                    if !invalid {
                        assert_eq!(report["exit_code"], 0, "{text} {report}");
                        continue;
                    }
                    assert_eq!(errors.len(), 2, "{text} {errors:?}");
                    for (error, name) in errors.iter().zip(["Missing", "Absent"]) {
                        assert_eq!(error["code"], "E_NAME");
                        assert_eq!(error["message"], format!("unresolved name {name}"));
                        assert_eq!(error["column"], text.find(name).unwrap() + 1);
                        assert!(
                            !error["related"].as_array().unwrap().is_empty(),
                            "{text} {error}"
                        );
                    }
                }
            }
        }
    }
}
