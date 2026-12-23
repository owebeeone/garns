//! Empty recipe/profile bodies and field-only trait specializations.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;
use serde_json::Value;
use std::collections::HashSet;

const KINDS: [&str; 4] = ["recipe read", "recipe mutate", "profile", "trait"];

fn documents<'a>(parser: &'a Parser, body: &str) -> ApplicationDocuments<'a> {
    let source = format!(
        "module Host {{public {body}}} world App {{public create Host as a public create Host as b}} create App as app build mainBuild {{world app}}"
    );
    ApplicationDocuments::parse(parser, &[("main".into(), source)]).unwrap()
}

fn reports(docs: &ApplicationDocuments<'_>) -> [Value; 2] {
    [
        docs.check(true, 128).unwrap(),
        docs.analyze("main", 128).unwrap(),
    ]
}

fn invalid(parser: &Parser, body: &str, code: &str) {
    let docs = documents(parser, body);
    for report in reports(&docs) {
        let errors = report["diagnostics"].as_array().unwrap();
        assert!(
            errors.iter().any(|d| d["code"] == code),
            "{body}: {errors:?}"
        );
        assert!(!errors.iter().any(|d| d["code"] == "E_INTERNAL"));
    }
    assert!(docs.checked_graph("main", 128).is_err(), "{body}");
}

#[test]
fn definitions_keep_library_obligations_and_selected_uses_enforce_guards() {
    let parser = Parser::embedded().unwrap();
    for kind in KINDS {
        let source = format!("{kind} F[type T,value N:Integer=1] requires evaluate(N>0) {{}}");
        for suffix in ["", "public alias Chosen=F[Text];"] {
            let docs = documents(&parser, &format!("{source} {suffix}"));
            let [library, selected] = reports(&docs);
            assert_eq!(
                library["exit_code"], 3,
                "{source}: {}",
                library["diagnostics"]
            );
            assert!(
                library["dependent_obligations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|o| o["role"] == "guard")
            );
            assert_eq!(
                selected["exit_code"],
                if kind == "trait" { 3 } else { 0 },
                "{source}: {} {}",
                selected["diagnostics"],
                selected["dependent_obligations"]
            );
        }
        invalid(
            &parser,
            &format!("{source} public alias Chosen=F[Text,0];"),
            "E_TEMPLATE_REQUIREMENT",
        );
        invalid(
            &parser,
            &format!("{kind} F[type T] requires evaluate(Missing) {{}}"),
            "E_NAME",
        );
        invalid(
            &parser,
            &format!("{kind} F[type T,value N:Integer=Missing] {{}}"),
            "E_NAME",
        );
    }
}

#[test]
fn selected_inventory_keeps_an_open_trait_guard_pending() {
    let parser = Parser::embedded().unwrap();
    let docs = documents(
        &parser,
        "trait F[value N:Integer] requires evaluate(N>0) {}",
    );
    for report in reports(&docs) {
        assert_eq!(report["exit_code"], 3);
        assert!(
            report["dependent_obligations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["role"] == "guard" && o["parameter"] == "N")
        );
    }
    assert_eq!(
        docs.checked_graph("main", 128).unwrap_err().code(),
        "E_INCOMPLETE"
    );
}

#[test]
fn only_bare_specialization_fields_are_admitted() {
    let parser = Parser::embedded().unwrap();
    for suffix in [
        "",
        "optional",
        "key",
        "immutable",
        "key optional",
        "key optional immutable",
    ] {
        let body = format!(
            "trait F[type T] {{}}\nspecialize trait F[Text] {{item:Text {suffix}}} public alias Chosen=F[Text];"
        );
        if suffix.is_empty() {
            for report in reports(&documents(&parser, &body)) {
                assert_eq!(report["exit_code"], 0, "{report}");
                assert!(
                    report["template_applications"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|app| app["family"]["name"] == "F" && app["selected"]["line"] == 2)
                );
            }
        } else {
            invalid(&parser, &body, "E_NATIVE_REPORT_UNSUPPORTED");
        }
    }
}

#[test]
fn aliases_select_by_guard_in_each_owner_independent_of_order() {
    let parser = Parser::embedded().unwrap();
    for kind in KINDS {
        let primary = if kind == "trait" { "{item:T}" } else { "{}" };
        let specialized = if kind == "trait" {
            "{item:Integer}"
        } else {
            "{}"
        };
        let positive = format!(
            "specialize[type U,value K:Integer] {kind} F[U,K] requires evaluate(K>0) {specialized}"
        );
        let negative = format!(
            "specialize[type V,value L:Integer] {kind} F[V,L] requires evaluate(L<0) {specialized}"
        );
        for (first, second) in [(&positive, &negative), (&negative, &positive)] {
            let body = format!(
                "{kind} F[type T,value N:Integer] {primary}\n{first}\n{second}\npublic alias Chosen=F[Text,1]; public alias Again=F[Text,1];"
            );
            let docs = documents(&parser, &body);
            let expected = if first == &positive { 2 } else { 3 };
            for report in reports(&docs) {
                assert_eq!(report["passed"], true, "{body}: {}", report["diagnostics"]);
                let mut results = HashSet::new();
                for app in report["template_applications"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|a| a["family"]["name"] == "F")
                {
                    assert_eq!(app["selected"]["line"], expected, "{body}: {app}");
                    if report["mode"] == "analysis" {
                        results.insert(app["result"]["reference_id"].as_str().unwrap());
                    }
                }
                if report["mode"] == "analysis" {
                    assert_eq!(
                        report["exit_code"], 0,
                        "{body}: {}",
                        report["dependent_obligations"]
                    );
                    assert_eq!(results.len(), 2, "{body}");
                }
            }
        }
    }
}

#[test]
fn specialization_fields_and_unchecked_clauses_fail_closed() {
    let parser = Parser::embedded().unwrap();
    invalid(
        &parser,
        "recipe read F[type T] {} specialize recipe mutate F[Text] {} public alias Chosen=F[Text];",
        "E_NATIVE_REPORT_UNSUPPORTED",
    );
    for (kind, bad, code) in [
        ("trait", "item:Missing", "E_NAME"),
        ("trait", "item:42", "E_TYPE"),
        ("trait", "item:Text default 42", "E_CONSTANT_OPERAND_TYPE"),
        (
            "trait",
            "item:Text deletion Missing",
            "E_NATIVE_REPORT_UNSUPPORTED",
        ),
        ("recipe read", "returns {1}", "E_NATIVE_REPORT_UNSUPPORTED"),
        ("recipe mutate", "effects {}", "E_NATIVE_REPORT_UNSUPPORTED"),
        ("profile", "rule {false}", "E_NATIVE_REPORT_UNSUPPORTED"),
    ] {
        invalid(
            &parser,
            &format!(
                "{kind} F[type T] {{}} specialize {kind} F[Text] {{{bad}}} public alias Chosen=F[Text];"
            ),
            code,
        );
    }
}

#[test]
fn full_candidate_can_bypass_only_the_primary_local_guard() {
    let parser = Parser::embedded().unwrap();
    for kind in KINDS {
        for min in [0, 1] {
            let body = format!(
                "{kind} F[type T,value N:Integer] requires all evaluate(N>={min}) requires evaluate(N>0) {{}}\nspecialize {kind} F[Text,0] {{}} public alias Chosen=F[Text,0];"
            );
            if min == 1 {
                invalid(&parser, &body, "E_TEMPLATE_REQUIREMENT");
                continue;
            }
            for report in reports(&documents(&parser, &body)) {
                assert_eq!(report["passed"], true, "{body}: {}", report["diagnostics"]);
                assert!(
                    report["template_applications"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|app| app["family"]["name"] == "F" && app["selected"]["line"] == 2)
                );
            }
        }
    }
}

#[test]
fn checked_selection_does_not_publish_an_empty_trait_in_place_of_its_fields() {
    let parser = Parser::embedded().unwrap();
    let source = "trait F[type T] {item:T} specialize trait F[Text] {item:Integer} specialize[type U] trait F[list[U]] {item:U}";
    let unused = documents(&parser, source);
    let graph = unused.checked_graph("main", 128).unwrap();
    let imported = ResolvedGraph::from_json(&graph.to_json().unwrap()).unwrap();
    for view in [graph, imported] {
        let world = view.worlds().next().unwrap();
        for owner in ["a", "b"] {
            let family = world.find(&[owner.into(), "F".into()]).unwrap();
            let field = family.fields().unwrap().next().unwrap();
            assert_eq!(field.name(), "item");
            assert_eq!(field.declared_type().unwrap().name(), "T");
        }
    }
    for actual in ["Text", "Integer", "list[Text]"] {
        let docs = documents(
            &parser,
            &format!("{source} public alias Chosen=F[{actual}];"),
        );
        assert_eq!(docs.analyze("main", 128).unwrap()["exit_code"], 0);
        assert_eq!(
            docs.checked_graph("main", 128).unwrap_err().code(),
            "E_GRAPH_UNSUPPORTED"
        );
    }
}
