//! Closed specialization patterns, contextual defaults and selected owner inference.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn check(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    ApplicationDocuments::parse(&parser, &[("main.garns".into(), source.to_string())])
        .unwrap()
        .check(true, 128)
        .unwrap()
}

fn rejected(source: &str, code: &str) {
    let report = check(source);
    assert_eq!(report["exit_code"], 1, "{source}: {report}");
    assert_eq!(report["diagnostics"][0]["code"], code, "{source}: {report}");
}

#[test]
fn closed_value_patterns_obey_the_primary_constraint() {
    for (alias, declaration, pattern) in [
        ("\"x\"", "value V:Integer", "Bad"),
        ("[\"x\"]", "value V:list[Integer]", "Bad"),
        ("\"x\"", "type T,value V:T", "Text,1"),
    ] {
        let primary = format!("module F[{declaration}] {{}}");
        let spec = format!("specialize module F[{pattern}] {{}}");
        for defs in [format!("{primary} {spec}"), format!("{spec} {primary}")] {
            rejected(
                &format!("alias Bad={alias}; {defs}"),
                "E_CONSTANT_OPERAND_TYPE",
            );
        }
    }
}

#[test]
fn contextual_defaults_choose_the_right_body() {
    for (default, ty, specialized) in [
        ("[]", "Integer", false),
        ("[]", "list[Integer]", true),
        ("[[],[]]", "Integer", false),
        ("[[],[]]", "list[list[Integer]]", true),
        ("[1]", "Integer", false),
        ("\"x\"", "Integer", false),
        ("\"x\"", "Text", true),
    ] {
        let source = format!(
            "module Choose[type T] {{}} specialize[type T,value W:T={default}] module Choose[list[T]] {{}} export create Choose[list[{ty}]] as x"
        );
        let report = check(&source);
        assert_eq!(
            report["diagnostics"],
            serde_json::json!([]),
            "{source}: {report}"
        );
        let choice = &report["template_applications"][0];
        assert_eq!(choice["family"]["name"], "Choose", "{source}: {report}");
        assert_eq!(
            choice["family"]["id"] != choice["selected"]["id"],
            specialized,
            "{source}: {report}"
        );
    }
}

#[test]
fn sibling_errors_are_not_context_failures() {
    for expression in [
        "[[],1]",
        "[[],1+\"x\"]",
        "[1+\"x\",[]]",
        "[[],[1,\"x\"]]",
        "[[],V+\"x\"]",
    ] {
        let source = format!(
            "alias Choose[type T,value V:Integer] = T; specialize[type T,value V:Integer,value W:T={expression}] alias Choose[list[T],V] = T; module M {{public record Row {{item:Choose[list[Integer],1]}}}} export create M as x"
        );
        rejected(&source, "E_CONSTANT_OPERAND_TYPE");
    }
}

#[test]
fn constructor_projection_deduces_owner_but_replays_member() {
    let prefix = "module Box[type T] {public record Item {value:T} public record Other {value:T}} module F[type T]; specialize[type V] module F[Box[V].Item] {}";
    let report = check(&format!("{prefix} create F[Box[Integer].Item] as good"));
    assert_eq!(report["exit_code"], 0, "{report}");
    let report = check(&format!(
        "{prefix} alias Forward=Box[Integer].Item; create F[Forward] as forwarded"
    ));
    assert_eq!(report["exit_code"], 0, "{report}");
    let report = check(&format!(
        "{prefix} module Uses {{type Forward=Box[Integer].Item create F[Forward] as forwarded}} create Uses as x"
    ));
    assert_eq!(report["exit_code"], 0, "{report}");
    rejected(
        &format!("{prefix} create F[Box[Integer].Other] as bad"),
        "E_NO_SPECIALIZATION",
    );
    rejected(
        "module F[type T]; specialize[type V] module F[V.Item] {}",
        "E_UNBOUND_SPECIALIZATION_PARAMETER",
    );
}

#[test]
fn fixed_operand_type_errors_are_independent_of_captured_values() {
    for pattern in ["V+\"_x\"", "Label[V]"] {
        rejected(
            &format!(
                "alias Label[value V:Integer] = V+\"_x\"; alias Choose[value V:Integer,value W:Integer] = V; specialize[value V:Integer] alias Choose[V,{pattern}] = V; module Consumer[value N:Integer] {{}} export create Consumer[Choose[1,2]] as x"
            ),
            "E_CONSTANT_OPERAND_TYPE",
        );
    }
    for rhs in ["V+\"_x\"", "[V,\"x\"]"] {
        rejected(
            &format!(
                "alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = {rhs}; module M[value N:Integer] {{}} export create M[Choose[1]] as x"
            ),
            "E_CONSTANT_OPERAND_TYPE",
        );
    }
}

#[test]
fn separately_captured_owner_still_checks_the_selected_body() {
    rejected(
        "module M {module Box[type T] {public type Result=T.Missing} public alias Choose[type T,type U] = U; specialize[type T] alias Choose[T,Box[T].Result] = T; public record Row {item:Choose[Integer,Text]}} export create M as x",
        "E_MEMBER",
    );
}

#[test]
fn a_dependent_element_does_not_change_the_outer_constructor() {
    for (ty, default) in [("object[Text,T]", "[]"), ("list[object[Text,T]]", "[[]]")] {
        rejected(
            &format!("module M[type T] {{record R {{x:{ty} default {default}}}}}"),
            "E_CONSTANT_INVALID_VALUE",
        );
    }
    for ty in ["T", "list[T]"] {
        let report = check(&format!(
            "module M[type T] {{record R {{x:{ty} default []}}}}"
        ));
        assert_eq!(report["exit_code"], 3, "{report}");
    }
}
