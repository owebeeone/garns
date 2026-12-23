//! Fixed member patterns can read definition types without creating a component.
mod support;

use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;
use support::{program, resolve};

fn check(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let report = ApplicationDocuments::parse(&parser, &files)
        .unwrap()
        .check(true, 128)
        .unwrap();
    assert_eq!(report["diagnostics"], serde_json::json!([]), "{source}");
    report
}

fn selected(report: &Value, family: &str, line: usize) {
    assert_eq!(report["exit_code"], 0, "{report}");
    let mut found = false;
    for app in report["template_applications"].as_array().unwrap() {
        if app["family"]["name"] == family {
            found = true;
            assert_eq!(app["selected"]["line"], line, "{app}");
        }
    }
    assert!(found, "{report}");
}

#[test]
fn projected_public_formal() {
    for (aliases, head, guard) in [
        ("", "future", ""),
        ("alias Later=future;", "Later", "requires evaluate(true)"),
    ] {
        let source = format!(
            "module Provider[public type Item] {{}} module Choose[type T] {{}}
            {aliases} specialize module Choose[{head}.Item] {guard} {{}}
            create Choose[Text] as chosen create Provider[Text] as future"
        );
        let report = check(&source);
        selected(&report, "Choose", 2);
        selected(
            &check(&source.replace("Choose[Text]", "Choose[Boolean]")),
            "Choose",
            1,
        );
        for warm in [false, true] {
            program(
                &format!(
                    "{source} module Test {{alias A=Choose[Text];alias B=future;alias Plain=Text}}"
                ),
                |s, scope| {
                    resolve(s, scope, "Plain").unwrap();
                    assert_eq!(s.store.instance_count(), 0);
                    if warm {
                        resolve(s, scope, "B").unwrap();
                    }
                    let term = resolve(s, scope, "A").unwrap();
                    assert_eq!(resolve(s, scope, "A").unwrap(), term);
                    assert_eq!(s.store.instance_count(), usize::from(warm));
                    support::assert_scheduler_roots(s);
                },
            );
        }
    }
}

#[test]
fn projected_enclosing_type() {
    for (actual, line) in [("Boolean", 3), ("Integer", 4)] {
        let source = format!(
            "module Outer {{public type Spare=Text create Choose[{actual},Text] as chosen}}
            module Choose[type T,type U] {{}}
            specialize[type X] module Choose[X,root.Spare] {{}}
            specialize module Choose[Integer,Text] {{}}
            create Outer as root"
        );
        selected(&check(&source), "Choose", line);
        let mut lines: Vec<_> = source.lines().collect();
        lines.swap(2, 3);
        selected(&check(&lines.join("\n")), "Choose", 7 - line);
    }
}

#[test]
fn failed_projection_does_not_fall_back() {
    for (declaration, code) in [
        ("private type Item=Text", "E_VISIBILITY"),
        ("public type Other=Text", "E_MEMBER"),
        ("public record Item {id:Text}", "E_SCHEDULER_UNSUPPORTED"),
        (
            "public record R {id:Text} public type Item=list[R]",
            "E_SCHEDULER_UNSUPPORTED",
        ),
    ] {
        let source = format!(
            "module Provider {{{declaration}}} module Choose[type T] {{}}
            specialize module Choose[future.Item] {{}} create Provider as future
            module Test {{alias A=Choose[Text]}}"
        );
        program(&source, |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, code, "{source}");
            assert_eq!(s.store.instance_count(), 0);
        });
    }
}

#[test]
fn nested_captures() {
    let report = check("module B[type T] {type X=T module C {module A {record Row {id:X}} create A as a} create C as c}
        create B[Text] as text create B[Integer] as integer");
    let fields: Vec<_> = report["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["name"] == "id" && v["applied"] == true)
        .map(|field| field["resolved"]["target"]["name"].as_str().unwrap())
        .collect();
    // A declaration is visited under the outer bindings and again when
    // each nested instance is selected. The innermost pair must agree.
    assert!(fields.ends_with(&["Text", "Integer"]), "{fields:?}");
    assert_eq!(report["exit_code"], 3);
    let pending = report["dependent_obligations"].as_array().unwrap();
    assert_eq!(pending.len(), 2);
    assert!(
        pending
            .iter()
            .all(|o| o["role"] == "open creation" && o["parameter"] == "T")
    );
    let paths: Vec<Vec<_>> = report["template_applications"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|app| app["family"]["name"] == "A")
        .map(|app| {
            app["result"]["instance"]
                .as_array()
                .unwrap()
                .iter()
                .map(|site| site.as_str().unwrap().rsplit(':').next().unwrap())
                .collect()
        })
        .collect();
    assert_eq!(paths, [["text", "c", "a"], ["integer", "c", "a"]]);
}

#[test]
fn future_definition_still_checks_its_own_guard() {
    let source = "module Provider[public type Item] requires evaluate(false) {}
        module Choose[type T] {} specialize module Choose[future.Item] {}
        create Provider[Text] as future module Test {alias A=Choose[Text]}";
    program(source, |s, scope| {
        assert_eq!(
            resolve(s, scope, "A").unwrap_err().code,
            "E_TEMPLATE_REQUIREMENT"
        );
        assert_eq!(s.store.instance_count(), 0);
    });
}
