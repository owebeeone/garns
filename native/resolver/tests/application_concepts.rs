//! Compile-time conditions use retained condition producers, never runtime rules.
use garns_resolver::application_report::check_documents;
use garns_syntax::Parser;
use serde_json::Value;
fn check(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "concepts.garns".into(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid synthetic source: {source}"))
            .0,
    )];
    check_documents(&parser, &documents, 128)
}
#[test]
fn definitions_preserve_boolean_schedule_and_do_not_create_applications() {
    for source in [
        "module M {concept No=evaluate(false) and evaluate(Missing)}",
        "module M[type T] {concept No=evaluate(false) and evaluate(Missing)}",
        "module M {concept Maybe[type T]=supports(T.Future)}",
        "module M[value N:Integer] {concept Maybe=evaluate(N>0)}",
    ] {
        let report = check(source);
        assert_eq!(report["diagnostics"], serde_json::json!([]), "{report}");
        assert_eq!(report["complete"], true, "{report}");
        assert_eq!(
            report["template_applications"],
            serde_json::json!([]),
            "{report}"
        );
    }
}
#[test]
fn dependent_condition_validates_required_siblings() {
    let report = check("module M[value N:Integer] {concept C=evaluate(N>0) and evaluate(Missing)}");
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{report}"
    );
}
#[test]
fn source_condition_modes_and_boolean_result_remain_authoritative() {
    for (source, code) in [
        ("module M {concept Bad=true}", "E_CONSTANT_INVALID_VALUE"),
        (
            "module M {concept Bad=evaluate(1)}",
            "E_CONSTANT_OPERAND_TYPE",
        ),
    ] {
        let report = check(source);
        assert!(
            report["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == code),
            "{report}"
        );
    }
}
#[test]
fn supports_missing_member_preserves_actual_substitution_policy() {
    let report = check(
        "module M {record Row{id:Integer} concept Has[type T]=supports(T.Future) alias Missing=Has[Row]}",
    );
    assert_eq!(report["diagnostics"], serde_json::json!([]), "{report}");
    assert_eq!(report["complete"], true, "{report}");
    let closed = check("module M {record Row{id:Integer} concept Missing=supports(Row.Future)}");
    assert!(
        closed["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_MEMBER"),
        "{closed}"
    );
}

#[test]
fn nested_repeated_concept_actuals_use_existing_binder() {
    let report = check(
        "module Box[value N:Integer]{} world App {concept C[module M]=evaluate(true) predicate p()=C[Box[1]] and C[Box[1]]} create App as app build mainBuild {world app}",
    );
    assert_eq!(report["diagnostics"], serde_json::json!([]), "{report}");
    assert_eq!(report["complete"], true, "{report}");
}

#[test]
fn own_and_captured_equal_actuals_keep_existing_binding_contract() {
    let report = check(
        "world App[value Captured:Integer] {concept C[value Own:Integer=Captured]=evaluate(Own==Captured) predicate p()=C[Captured] and C} create App[1] as app build mainBuild {world app}",
    );
    assert_eq!(report["diagnostics"], serde_json::json!([]), "{report}");
    assert_eq!(report["complete"], true, "{report}");
}
