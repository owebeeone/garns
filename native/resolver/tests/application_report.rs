use garns_resolver::application_report::{analyze_documents, check_documents};
use garns_syntax::Parser;
use serde_json::Value;

fn report(source: &str, analysis: bool) -> Value {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "main.garns".to_owned(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid synthetic source: {source}"))
            .0,
    )];
    if analysis {
        analyze_documents(&parser, &documents, "main.garns", 128)
    } else {
        check_documents(&parser, &documents, 128)
    }
}

#[test]
fn check_scalar_record_through_scheduler_and_report_real_resolutions() {
    let result = report("module Data {record Row {id:Integer label:Text}}", false);
    assert_eq!(result["schema"], "garns.frontend.v1");
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    assert_eq!(result["declarations"], 4);
    assert_eq!(result["resolutions"], 2);
    assert_eq!(
        result["native_resolution_events"].as_array().unwrap().len(),
        2
    );
    assert_eq!(
        result["native_route_audit"],
        serde_json::json!({"root":{},"in_task":{}})
    );
}

#[test]
fn unknown_field_type_is_a_semantic_failure() {
    let result = report("module Data {record Row {id:Missing}}", false);
    assert_eq!(result["complete"], false);
    assert_eq!(result["passed"], false);
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME")
    );
    let d = &result["diagnostics"][0];
    for key in ["code", "message", "file", "line", "column", "related"] {
        assert!(d.get(key).is_some(), "missing diagnostic field {key}");
    }
}

#[test]
fn selected_sibling_world_survives_invalid_target() {
    let result = report(
        "module mainBuild {} world App {} create App as app deployment mainDeployment {world app}",
        true,
    );
    assert_eq!(result["analysis_targets"].as_array().unwrap().len(), 2);
    assert!(result["analysis_targets"][0].get("selection").is_none());
    assert_eq!(
        result["analysis_targets"][1]["selection"]["name"],
        "mainDeployment"
    );
    assert_eq!(result["analysis_targets"][1]["worlds"][0]["name"], "App");
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_ANALYZE_TARGET_KIND")
    );
    assert_eq!(result["coverage_complete"], false);
    assert_eq!(result["complete"], false);
}

#[test]
fn selected_analysis_ignores_unused_definitions_and_computes_coverage() {
    let source = "world App {} create App as app build mainBuild {world app} module Unused {record Row {id:Missing}}";
    let result = report(source, true);
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    assert_eq!(
        result["report_capabilities"]["reference_coverage"],
        "native_source_observations"
    );
    assert_eq!(result["coverage_status"], "checked");
    assert_eq!(result["coverage_complete"], true);
}

#[test]
fn abstract_schema_slots_are_complete_but_unknown_members_remain_obligations() {
    let known = report("module Box[type T] {record Row {value:T}}", false);
    assert_eq!(known["diagnostics"], serde_json::json!([]));
    assert_eq!(known["complete"], true);
    assert_eq!(known["dependent_obligations"], serde_json::json!([]));
    let unknown = report("module Box[module C] {record Row {value:C.Future}}", false);
    assert_eq!(unknown["diagnostics"], serde_json::json!([]));
    assert_eq!(unknown["passed"], true);
    assert_eq!(unknown["complete"], false);
    assert_eq!(unknown["dependent_obligations"][0]["parameter"], "C");
    assert_eq!(unknown["dependent_obligations"][0]["member"], "Future");
}

#[test]
fn absent_entry_and_depth_failure_keep_report_contract() {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "main.garns".to_owned(),
        parser
            .parse("world App {}")
            .unwrap_or_else(|_| panic!("invalid synthetic source"))
            .0,
    )];
    let missing = analyze_documents(&parser, &documents, "other.garns", 128);
    assert!(
        missing["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_ANALYZE_ENTRY")
    );
    let depth = check_documents(&parser, &documents, 0);
    assert_eq!(depth["complete"], false);
    assert!(!depth["diagnostics"].as_array().unwrap().is_empty());
}

#[test]
fn bound_selected_bodies_and_stored_application_outcomes_are_reported() {
    let result = report(
        "world App[type T] {record Row {value:T}} build Build[type T] {create App[T] as app world app} create Build[Text] as mainBuild",
        true,
    );
    assert_eq!(result["analysis_targets"][0]["worlds"][0]["name"], "App");
    assert!(
        !result["native_application_records"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        !result["native_selection_decisions"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        !result["native_resolution_events"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    assert_eq!(result["coverage_status"], "checked");
    assert!(
        !result["analysis_targets"][0]["worlds"][0]["bindings"]
            .as_object()
            .unwrap()
            .is_empty()
    );
    for application in result["native_application_records"].as_array().unwrap() {
        assert!(application["source_occurrence"].is_null());
        assert!(application["selected_declaration"]["file"].is_string());
    }
}

#[test]
fn field_defaults_are_checked_through_runtime_expression_facts() {
    let valid = report("module Data {record Row {value:Integer default 1}}", false);
    assert_eq!(valid["diagnostics"], serde_json::json!([]));
    assert_eq!(valid["complete"], true);
    let invalid = report(
        "module Data {record Row {value:Integer default missing}}",
        false,
    );
    assert_eq!(invalid["complete"], false);
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME")
    );
}

#[test]
fn scalar_record_width_does_not_consume_component_or_depth_budgets() {
    let mut source = String::from("module Data {record Wide {");
    for index in 0..1005 {
        source.push_str(&format!("field{index}:Integer "));
    }
    source.push_str("}}");
    let result = report(&source, false);
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    assert_eq!(result["declarations"], 1007);
    assert_eq!(result["resolutions"], 1);
}

#[test]
fn renamer_declarations_are_not_silently_reported_as_checked() {
    let result = report("renamer Names {proposal \"names.garns\"}", false);
    assert_eq!(result["complete"], false);
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_RENAMER_CONTEXT")
    );
}

#[test]
fn selected_world_skips_uncreated_nested_module_definitions() {
    let result = report(
        "world App {module Unused {record Bad {value:Missing}}} create App as app build mainBuild {world app}",
        true,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    assert_eq!(result["coverage_complete"], true);
}

#[test]
fn analysis_ignores_unselected_renamers_like_the_reference() {
    let result = report(
        "world App {} create App as app build mainBuild {world app} renamer Names {proposal \"names.garns\"}",
        true,
    );
    assert_eq!(result["complete"], true);
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["coverage_status"], "checked");
}

#[test]
fn selected_component_formals_check_actual_provider_bodies() {
    let result = report(
        "module Provider {record Bad {value:Missing}} create Provider as provider world App[component C] {} create App[provider] as app build mainBuild {world app}",
        true,
    );
    assert_eq!(result["complete"], false);
    assert_eq!(result["coverage_complete"], false);
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME")
    );
}

#[test]
fn selected_consumer_skips_latent_modules_and_checks_actual_member_bodies() {
    let result = report(
        "module Unused[component C] {public type Item=C.Future} module Invalid {type Value=Missing} world App {} create App as app build mainBuild {world app module Latent[component C] {type Item=C.Future}}",
        true,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    for body in ["record Bad {value:Missing}", "create Broken as unused"] {
        let source = format!(
            "world Broken {{record Bad {{value:Missing}}}} world App {{}} create App as app build mainBuild {{world app {body}}}"
        );
        let result = report(&source, true);
        assert_eq!(result["complete"], false);
        assert!(
            result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_NAME")
        );
    }
}

#[test]
fn extra_healthy_consumer_creation_is_checked_without_becoming_a_world() {
    let result = report(
        "world Helper {record Row {value:Integer}} world App {} create App as app build mainBuild {world app create Helper as helper}",
        true,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    assert_eq!(
        result["analysis_targets"][0]["worlds"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn closed_world_properties_have_no_unchecked_reference_contract() {
    let result = report(
        "world App {durability durable writers governed publication strong} create App as app build mainBuild {world app language python api async contract version 1}",
        true,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    assert_eq!(result["coverage_complete"], true);
}

#[test]
fn record_conformance_reuses_scheduled_structural_admission() {
    let valid = report(
        "module Data {signature Required {id:Integer} record Row conforms Required {id:Integer}}",
        false,
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]));
    assert_eq!(valid["complete"], true);
    let invalid = report(
        "module Data {signature Required {id:Integer} record Row conforms Required {id:Text}}",
        false,
    );
    assert_eq!(invalid["complete"], false);
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_CONFORMANCE")
    );
}

#[test]
fn selected_inherited_and_shared_bodies_are_checked_after_native_validation() {
    let inherited = report(
        "module Base {record Row {id:Integer}} world App inherits Base {} create App as app build mainBuild {world app}",
        true,
    );
    assert_eq!(inherited["diagnostics"], serde_json::json!([]));
    assert_eq!(inherited["complete"], true);
    assert_eq!(inherited["coverage_status"], "checked");
    for alias in ["", " as data"] {
        let source = format!(
            "module Provider {{public record Row {{id:Integer}}}} create Provider as provider world App {{public shared inherit provider{alias}}} create App as app build mainBuild {{world app}}"
        );
        let shared = report(&source, true);
        assert_eq!(
            shared["diagnostics"],
            serde_json::json!([]),
            "{}",
            shared["diagnostics"]
        );
        assert_eq!(shared["complete"], true);
        let invalid = report(&source.replace("id:Integer", "id:Missing"), true);
        assert_eq!(invalid["complete"], false);
        assert!(
            invalid["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_NAME")
        );
    }
}

#[test]
fn inherited_deployment_worlds_and_actual_base_bodies_are_checked() {
    let valid = report(
        "world App {} create App as app deployment Base {world app} deployment mainDeployment extends Base {}",
        true,
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]));
    assert_eq!(valid["complete"], true);
    assert_eq!(
        valid["analysis_targets"][0]["worlds"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let invalid_body = report(
        "world App {} create App as app deployment Base {world app record Bad {value:Missing}} deployment mainDeployment extends Base {}",
        true,
    );
    assert_eq!(invalid_body["complete"], false);
    assert!(
        invalid_body["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME")
    );
    for source in [
        "world App {} create App as app module Base {} deployment mainDeployment extends Base {world app}",
        "world App {} create App as app deployment Base extends mainDeployment {world app} deployment mainDeployment extends Base {}",
    ] {
        let invalid = report(source, true);
        assert_eq!(invalid["complete"], false);
        assert!(!invalid["diagnostics"].as_array().unwrap().is_empty());
    }
}

#[test]
fn selected_header_requirements_require_actual_completed_native_proofs() {
    let valid = report(
        "world App[type T] requires evaluate(true) {record Row {id:T}} create App[Integer] as app build mainBuild {world app}",
        true,
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]));
    assert_eq!(valid["complete"], true);
    let invalid = report(
        "world App[type T] requires evaluate(false) {} create App[Integer] as app build mainBuild {world app}",
        true,
    );
    assert_eq!(invalid["complete"], false);
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"].as_str().unwrap().starts_with("E_")
                && !d["code"].as_str().unwrap().starts_with("E_NATIVE"))
    );
}

#[test]
fn consumer_header_requirements_use_finished_native_application_records() {
    for consumer in [
        "build mainBuild requires evaluate(true) {world app}",
        "build Build[type T] requires evaluate(true) {world app} create Build[Integer] as mainBuild",
    ] {
        let source = format!("world App {{}} create App as app {consumer}");
        let valid = report(&source, true);
        assert_eq!(
            valid["diagnostics"],
            serde_json::json!([]),
            "{}",
            valid["diagnostics"]
        );
        assert_eq!(valid["complete"], true);
        let invalid = report(&source.replace("evaluate(true)", "evaluate(false)"), true);
        assert_eq!(invalid["complete"], false);
        assert!(!invalid["diagnostics"].as_array().unwrap().is_empty());
    }
}

#[test]
fn generic_type_formal_resolves_in_authored_body_without_concrete_bindings() {
    garns_resolver::stack::run(8192,|| {
        use garns_resolver::declarations::Core;
        use garns_resolver::templates::{Session,Term};
        let parser=Parser::embedded().unwrap();
        let documents=vec![("main.garns".to_owned(),parser.parse("module Box[type T] {record Row {id:T optionalValue:optional[T]}}").unwrap_or_else(|_|panic!("synthetic generic must parse")).0)];
        let mut core=Core::new(&parser,&documents).unwrap();
        core.link_all();
        let field=core.declared().iter().copied().find(|symbol|core.symbol(*symbol).name=="id").unwrap();
        let view=core.symbol(field);
        let syntax=view.declaration().unwrap().declared_type.unwrap();
        let scope=view.scope;
        let mut session=Session::new(core,128).unwrap();
        let resolved=session.resolve_scheduled(syntax,scope,session.store.empty_environment()).unwrap();
        assert!(matches!(session.store.term(resolved),Term::Variable {symbol,..} if session.core.symbol(*symbol).name=="T"));
        assert!(session.store.contains_dependent(resolved));
        let other=session.core.declared().iter().copied().find(|symbol|session.core.symbol(*symbol).name=="optionalValue").unwrap();
        let view=session.core.symbol(other);
        let syntax=view.declaration().unwrap().declared_type.unwrap();
        let scope=view.scope;
        let term=session.resolve_scheduled(syntax,scope,session.store.empty_environment()).unwrap();
        assert!(matches!(session.store.term(term),Term::PendingApplication{..}));
        assert!(session.store.contains_dependent(term));
        assert!(session.route_audit.root.is_empty());
        assert!(session.route_audit.in_task.is_empty());
    }).unwrap();
}

#[test]
fn generic_check_contract_matches_normalized_python_reference_when_supplied() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(python) = std::env::var("GARNS_REFERENCE_PYTHON") else {
        return;
    };
    let script = r#"
import json, sys
from pathlib import Path
from garns import parser as syntax
from garns.frontend.resolver import Resolver
source=sys.stdin.read()
path=Path('/virtual/main.garns')
doc=syntax.tree_document(syntax.parse_text(source,syntax.make_parser()),source,str(path))
r=Resolver({path:doc}).run()
print(json.dumps(dict(passed=r['passed'],complete=r['complete'],diagnostics=sorted((d['code'],d['line'],d['column']) for d in r['diagnostics']),obligations=sorted((d['parameter'],d['member'],d['line']) for d in r['dependent_obligations']))))
"#;
    let member = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    for source in [
        "module Box[type T] {}",
        "module M requires evaluate(false) {}",
        "module M requires all evaluate(false) {}",
        "module M[type T] requires evaluate(true) {}",
        "module M[type T] requires evaluate(false) {}",
        "module M[type T] requires all evaluate(false and Missing) {}",
        "module M[value N:Integer] requires all evaluate(N>0) {}",
        "module M[type T] requires evaluate(Missing) {}",
        "module M[value N:Integer] requires evaluate(N>0) {}",
        "module Box[type T] {record Row {id:T}}",
        "module Box[type T] {record Row {id:optional[T]}}",
        "module Box[module C] {record Row {id:C.Future}}",
        "module Box[type T=Text] {record Row {id:T}}",
        "module Box[type T:Text] {record Row {id:T}}",
        "module Box[type T=1] {}",
        "module Box[value N:Integer=\"x\"] {}",
        "module Box[value N:Integer=1] {}",
        "module Box[type T=Missing] {}",
        "module Box[module C=Missing] {}",
        "module Box[type T] {record Row {id:Missing}}",
        "module Box[module C,type U=C.Future] {}",
        "module Box[module C,type U:C.Future] {}",
        "module Box[record T] {record Row {id:T}}",
        "module Box[intent T] {record Row {id:T}}",
        "module Box[module C] {record Row {id:list[C.Future]}}",
        "module Base {protected type H=Text} module Child inherits Base {type T=H}",
        "module Base {private type H=Text public type T=H} module Child inherits Base {}",
        "module A inherits B {} module B inherits A {}",
        "module Base[type T] {public type Item=T} module Child[type U] inherits Base[U] {type X=Item} create Child[Text] as ok",
    ] {
        let actual = report(source, false);
        let mut process = Command::new(&python)
            .arg("-c")
            .arg(script)
            .current_dir(member)
            .env("PYTHONPATH", member)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        process
            .stdin
            .take()
            .unwrap()
            .write_all(source.as_bytes())
            .unwrap();
        let result = process.wait_with_output().unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let expected: Value = serde_json::from_slice(&result.stdout).unwrap();
        let mut diagnostics = actual["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| serde_json::json!([d["code"], d["line"], d["column"]]))
            .collect::<Vec<_>>();
        let mut obligations = actual["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| serde_json::json!([d["parameter"], d["member"], d["line"]]))
            .collect::<Vec<_>>();
        diagnostics.sort_by_key(|v| v.to_string());
        obligations.sort_by_key(|v| v.to_string());
        let normalized = serde_json::json!({"passed":actual["passed"],"complete":actual["complete"],"diagnostics":diagnostics,"obligations":obligations});
        assert_eq!(
            normalized, expected,
            "source: {source}\nactual: {}",
            actual["diagnostics"]
        );
    }
}

#[test]
fn record_rules_resolve_identifiers_under_admitted_runtime_conditions() {
    let valid = report(
        "module M {record Row {active:Boolean rule {active}}}",
        false,
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]));
    assert_eq!(valid["complete"], true);
    let unknown = report(
        "module M {record Row {active:Boolean rule {missing}}}",
        false,
    );
    assert!(
        unknown["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME")
    );
    assert_eq!(unknown["complete"], false);
    let wrong = report("module M {record Row {value:Integer rule {value}}}", false);
    assert_eq!(wrong["complete"], true);
    assert_eq!(wrong["diagnostics"], serde_json::json!([]));
}

#[test]
fn typed_host_requirements_emit_actual_external_declaration_metadata() {
    let result = report(
        "module App {requires pure function verify(value:Text):Boolean}",
        false,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["external_bindings"].as_array().unwrap().len(), 1);
    assert_eq!(
        result["external_bindings"][0]["kind"],
        "typed host requirement"
    );
    assert_eq!(result["external_bindings"][0]["name"], "verify");
    assert_eq!(result["external_bindings"][0]["contract_kind"], "host");
}

#[test]
fn definition_contexts_validate_nondependent_inheritance_and_defer_real_unknowns() {
    for source in [
        "module Base {protected type H=Text} module Child inherits Base {type T=H}",
        "module Base {private type H=Text public type T=H} module Child inherits Base {}",
        "module Definition;",
    ] {
        let result = report(source, false);
        assert_eq!(
            result["diagnostics"],
            serde_json::json!([]),
            "{}",
            result["diagnostics"]
        );
        assert_eq!(result["complete"], true);
    }
    let pending = report("module Child[module Parent] inherits Parent {}", false);
    assert_eq!(pending["diagnostics"], serde_json::json!([]));
    assert_eq!(pending["complete"], false);
    assert_eq!(pending["dependent_obligations"][0]["parameter"], "Parent");
    assert_eq!(pending["dependent_obligations"][0]["member"], "<base>");
    let cycle = report("module A inherits B {} module B inherits A {}", false);
    assert_eq!(cycle["complete"], false);
    assert_eq!(
        cycle["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["code"] == "E_INHERITANCE_CYCLE")
            .count(),
        2
    );
}

#[test]
fn module_identity_requirements_use_actual_scheduled_instance_terms() {
    let prefix = "module Data {} module Uses[public component D:Data.Surface] {} module Consumer[component D:Data.Surface,module A:Uses.Surface] {require module A.D == D} create Data as a create Data as b create Uses[a] as uses ";
    let valid = report(&format!("{prefix} create Consumer[a,uses] as ok"), false);
    assert_eq!(
        valid["diagnostics"],
        serde_json::json!([]),
        "{}",
        valid["diagnostics"]
    );
    let invalid = report(&format!("{prefix} create Consumer[b,uses] as bad"), false);
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_INSTANCE_IDENTITY"),
        "{}",
        invalid["diagnostics"]
    );
}

#[test]
fn known_generic_inherited_layout_preserves_abstract_bindings() {
    let result = report(
        "module Base[type T] {public type Item=T} module Child[type U] inherits Base[U] {type X=Item} create Child[Text] as ok",
        false,
    );
    assert_eq!(
        result["diagnostics"],
        serde_json::json!([]),
        "{}",
        result["diagnostics"]
    );
    assert_eq!(result["complete"], true);
}

#[test]
fn required_runtime_values_check_their_actual_declared_schema() {
    let valid = report(
        "module A {requires value value:Integer public intent B:Integer requires $>value}",
        false,
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]));
    assert_eq!(valid["complete"], true);
    let invalid = report("module A {requires value value:Missing}", false);
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME")
    );
    assert_eq!(invalid["complete"], false);
}

#[test]
fn unused_requirements_review_actual_conditions_without_rejecting_false_definitions() {
    for source in [
        "module M[type T] requires evaluate(false) {}",
        "module M[type T] requires all evaluate(false and Missing) {}",
    ] {
        let result = report(source, false);
        assert_eq!(result["diagnostics"], serde_json::json!([]));
        assert_eq!(result["complete"], true);
    }
    let pending = report("module M[value N:Integer] requires evaluate(N>0) {}", false);
    assert_eq!(pending["diagnostics"], serde_json::json!([]));
    assert_eq!(pending["complete"], false);
    let obligation = &pending["dependent_obligations"][0];
    assert_eq!(obligation["parameter"], "M");
    assert_eq!(obligation["member"], "requires");
    assert_eq!(obligation["reason"], "pending template requirement");
    assert_eq!(obligation["family"], false);
    assert_eq!(obligation["declaration"], "main.garns:0:module:M");
    let invalid = report("module M[type T] requires evaluate(Missing) {}", false);
    assert_eq!(invalid["complete"], false);
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME")
    );
}

#[test]
fn registered_specialization_bodies_are_checked_in_actual_abstract_frames() {
    let valid = report(
        "module F[type T]; specialize module F[Text] {record R {x:Integer}} create F[Text] as chosen",
        false,
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]));
    assert_eq!(valid["complete"], true);
    let invalid = report(
        "module F[type T]; specialize module F[Text] {record R {x:Missing}}",
        false,
    );
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME")
    );
    assert_eq!(invalid["complete"], false);
    let pending = report(
        "module C[value N:Integer]; specialize[value N:Integer] module C[N] {public type T=C[N-1].T}",
        false,
    );
    assert_eq!(pending["diagnostics"], serde_json::json!([]));
    assert_eq!(pending["passed"], true);
    assert_eq!(pending["complete"], false);
    assert!(
        !pending["dependent_obligations"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn analysis_skips_unselected_representation_catalogues() {
    let result = report(
        "world App {} create App as app build mainBuild {world app} representation_catalogue Latent {backend storage {default representation for Missing=Missing}}",
        true,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]));
    assert_eq!(result["complete"], true);
    assert_eq!(result["coverage_complete"], true);
    assert_eq!(result["representation_checks"], serde_json::json!([]));
}

#[test]
fn created_body_diagnostics_retain_actual_creation_notes_without_context_leaks() {
    let result = report(
        "module D {} module M[module X] {public type V=X.Missing} create M[D] as first create M[D] as second module Other {type Broken=Absent}",
        false,
    );
    let diagnostics = result["diagnostics"].as_array().unwrap();
    let missing = diagnostics
        .iter()
        .find(|d| d["code"] == "E_MEMBER")
        .unwrap();
    let related = missing["related"].as_array().unwrap();
    assert!(
        related.iter().any(|note| note["declaration"] == "first"),
        "{missing}"
    );
    assert!(
        related.iter().any(|note| note["declaration"] == "second"),
        "{missing}"
    );
    assert_eq!(
        diagnostics
            .iter()
            .filter(|d| d["code"] == "E_MEMBER")
            .count(),
        1
    );
    let unrelated = diagnostics.iter().find(|d| d["code"] == "E_NAME").unwrap();
    assert!(
        !unrelated["related"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note["declaration"] == "first" || note["declaration"] == "second"),
        "{unrelated}"
    );
    let healthy = report(
        "module D {} module M[module X] {public type V=X.Missing} create M[D] as bad module Good {record Row {id:Integer}} create Good as healthy",
        false,
    );
    assert!(
        healthy["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| !d["related"]
                .as_array()
                .unwrap()
                .iter()
                .any(|note| note["declaration"] == "healthy")),
        "{}",
        healthy["diagnostics"]
    );
}

#[test]
fn nested_body_diagnostics_use_persistent_owned_creation_paths() {
    let result = report(
        "module D {} module Inner[module X] {type Broken=X.Missing} module Outer {create Inner[D] as nested} create Outer as root",
        false,
    );
    let diagnostic = result["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["code"] == "E_MEMBER")
        .unwrap();
    let related = diagnostic["related"].as_array().unwrap();
    assert!(
        related.iter().any(|note| note["declaration"] == "nested"),
        "{diagnostic}"
    );
    assert!(
        related.iter().any(|note| note["declaration"] == "root"),
        "{diagnostic}"
    );
}

#[test]
fn abstract_pending_applications_do_not_invent_selection_stage_obligations() {
    let pending = report(
        "module C[value N:Integer]; specialize[value N:Integer] module C[N] {public type T=C[N-1].T}",
        false,
    );
    assert_eq!(pending["diagnostics"], serde_json::json!([]));
    assert_eq!(pending["complete"], false);
    assert_eq!(pending["selection_trace"], serde_json::json!([]));
    assert_eq!(pending["native_selection_decisions"], serde_json::json!([]));
    assert!(
        pending["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|obligation| obligation["member"] == "T")
    );
    assert!(
        !pending["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|obligation| obligation["member"] == "<selected specialization>")
    );
}

#[test]
fn specialization_dependent_inheritance_retains_an_actual_pending_base() {
    let result = report(
        "module Base[type T] {public type Item=T} specialize module Base[Text] {public type Item=Text} module Child[type U] inherits Base[U] {}",
        false,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert_eq!(result["passed"], true);
    assert_eq!(result["complete"], false);
    assert!(
        result["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["member"] == "<base>")
    );
}

#[test]
fn false_nongeneric_requirement_is_a_semantic_error_without_application() {
    for source in [
        "module M requires evaluate(false) {}",
        "module M requires all evaluate(false) {}",
    ] {
        let result = report(source, false);
        assert!(
            result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_TEMPLATE_REQUIREMENT"),
            "{result}"
        );
        assert_eq!(result["complete"], false);
    }
}

#[test]
fn specialization_body_frames_retain_actual_native_declaration_categories() {
    for source in [
        "module M {type F[type T]=Integer specialize type F[Text]=Text record R{value:F[Text]}}",
        "module M {record F[type T]{value:T} specialize record F[Text]{label:Text} record R{value:F[Text]}}",
    ] {
        let result = report(source, false);
        assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
        assert_eq!(result["complete"], true);
    }
}

#[test]
fn context_aliases_use_actual_scheduled_targets() {
    let result = report(
        "module D {public context C {id:Text}} module M {use context D.C as Imported}",
        false,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert_eq!(result["complete"], true);
    let invalid = report("module M {use context Missing.C as Imported}", false);
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{invalid}"
    );
    assert_eq!(invalid["complete"], false);
}

#[test]
fn anonymous_schema_types_check_actual_collected_fields() {
    for source in [
        "module M {record R {x:{id:Text} y:{id:Integer}}}",
        "module M {record R {x:{}}}",
    ] {
        let result = report(source, false);
        assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
        assert_eq!(result["complete"], true);
    }
    let invalid = report("module M {record R {x:{id:Missing}}}", false);
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{invalid}"
    );
    assert_eq!(invalid["complete"], false);
}

#[test]
fn native_pending_namespace_keeps_real_shared_provider_obligations() {
    let result = report(
        "module Child[component C]{public alias Own=Text public shared inherit C} module Test{alias Selected=Child}",
        false,
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result}");
    assert_eq!(result["passed"], true);
    assert_eq!(result["complete"], false);
    assert!(
        result["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["parameter"] == "C" && o["member"] == "<shared instance>"),
        "{result}"
    );
}
