use garns_resolver::application_report::check_documents;
use garns_syntax::Parser;
use serde_json::Value;
fn check(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "synthetic.garns".into(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid synthetic source: {source}"))
            .0,
    )];
    check_documents(&parser, &documents, 128)
}
#[test]
fn typed_parameters_and_predicate_calls() {
    let result =
        check("module App {predicate equal(x:Integer) = x == 1 predicate ok() = equal(2)}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert_eq!(result["complete"], true);
}
#[test]
fn runtime_names_and_argument_types_fail_explicitly() {
    for (source, code) in [
        (
            "module App {predicate bad(x:Integer) = absentName == x}",
            "E_NAME",
        ),
        ("module App {predicate bad(x:Missing) = true}", "E_NAME"),
    ] {
        let result = check(source);
        assert_eq!(result["complete"], false, "{result}");
        assert!(
            result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == code),
            "{result}"
        );
    }
}
#[test]
fn operation_returns_and_recursive_inference_are_bounded() {
    let result = check("module App {operation identity(x:Integer) {returns {x}}}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    let recursive = check("module App {derived loop = loop()}");
    assert_eq!(recursive["complete"], false);
    assert!(
        recursive["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_RECURSIVE_INFERENCE"),
        "{recursive}"
    );
}
#[test]
fn expression_operators_and_unsupported_contexts() {
    let result = check("module App {predicate bad(x:Integer) = x + \"text\" == 1}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    let unsupported = check("module App {derived xs = (1,2)}");
    assert_eq!(unsupported["complete"], false);
}
#[test]
fn lexical_component_capture_uses_selected_type_binding() {
    let result = check("module App {type Count = Integer predicate same(x:Count) = x == 1}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
}

#[test]
fn named_arguments_defaults_and_query_show() {
    let result = check(
        "module App {predicate eq(x:Integer,y:Integer default 1) = x == y predicate good() = eq(y=2,x=1) predicate defaulted() = eq(1) query current(x:Integer) {show x}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
}

#[test]
fn predicate_recursion_uses_explicit_boolean_contract() {
    let result = check("module App {predicate again(x:Integer) = x == 0 or again(x - 1)}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
}
#[test]
fn module_is_not_a_runtime_parameter_type() {
    let result = check("module Kind {} module App {predicate bad(x:Kind) = true}");
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_SCHEMA_TYPE"),
        "{result}"
    );
}

#[test]
fn ordinary_call_admission_matches_reference_oracle() {
    // Python Resolver accepts this source: ordinary-call assignability is not
    // part of its admitted checks (semantics.call_arguments supports_probe=false).
    let result =
        check("module App {predicate eq(x:Integer) = x == 1 predicate admitted() = eq(\"wrong\")}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
}

#[test]
fn intrinsic_call_uses_declared_frontend_result_contract() {
    let result = check("module App {predicate nonempty(x:Text) = length(x) > 0}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
}

#[test]
fn runtime_member_cannot_escape_into_enclosing_scope() {
    let result = check(
        "module App {record Row {id:Integer} derived outer = 1 predicate bad(row:Row) = row.outer == 1}",
    );
    assert_eq!(result["complete"], false);
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_MEMBER"),
        "{result}"
    );
}

#[test]
fn selected_callable_signature_captures_enclosing_template_binding() {
    let parser = Parser::embedded().unwrap();
    let source = "module Box[type T] {predicate same(x:T) = x == x} world App {create Box[Integer] as box} create App as app build mainBuild {world app}";
    let documents = vec![(
        "synthetic.garns".into(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid synthetic source"))
            .0,
    )];
    let result = garns_resolver::application_report::analyze_documents(
        &parser,
        &documents,
        "synthetic.garns",
        128,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
}

#[test]
fn signature_throws_names_are_checked() {
    let result =
        check("module App {signature Hooks {function encode(x:Integer):Text throws Missing}}");
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{result}"
    );
}

#[test]
fn optional_stored_field_preserves_ordinary_runtime_admission() {
    let result = check(
        "module App {record Row {id:Integer optional} predicate bad(row:Row) = row.id + 1 == 2}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
}

#[test]
fn generic_runtime_signatures_preserve_actual_abstract_schema_terms() {
    for source in [
        "module Box[type T] {predicate same(x:T) = x == x predicate positive(x:T) = x > 0}",
        "module Box[value N:Integer] {predicate inLimit(x:Integer) = x <= N}",
        "module Box[value N:Integer] {intent B:Text requires length($) <= N}",
    ] {
        let result = check(source);
        assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
        assert_eq!(result["complete"], true, "{result}");
    }
}

#[test]
fn unknown_dependent_runtime_member_records_actual_obligation() {
    let result = check("module Box[module C] {predicate valid() = C.Valid}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert_eq!(result["passed"], true);
    assert_eq!(result["complete"], false);
    assert!(
        result["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["parameter"] == "C" && o["member"] == "Valid"),
        "{result}"
    );
}

#[test]
fn pending_callee_keeps_authored_member_and_checks_arguments() {
    let result = check("module Box[module C] {predicate valid() = C.Check(1)}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert!(
        result["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["parameter"] == "C" && o["member"] == "Check"),
        "{result}"
    );
    let bad = check("module Box[module C] {predicate valid() = C.Check(Missing)}");
    assert!(
        bad["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{bad}"
    );
}

#[test]
fn ordinary_runtime_admission_matches_boolean_operator_and_default_oracles() {
    for source in [
        "module Box[type T] {predicate p(x:T)=not x predicate q(x:T)=x}",
        "module App {predicate p(x:Integer)=not x predicate q(x:Integer default \"text\")=x}",
        "module App {derived mixed = [1,\"text\"]}",
    ] {
        let result = check(source);
        assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
        assert_eq!(result["complete"], true, "{result}");
    }
}
#[test]
fn no_value_operation_is_successful_but_not_a_value() {
    let empty = check("module App {operation noop(x:Integer) {}}");
    assert_eq!(empty["diagnostics"], serde_json::json!([]), "{empty}");
    assert_eq!(empty["complete"], true);
    let used = check("module App {operation noop() {} derived bad=noop()}");
    assert!(
        used["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_CALL_VALUE"),
        "{used}"
    );
}

#[test]
fn every_expression_binds_typed_local_without_execution() {
    let valid = check("module A {intent B:Integer requires every x in [1] {$ > x}}");
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid}");
    let outside = check("module A {predicate p()=every x in [1] {true} predicate q()=x == 1}");
    assert!(
        outside["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{outside}"
    );
    let invalid = check("module A {predicate p()=every x in [1] {Missing == x}}");
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{invalid}"
    );
}

#[test]
fn required_context_method_receiver_is_the_authored_slot() {
    let result = check(
        "module App {signature Hooks {function allowed(x:Integer):Boolean} requires context first:Hooks requires context second:Hooks predicate p()=first.allowed(1) and second.allowed(2)}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert_eq!(result["complete"], true, "{result}");
}

#[test]
fn generic_iteration_keeps_actual_element_type_formal() {
    let result =
        check("module Box[type T] {predicate p(values:list[T])=every x in values {x == x}}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert_eq!(result["complete"], true, "{result}");
}

#[test]
fn runtime_null_is_a_real_value_and_no_value_body_remains_distinct() {
    let result =
        check("module App {derived none = null predicate p()=null == null operation noop() {}}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert_eq!(result["complete"], true, "{result}");
    let constant = check("module App {alias unsupported = null}");
    assert!(
        constant["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_CONSTANT_UNSUPPORTED"),
        "{constant}"
    );
}

#[test]
fn validation_input_outside_refinement_keeps_reference_diagnostic() {
    let result = check("module A {predicate P(value:Text)=length($)>0}");
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_VALIDATION_INPUT"),
        "{result}"
    );
}

#[test]
fn runtime_null_schema_positions_preserve_type_purpose_boundary() {
    for source in [
        "module M {predicate p(x:null)=x == null}",
        "module M {type Empty=null record R{x:Empty} predicate p(x:optional[null])=x == null}",
    ] {
        let result = check(source);
        assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
        assert_eq!(result["complete"], true, "{result}");
    }
    let argument = check("module M[type T] {} create M[null] as m");
    assert!(
        argument["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_ARGUMENT_KIND"),
        "{argument}"
    );
}

#[test]
fn unresolved_value_in_refinement_keeps_validation_input_guidance() {
    let result = check("module A {intent B:Text requires length(value)>0}");
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"
                && d["message"]
                    .as_str()
                    .unwrap()
                    .contains("use $ for the validation input")),
        "{result}"
    );
}

#[test]
fn runtime_parameter_defaults_use_prior_scope_without_new_duplicate_restriction() {
    let self_default = check("module A {predicate p(x:Integer default x)=true}");
    assert!(
        self_default["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{self_default}"
    );
    for source in [
        "module A {predicate p(x:Integer,y:Integer default x)=true}",
        "module A {predicate p(x:Integer,x:Text)=true}",
    ] {
        let result = check(source);
        assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    }
}

#[test]
fn repeated_invalid_callable_preserves_first_cause_and_valid_sibling_work() {
    let result = check(
        "module App {derived bad=Missing predicate first()=bad()==1 predicate second()=bad()==2 predicate healthy(x:Text)=true}",
    );
    let diagnostics = result["diagnostics"].as_array().unwrap();
    assert!(
        diagnostics
            .iter()
            .any(|d| d["code"] == "E_NAME" && d["message"].as_str().unwrap().contains("Missing")),
        "{result}"
    );
    assert!(
        !diagnostics.iter().any(|d| d["code"] == "E_RETURN_CONTRACT"),
        "{result}"
    );
    assert!(
        result["native_resolution_events"]
            .as_array()
            .unwrap()
            .iter()
            .any(|event| event["selection"]["name"] == "Text"),
        "{result}"
    );
}

#[test]
fn expected_enum_context_resolves_real_variants_in_parameters_calls_and_comparisons() {
    let valid = check(
        "module M {enum Color {Red,Blue} predicate isRed(c:Color default Red)=c == Red predicate use()=isRed(Blue)}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid}");
    assert_eq!(valid["complete"], true, "{valid}");
    let invalid =
        check("module M {enum Color {Red,Blue} predicate p(c:Color default Missing)=true}");
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{invalid}"
    );
    assert!(
        !invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_MEMBER"),
        "{invalid}"
    );
}

#[test]
fn required_runtime_values_supply_declared_types_without_constant_evaluation() {
    let valid = check(
        "module A {requires value value:Integer intent B:Integer requires $>value predicate p()=value>0}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid}");
    assert_eq!(valid["complete"], true, "{valid}");
    let invalid = check("module A {requires value supplied:Missing predicate p()=true}");
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|diagnostic| diagnostic["code"] == "E_NAME"),
        "{invalid}"
    );
}
