use garns_resolver::application_report::{analyze_documents, check_documents};
use garns_syntax::Parser;
use serde_json::Value;

fn report(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "main.garns".into(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid source: {source}"))
            .0,
    )];
    check_documents(&parser, &documents, 128)
}

#[test]
fn resource_rows_and_nested_identity_paths_are_checked() {
    let result = report(
        "world App {record Key {id:Integer} record Row {key:Key} resource Rows of Row {identity(key.id) supplied unique(key.id)}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(result["complete"], true);
}

#[test]
fn unknown_identity_component_is_a_source_diagnostic() {
    let result = report(
        "world App {record Row {id:Integer} resource Rows of Row {identity(missing) supplied}}",
    );
    let diagnostics = result["diagnostics"].as_array().unwrap();
    assert!(
        diagnostics
            .iter()
            .any(|d| d["code"] == "E_NAME" || d["code"] == "E_MEMBER"),
        "{result:#}"
    );
    assert!(diagnostics.iter().all(|d| d["file"] == "main.garns"));
    assert_eq!(result["complete"], false);
}

#[test]
fn source_keys_require_record_rows_and_scalar_components() {
    let healthy = report("module Data {record Row {id:Integer} source Items of Row {key(id)}}");
    assert_eq!(healthy["diagnostics"], serde_json::json!([]), "{healthy:#}");
    let invalid = report("module Data {source Items of Integer {key(id)}}");
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_SHAPE")
    );
    let duplicate =
        report("module Data {record Row {id:Integer} source Items of Row {key(id,id)}}");
    assert!(
        duplicate["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_KEY")
    );
}

#[test]
fn dependent_resource_rows_remain_obligations() {
    let result = report("module Data[type T] {resource Rows of T {identity(id) supplied}}");
    assert!(
        !result["dependent_obligations"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(result["complete"], false);
}

#[test]
fn selected_resources_keep_actual_row_bindings() {
    let parser = Parser::embedded().unwrap();
    let source = "world App[type T] {record Row {id:T} resource Rows of Row {identity(id) supplied}} build B[type T] {create App[T] as app world app} create B[Text] as mainBuild";
    let documents = vec![(
        "main.garns".into(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid source: {source}"))
            .0,
    )];
    let result = analyze_documents(&parser, &documents, "main.garns", 128);
    assert!(
        !result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME" || d["code"] == "E_MEMBER"),
        "{result:#}"
    );
    assert!(
        result["dependent_obligations"]
            .as_array()
            .unwrap()
            .is_empty(),
        "{result:#}"
    );
}

#[test]
fn resource_conditions_resolve_runtime_references() {
    let valid = report(
        "world App {record Row {id:Integer} resource Rows of Row {identity(id) supplied unique(id) when true rule:true}}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    let invalid = report(
        "world App {record Row {id:Integer} resource Rows of Row {identity(id) supplied unique(id) when Missing}}",
    );
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{invalid:#}"
    );
}

#[test]
fn collection_keys_reject_record_components() {
    let result = report(
        "module Data {record Key {id:Integer} record Row {key:Key} source Items of Row {key(key)}}",
    );
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_KEY"),
        "{result:#}"
    );
}

#[test]
fn identity_paths_cannot_capture_lexical_nonfields() {
    let result = report(
        "world App {record Other {id:Integer} record Row {id:Integer} resource Rows of Row {identity(Other) supplied}}",
    );
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_MEMBER"),
        "{result:#}"
    );
}

#[test]
fn selected_nested_record_fields_keep_lexical_bindings() {
    let parser = Parser::embedded().unwrap();
    let source = "world App[type T] {record Key {id:T} record Row {key:Key} resource Rows of Row {identity(key.id) supplied}} build B[type T] {create App[T] as app world app} create B[Text] as mainBuild";
    let documents = vec![(
        "main.garns".into(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid source: {source}"))
            .0,
    )];
    let result = analyze_documents(&parser, &documents, "main.garns", 128);
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert!(
        result["dependent_obligations"]
            .as_array()
            .unwrap()
            .is_empty(),
        "{result:#}"
    );
}

#[test]
fn transparent_aliases_preserve_record_shapes_and_nested_fields() {
    let result = report(
        "module Data {record Key {id:Integer} type KeyAlias=Key record Row {key:KeyAlias} type RowAlias=Row resource Items of RowAlias {identity(key.id) supplied} source Reads of RowAlias {key(key.id)}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
}

#[test]
fn concrete_sources_publish_provider_contracts() {
    let result = report("module Data {record Row {id:Text} source Items of Row {key(id)}}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(
        result["relation_checks"][0]["key"],
        serde_json::json!([["id"]])
    );
    assert_eq!(
        result["relation_checks"][0]["provider"]["binding_required"],
        true
    );
    assert_eq!(
        result["external_bindings"][0]["kind"],
        "source provider requirement"
    );
}

#[test]
fn simple_views_check_projection_types_keys_and_dependencies() {
    let source = "module Data {record Row {id:Text; name:Text} source Items of Row {key(id)} view Selected of Row {key(id) depends {Items} select {from Items as item where true show id=item.id,name=item.name}}}";
    let result = report(source);
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(result["relation_checks"].as_array().unwrap().len(), 2);
    assert_eq!(
        result["relation_checks"][1]["dependency_closure"][0]["root"]["name"],
        "Items"
    );
    for (from, to, code) in [
        (
            "name=item.name",
            "name=true",
            "E_COLLECTION_PROJECTION_TYPE",
        ),
        (
            "id=item.id",
            "id=item.name",
            "E_COLLECTION_KEY_PRESERVATION",
        ),
        ("where true", "where item.name", "E_COLLECTION_TYPE"),
    ] {
        let invalid = report(&source.replace(from, to));
        assert!(
            invalid["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == code),
            "{invalid:#}"
        );
    }
}

#[test]
fn missing_asserted_dependency_and_collection_cycles_are_diagnostics() {
    let missing = report(
        "module Data {record Row {id:Text} source Items of Row {key(id)} source Other of Row {key(id)} view Selected of Row {key(id) depends {Other} select {from Items as item show id=item.id}}}",
    );
    assert!(
        missing["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_DEPENDS_MISSING"),
        "{missing:#}"
    );
    let cycle = report(
        "module Data {record Row {id:Text} view First of Row {key(id) select {from Second as item show id=item.id}} view Second of Row {key(id) select {from First as item show id=item.id}}}",
    );
    assert!(
        cycle["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_CYCLE"),
        "{cycle:#}"
    );
}

#[test]
fn source_keys_admit_exact_resource_identities_and_reject_float_keys() {
    let result = report(
        "module Data {record DataRow {id:Text} resource Entity of DataRow {identity(id) supplied} record Row {id:identity[Entity]; amount:Float64} source Items of Row {key(id)}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(result["relation_checks"][0]["fully_instantiated"], true);
    let invalid = report("module Data {record Row {id:Float64} source Items of Row {key(id)}}");
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_KEY"),
        "{invalid:#}"
    );
}

#[test]
fn source_records_reject_nested_host_evidence() {
    for wrapper in [
        "list[Nested]",
        "optional list[Nested]",
        "optional[list[Nested]]",
    ] {
        let source = format!(
            "module Data {{extern context Evidence {{allowed:Boolean}} record Nested {{e:Evidence}} record Row {{id:Text; nested:{wrapper}}} source Items of Row {{key(id)}}}}"
        );
        let result = report(&source);
        assert!(
            result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_COLLECTION_DATA"),
            "{result:#}"
        );
    }
}

#[test]
fn target_metadata_selects_module_definitions_only() {
    let valid = report(
        "module Metadata {} world App {record Row {id:Integer} resource Items of Row target_name Metadata {identity(id) supplied}}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    let invalid = report(
        "module Metadata {} create Metadata as selected world App {record Row {id:Integer} resource Items of Row target_name selected {identity(id) supplied}}",
    );
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_TARGET_MODULE"),
        "{invalid:#}"
    );
}

#[test]
fn target_conformance_uses_scheduled_structural_admission() {
    let valid = report(
        "module Data {signature Required {id:Integer} record Row {id:Integer} resource Items of Row conforms Required {identity(id) supplied}}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    let invalid = report(
        "module Data {signature Required {missing:Integer} record Row {id:Integer} resource Items of Row conforms Required {identity(id) supplied}}",
    );
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_CONFORMANCE"),
        "{invalid:#}"
    );
}

#[test]
fn query_read_dependencies_and_live_bounds_are_checked() {
    let valid = report(
        "module Data {record Row {id:Text} source Items of Row {key(id)} query read() {depends {Items} select {Items}} question live() {select {Items bounded 10}}}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    assert_eq!(valid["read_dependencies"].as_array().unwrap().len(), 2);
    let invalid = report(
        "module Data {record Row {id:Text} source Items of Row {key(id)} question live() {select {Items}}}",
    );
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_LIVE_BOUND"),
        "{invalid:#}"
    );
}

#[test]
fn joins_prove_complete_unconditional_right_keys() {
    let source = "module Data {record Row {id:Text; name:Text} source Items of Row {key(id)} resource Config of Row {identity(id) supplied} view Selected of Row {key(id) select {from Items as item join Config as config on item.id == config.id show id=item.id,name=config.name}}}";
    let valid = report(source);
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    for (from, to, code) in [
        (
            "item.id == config.id",
            "item.name == config.name",
            "E_COLLECTION_JOIN_UNIQUE",
        ),
        (
            "item.id == config.id",
            "item.id != config.id",
            "E_COLLECTION_JOIN",
        ),
        (
            "item.id == config.id",
            "item.id == item.id",
            "E_COLLECTION_JOIN",
        ),
        ("as config", "as item", "E_COLLECTION_ALIAS"),
    ] {
        let invalid = report(&source.replace(from, to));
        assert!(
            invalid["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == code),
            "{invalid:#}"
        );
    }
}

#[test]
fn joins_require_every_component_of_composite_keys() {
    let source = "module Data {record Row {id:Text; name:Text} source Items of Row {key(id)} resource Config of Row {identity(id,name) supplied} view Selected of Row {key(id) select {from Items as item join Config as config on item.id == config.id and item.name == config.name show id=item.id,name=config.name}}}";
    let valid = report(source);
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    let invalid = report(&source.replace(" and item.name == config.name", ""));
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_JOIN_UNIQUE"),
        "{invalid:#}"
    );
}

#[test]
fn collection_key_paths_require_presence_at_every_step() {
    for source in [
        "module Data {record Row {id:Integer optional} source Items of Row {key(id)}}",
        "module Data {record Key {id:Integer} record Row {key:Key optional} source Items of Row {key(key.id)}}",
    ] {
        let invalid = report(source);
        assert!(
            invalid["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_COLLECTION_KEY"),
            "{invalid:#}"
        );
    }
}

#[test]
fn conditional_or_nullable_unique_columns_do_not_prove_join_uniqueness() {
    for unique in ["unique(name) when false", "unique(name)"] {
        let optional = if unique.contains("when") {
            ""
        } else {
            " optional"
        };
        let source = format!(
            "module Data {{record Row {{id:Text; name:Text{optional}}} source Items of Row {{key(id)}} resource Config of Row {{identity(id) supplied {unique}}} view Selected of Row {{key(id) select {{from Items as item join Config as config on item.name == config.name show id=item.id,name=config.name}}}}}}"
        );
        let invalid = report(&source);
        assert!(
            invalid["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_COLLECTION_JOIN_UNIQUE"),
            "{invalid:#}"
        );
    }
}

#[test]
fn view_authority_conditions_and_contextual_flag_are_checked() {
    let result = report(
        "module Data {record Row {id:Text} source Items of Row {key(id)} contextual view Selected of Row {key(id) authority {true} select {from Items show id=row.id}}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(result["relation_checks"][1]["contextual"], true);
}

#[test]
fn relation_data_contracts_retain_selected_template_field_types() {
    let parser = Parser::embedded().unwrap();
    let source = "module Data[type T] {public record Row {id:T} public source Rows of Row {key(id)}} world App {create Data[Text] as text create Data[Integer] as numbers} create App as app build mainBuild {world app}";
    let documents = vec![(
        "main.garns".into(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("invalid source: {source}"))
            .0,
    )];
    let result = analyze_documents(&parser, &documents, "main.garns", 128);
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    let contracts = result["relation_checks"].as_array().unwrap();
    assert_eq!(contracts.len(), 2, "{result:#}");
    let mut names = contracts
        .iter()
        .flat_map(|check| check["data_contracts"].as_array().unwrap())
        .flat_map(|contract| {
            contract
                .get("fields")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        })
        .map(|field| field["value_type"]["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    names.sort_unstable();
    assert_eq!(names, vec!["Integer", "Text"]);
}

#[test]
fn refinement_bodies_bind_validation_input_without_executing_it() {
    let valid = report(
        "module Data {type Positive=Integer requires $ >= 0 intent Label:Text requires $ != \"\" type Never=Integer requires false}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    let invalid = report("module Data {type Wrong=Integer requires Missing($)}");
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{invalid:#}"
    );
}

#[test]
fn nominal_intents_retain_distinct_join_types() {
    let result = report(
        "module Data {intent A:Text intent B:Text record First {id:A} record Second {id:B} source One of First {key(id)} source Two of Second {key(id)} view Selected of First {key(id) select {from One as a join Two as b on a.id == b.id show id=a.id}}}",
    );
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_JOIN_TYPE"),
        "{result:#}"
    );
}

#[test]
fn collection_nominal_constraints_require_unary_validator_metadata() {
    let valid = report(
        "module Data {predicate valid(value:Text)=value != \"\" intent Label:Text requires valid record Row {id:Label} source Items of Row {key(id)}}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    let contracts = valid["relation_checks"][0]["data_contracts"]
        .as_array()
        .unwrap();
    let label = contracts
        .iter()
        .find(|contract| contract["type"]["name"] == "Label")
        .unwrap();
    assert_eq!(label["carrier"]["name"], "Text");
    assert_eq!(label["validation"]["callee"]["name"], "valid");
    assert_eq!(
        label["validation"]["helpers"][0]["parameters"][0]["value_type"]["name"],
        "Text"
    );
    let invalid = report(
        "module Data {intent Label:Text requires $ != \"\" record Row {id:Label} source Items of Row {key(id)}}",
    );
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_CONSTRAINT"),
        "{invalid:#}"
    );
}

#[test]
fn selected_resource_identities_remain_distinct_in_join_keys() {
    let result = report(
        "module Data {public record DataRow {id:Text} public resource Entity of DataRow {identity(id) supplied} public record Row {id:identity[Entity]} public source Items of Row {key(id)}} create Data as first create Data as second module Uses {view Selected of first.Row {key(id) select {from first.Items as a join second.Items as b on a.id == b.id show id=a.id}}}",
    );
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_JOIN_TYPE"),
        "{result:#}"
    );
}

#[test]
fn resource_alias_values_project_identity_while_members_use_row_fields() {
    let result = report(
        "module Data {record Row {id:Text; name:Text} source Items of Row {key(id)} resource Config of Row {identity(id) supplied} record Output {id:identity[Config]; descriptor:Row} view Selected of Output {key(id) select {from Items as item join Config as config on item.id == config.id show id=config,descriptor=item}}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(result["relation_checks"][1]["fully_instantiated"], true);
}

#[test]
fn generic_identity_intent_contracts_preserve_carriers_and_arguments() {
    let result = report(
        "module Data {intent Link[target T:resource]:identity[T] record DataRow {id:Text} resource Entity of DataRow {identity(id) supplied} record Row {id:Link[Entity]} source Items of Row {key(id)}}",
    );
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["code"] == "E_NATIVE_REPORT_UNSUPPORTED"
                && d["message"] == "unbound template body contracts are not yet checked natively"),
        "{result:#}"
    );
    let contracts = result["relation_checks"][0]["data_contracts"]
        .as_array()
        .unwrap();
    let link = contracts
        .iter()
        .find(|contract| contract["type"]["name"] == "Link")
        .unwrap();
    assert_eq!(link["carrier"]["name"], "identity");
    assert_eq!(link["arguments"][0]["name"], "Entity");
}

#[test]
fn collection_comparisons_check_types_and_literals_can_inhabit_nominal_scalars() {
    let source = "module Data {intent Label:Text record Row {id:Text; name:Label} source Items of Row {key(id)} view Selected of Row {key(id) select {from Items as item where item.id == \"key\" show id=item.id,name=\"renamed\"}}}";
    let valid = report(source);
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    let invalid = report(&source.replace("item.id == \"key\"", "item.id == true"));
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_TYPE"),
        "{invalid:#}"
    );
}

#[test]
fn optional_stored_fields_keep_optional_projection_and_layout_types() {
    let valid = report(
        "module Data {record Row {id:Text; label:Text optional} source Items of Row {key(id)} view Selected of Row {key(id) select {from Items as item show id=item.id,label=item.label}}}",
    );
    assert_eq!(valid["diagnostics"], serde_json::json!([]), "{valid:#}");
    let row = valid["relation_checks"][0]["data_contracts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|contract| contract["type"]["name"] == "Row")
        .unwrap();
    assert_eq!(row["fields"][1]["value_type"]["name"], "optional");
}

#[test]
fn generic_type_carriers_are_abstract_but_unknown_members_are_obligations() {
    let abstract_type = report("module Box[type T] {type Item=T}");
    assert_eq!(
        abstract_type["diagnostics"],
        serde_json::json!([]),
        "{abstract_type:#}"
    );
    assert_eq!(abstract_type["complete"], true, "{abstract_type:#}");
    let dependent = report("module Box[module C] {type Item=C.Future}");
    assert_eq!(
        dependent["diagnostics"],
        serde_json::json!([]),
        "{dependent:#}"
    );
    assert_eq!(dependent["passed"], true);
    assert_eq!(dependent["complete"], false);
    assert!(
        dependent["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["parameter"] == "C" && o["member"] == "Future"),
        "{dependent:#}"
    );
    let row = report("module Box[type T] {resource Rows of T {identity(id) supplied}}");
    assert_eq!(row["diagnostics"], serde_json::json!([]), "{row:#}");
    assert!(
        row["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["parameter"] == "T" && o["member"] == "id"),
        "{row:#}"
    );
}

#[test]
fn external_resource_identity_key_satisfies_structural_signature() {
    let result = report(
        "module M {public signature Key {key:Text} public extern resource R conforms Key {identity Text}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
}

#[test]
fn identity_intent_members_forward_to_the_exact_resource_row() {
    let result = report(
        "module A {public record S {id:Text} public resource R of S {identity(id) supplied} public intent Ref[target T:resource]:identity[T] {existence governed} public record Bound {target:Ref[R]} public predicate P(value:Bound)=value.target.id == \"key\"}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
}

#[test]
fn pending_relation_inputs_are_obligations_and_wrong_roots_keep_caller_locations() {
    let pending = report("module Box[module C] {query read() {select {C.Future}}}");
    assert_eq!(pending["diagnostics"], serde_json::json!([]), "{pending:#}");
    assert_eq!(pending["complete"], false);
    assert!(
        pending["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|o| o["parameter"] == "C" && o["member"] == "Future"),
        "{pending:#}"
    );
    let invalid = report("module Data {query read() {select {Integer}}}");
    let failure = invalid["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["code"] == "E_COLLECTION_FROM")
        .unwrap();
    assert_eq!(failure["file"], "main.garns");
}

#[test]
fn deduplicated_generic_source_obligations_propagate_to_every_read() {
    let result = report(
        "module Box[type T] {record Row {id:T} source Items of Row {key(id)} query first() {select {Items}} query second() {select {Items}}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(result["complete"], false);
    assert!(
        !result["dependent_obligations"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(result["relation_checks"], serde_json::json!([]));
}

#[test]
fn reusing_invalid_sources_never_publishes_provider_evidence() {
    let result = report(
        "module Data {record Row {id:Text} source Items of Row {key(missing)} query first() {select {Items}} query second() {select {Items}}}",
    );
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_MEMBER")
    );
    assert_eq!(
        result["relation_checks"],
        serde_json::json!([]),
        "{result:#}"
    );
    assert_eq!(
        result["external_bindings"],
        serde_json::json!([]),
        "{result:#}"
    );
}

#[test]
fn collection_helpers_enforce_boolean_predicate_bodies() {
    let result = report(
        "module Data {predicate bad(value:Text)=3 intent Label:Text requires bad record Row {id:Label} source Items of Row {key(id)}}",
    );
    assert!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_TYPE"),
        "{result:#}"
    );
    assert_eq!(result["relation_checks"], serde_json::json!([]));
}

#[test]
fn typed_collection_operators_and_literal_elements_follow_the_collection_subset() {
    let prefix = "module Data {record Row {id:Text; values:list[Text]} source Items of Row {key(id)} view Selected of Row {key(id) select {from Items as item show id=item.id,values=";
    for expression in ["[\"a\",true]", "[\"a\" ++ \"b\"]"] {
        let invalid = report(&format!("{prefix}{expression}}}}}}}"));
        assert!(invalid["diagnostics"].as_array().unwrap().iter().any(|d|d["code"]=="E_COLLECTION_TYPE" || d["code"]=="E_COLLECTION_EXPRESSION"),"{invalid:#}");
    }
    let empty = report(&format!("{prefix}[]}}}}}}"));
    assert_eq!(empty["diagnostics"], serde_json::json!([]), "{empty:#}");
    let nominal = report(
        "module Data {intent Label:Text record Row {id:Text; values:list[Label]} source Items of Row {key(id)} view Selected of Row {key(id) select {from Items as item show id=item.id,values=[\"a\",\"b\"]}}}",
    );
    assert_eq!(nominal["diagnostics"], serde_json::json!([]), "{nominal:#}");
}

#[test]
fn actual_null_literals_assign_only_to_optional_collection_values() {
    let optional = report(
        "module Data {record Row {id:Text; label:optional Text} source Items of Row {key(id)} view Selected of Row {key(id) select {from Items as item show id=item.id,label=null}}}",
    );
    assert_eq!(
        optional["diagnostics"],
        serde_json::json!([]),
        "{optional:#}"
    );
    let required = report(
        "module Data {record Row {id:Text; label:Text} source Items of Row {key(id)} view Selected of Row {key(id) select {from Items as item show id=item.id,label=null}}}",
    );
    assert!(
        required["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_PROJECTION_TYPE"),
        "{required:#}"
    );
    let nested = report(
        "module Data {record Row {id:Text; labels:list[optional Text]} source Items of Row {key(id)} view Selected of Row {key(id) select {from Items as item show id=item.id,labels=[\"text\",null]}}}",
    );
    assert_eq!(nested["diagnostics"], serde_json::json!([]), "{nested:#}");
}

#[test]
fn nonlowered_row_contracts_never_emit_source_provider_evidence() {
    for source in [
        "module Data {record Row {id:Text immutable} source Items of Row {key(id)}}",
        "module Data {record Row {id:Text rule:true} source Items of Row {key(id)}}",
        "module Data {signature Required {id:Text} record Row conforms Required {id:Text} source Items of Row {key(id)}}",
    ] {
        let invalid = report(source);
        assert!(
            invalid["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_COLLECTION_CONTRACT" || d["code"] == "E_COLLECTION_DATA"),
            "{invalid:#}"
        );
        assert_eq!(
            invalid["relation_checks"],
            serde_json::json!([]),
            "{invalid:#}"
        );
    }
}

#[test]
fn null_schema_carriers_are_data_but_not_stable_collection_keys() {
    let result =
        report("module Data {record Row {id:Text; value:null} source Items of Row {key(id)}}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    let row = result["relation_checks"][0]["data_contracts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|contract| contract["type"]["name"] == "Row")
        .unwrap();
    assert_eq!(row["fields"][1]["value_type"]["kind"], "null");
    let invalid = report("module Data {record Row {id:null} source Items of Row {key(id)}}");
    assert!(
        invalid["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_COLLECTION_KEY"),
        "{invalid:#}"
    );
}

#[test]
fn view_query_reports_are_portable_member_and_projection_trees() {
    let result = report(
        "module M {record R {id:Text; name:Text} source S of R {key(id)} view V of R {key(id) select {from S as s where s.id == \"visible\" show id=s.id,name=s.name}} query read() {select {V}}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    let query = &result["relation_checks"][1]["query"];
    assert_eq!(query["from_relation"]["name"], "S");
    assert_eq!(query["projection"][0]["expression"]["kind"], "member");
    assert_eq!(
        query["projection"][0]["expression"]["receiver"]["kind"],
        "variable"
    );
    assert_eq!(
        query["projection"][0]["expression"]["receiver"]["symbol"]["name"],
        "s"
    );
    assert_eq!(
        query["projection"][0]["expression"]["receiver"]["binding"]["name"],
        "S"
    );
    assert_eq!(
        query["projection"][0]["expression"]["value_type"]["name"],
        "Text"
    );
    assert_eq!(query["filters"][0]["kind"], "comparison");
    assert_eq!(query["filters"][0]["operators"], serde_json::json!(["=="]));
    assert_eq!(query["filters"][0]["operands"][1]["value"], "visible");
    assert!(!result.to_string().contains("native_expression_root"));
}

#[test]
fn helper_reports_serialize_actual_calls_and_parameter_bindings() {
    let result = report(
        "module M {record R {id:Text; name:Text} source S of R {key(id)} predicate Allowed(value:Text)=present(value) view V of R {key(id) select {from S as s where Allowed(s.name) show id=s.id,name=s.name}}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    let view = &result["relation_checks"][1];
    assert_eq!(view["query"]["filters"][0]["kind"], "call");
    assert_eq!(view["query"]["filters"][0]["callee"]["name"], "Allowed");
    assert_eq!(view["helpers"][0]["body"]["kind"], "call");
    assert_eq!(view["helpers"][0]["body"]["callee"]["name"], "present");
    assert_eq!(
        view["helpers"][0]["body"]["arguments"][0]["symbol"]["name"],
        "value"
    );
    assert_eq!(
        view["helpers"][0]["parameters"][0]["value_type"]["name"],
        "Text"
    );
    assert!(!result.to_string().contains("native_expression_root"));
}

fn portable_semantics(value: &Value, references: &Value) -> Value {
    fn selected(id: &Value, references: &Value) -> Value {
        id.as_str()
            .and_then(|id| references.get(id))
            .map(|value| portable_semantics(value, references))
            .unwrap_or(Value::Null)
    }
    match value {
        Value::Array(values) => Value::Array(
            values
                .iter()
                .map(|value| portable_semantics(value, references))
                .collect(),
        ),
        Value::Object(fields) => {
            if fields.contains_key("reference_id") {
                let arguments = fields
                    .get("arguments")
                    .and_then(Value::as_array)
                    .map(|values| {
                        values
                            .iter()
                            .map(|id| selected(id, references))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let bindings = fields
                    .get("bindings")
                    .and_then(Value::as_object)
                    .map(|fields| {
                        fields
                            .iter()
                            .map(|(key, id)| {
                                (
                                    key.rsplit(':').next().unwrap().to_owned(),
                                    selected(id, references),
                                )
                            })
                            .collect::<serde_json::Map<_, _>>()
                    })
                    .unwrap_or_default();
                // Reference type_key treats its synthetic presence wrappers as
                // the same constructor as the native builtin application.
                let kind = if fields
                    .get("kind")
                    .is_some_and(|kind| kind == "type_expression")
                    && fields.get("name").is_some_and(|name| name == "optional")
                {
                    serde_json::json!("builtin_type")
                } else {
                    fields.get("kind").cloned().unwrap_or(Value::Null)
                };
                return serde_json::json!({"kind":kind,"name":fields.get("name"),"arguments":arguments,"bindings":bindings,"role_owner":selected(fields.get("role_owner").unwrap_or(&Value::Null),references),"instantiated":fields.get("instance").and_then(Value::as_array).is_some_and(|instance|!instance.is_empty())});
            }
            Value::Object(
                fields
                    .iter()
                    .filter(|(key, _)| !matches!(key.as_str(), "span" | "provenance"))
                    .map(|(key, value)| (key.clone(), portable_semantics(value, references)))
                    .collect(),
            )
        }
        _ => value.clone(),
    }
}

#[test]
fn portable_queries_match_reference_trees_and_join_proofs() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let Ok(python) = std::env::var("GARNS_REFERENCE_PYTHON") else {
        return;
    };
    let member = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let script = r#"
import json,sys
from pathlib import Path
from garns import parser as syntax
from garns.frontend import Resolver
source=sys.stdin.read()
path=Path('/virtual/main.garns')
doc=syntax.tree_document(syntax.parse_text(source,syntax.make_parser()),source,str(path))
print(json.dumps(Resolver({path:doc}).run()))
"#;
    for source in [
        "module M {record R {id:Text; name:Text} source S of R {key(id)} predicate Allowed(value:Text)=present(value) view V of R {key(id) select {from S as s where Allowed(s.name) show id=s.id,name=s.name}}}",
        "module M {record Nested {name:Text} record R {id:Text; nested:Nested} record O {id:Text; name:Text} source S of R {key(id)} resource Config of R {identity(id) supplied} view V of O {key(id) select {from S as s join Config as c on s.id == c.id show id=s.id,name=c.nested.name}}}",
        "module D[type T] {public record R {id:Text; name:T} public source S of R {key(id)}} create D[Text] as data module M {view V of data.R {key(id) select {from data.S as s show id=s.id,name=s.name}}}",
        "module M {record R {id:Text; name:Text} source S of R {key(id)} view V of R {key(id) select {from S show id=id,name=name}}}",
        r#"module M {record R {id:Text; name:Text} source S of R {key(id)} view V of R {key(id) authority {true} select {from S as s where not absent(s.name) and s.id != "hidden" show id=s.id,name=present(s.name) ? s.name : "missing"}}}"#,
        "module M {record R {id:Text; value:Integer; values:list[Integer]} source S of R {key(id)} view V of R {key(id) select {from S as s where s.value == 1234567890123456789012345678901234567890 show id=s.id,value=1234567890123456789012345678901234567890,values=[0,1234567890123456789012345678901234567890]}}}",
        "module M {enum Color {Red,Blue} record R {id:Text; color:Color} source S of R {key(id)} view V of R {key(id) select {from S as s show id=s.id,color=Color.Red}}}",
        "module M {record D {id:Text} resource Target of D {identity(id) supplied} record R {id:Text; identity owner:identity[Target] {optional}} source S of R {key(id)} view V of R {key(id) select {from S as s show id=s.id,owner=null}}}",
    ] {
        let native = report(source);
        assert_eq!(native["diagnostics"], serde_json::json!([]), "{native:#}");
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
        let output = process.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let reference: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(
            reference["diagnostics"],
            serde_json::json!([]),
            "{reference:#}"
        );
        let actual = native["relation_checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["relation"]["name"] == "V")
            .unwrap();
        let expected = reference["relation_checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["relation"]["name"] == "V")
            .unwrap();
        assert_eq!(
            portable_semantics(&actual["query"], &native["relation_references"]),
            portable_semantics(&expected["query"], &reference["relation_references"])
        );
        assert_eq!(
            portable_semantics(&actual["helpers"], &native["relation_references"]),
            portable_semantics(&expected["helpers"], &reference["relation_references"])
        );
        assert_eq!(
            portable_semantics(&actual["authorities"], &native["relation_references"]),
            portable_semantics(&expected["authorities"], &reference["relation_references"])
        );
    }
}

#[test]
fn cached_invalid_rows_do_not_publish_independent_source_contracts() {
    let result = report(
        "module M {record Bad {id:Missing} source First of Bad {key(id)} source Second of Bad {key(id)} record Good {id:Text} source Healthy of Good {key(id)}}",
    );
    let checks = result["relation_checks"].as_array().unwrap();
    assert_eq!(checks.len(), 1, "{result:#}");
    assert_eq!(checks[0]["relation"]["name"], "Healthy");
    assert_eq!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|diagnostic| diagnostic["code"] == "E_NAME")
            .count(),
        1,
        "{result:#}"
    );
}

#[test]
fn enum_schema_and_collection_contracts_keep_nominal_variants() {
    let result = report(
        "module M {enum Color {Red,Blue} record R {id:Text; color:Color} source S of R {key(id)}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    let contracts = result["relation_checks"][0]["data_contracts"]
        .as_array()
        .unwrap();
    assert!(
        contracts.iter().any(|item| item["type"]["name"] == "Color"),
        "{result:#}"
    );
}

#[test]
fn cached_invalid_helpers_do_not_publish_repeated_view_contracts() {
    let result = report(
        "module M {record R {id:Text} source S of R {key(id)} predicate Bad(value:Text)=Missing(value) view First of R {key(id) select {from S as s where Bad(s.id) show id=s.id}} view Second of R {key(id) select {from S as s where Bad(s.id) show id=s.id}} view Healthy of R {key(id) select {from S as s show id=s.id}}}",
    );
    let checks = result["relation_checks"].as_array().unwrap();
    let names = checks
        .iter()
        .map(|item| item["relation"]["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(names, vec!["S", "Healthy"], "{result:#}");
    assert_eq!(
        result["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|diagnostic| diagnostic["code"] == "E_NAME")
            .count(),
        1,
        "{result:#}"
    );
}

#[test]
fn generic_definition_sources_are_not_concrete_provider_instances() {
    let result = report("module M[type T] {record R {id:Text} source S of R {key(id)}}");
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(
        result["relation_checks"],
        serde_json::json!([]),
        "{result:#}"
    );
    assert_eq!(result["passed"], true, "{result:#}");
    assert_eq!(result["complete"], false, "{result:#}");
    assert!(
        result["dependent_obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["parameter"] == "T"),
        "{result:#}"
    );
}

#[test]
fn portable_integer_numbers_remain_exact_across_json_round_trips() {
    let digits = "1234567890123456789012345678901234567890";
    let result = report(&format!(
        "module M {{record R {{id:Text; value:Integer}} source S of R {{key(id)}} view V of R {{key(id) select {{from S as s show id=s.id,value={digits}}}}}}}"
    ));
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    let encoded = serde_json::to_string(&result).unwrap();
    let decoded: Value = serde_json::from_str(&encoded).unwrap();
    assert_eq!(
        decoded["relation_checks"][1]["query"]["projection"][1]["expression"]["value"].to_string(),
        digits
    );
    let negative = format!("-{digits}");
    let value: Value = serde_json::from_str(&negative).unwrap();
    assert_eq!(serde_json::to_string(&value).unwrap(), negative);
    let rejected = report(&format!(
        "module M {{record R {{id:Text; value:Integer}} source S of R {{key(id)}} view V of R {{key(id) select {{from S as s show id=s.id,value={negative}}}}}}}"
    ));
    assert!(
        rejected["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["code"] == "E_COLLECTION_EXPRESSION"),
        "{rejected:#}"
    );
    assert_eq!(
        rejected["relation_checks"].as_array().unwrap().len(),
        1,
        "{rejected:#}"
    );
}

#[test]
fn nominal_interfaces_check_actual_fields_and_value_carriers() {
    for source in [
        "module M {context C {id:Text} record R {context:C}}",
        "module M {trait T {id:Text} record R {value:T}}",
        "module M {value V {id:Text} record R {value:V}}",
        "module M {value V=Text record R {value:V}}",
        "module M {context C {next:optional C}}",
        "module M {trait T {next:optional T}}",
        "module M {value V {next:optional V}}",
        "module M {trait T {label:Text} record R {id:Text; nested:T} source S of R {key(id)}}",
        "module M {value V {label:Text} record R {id:Text; nested:V} source S of R {key(id)}}",
        "module M {format F:Text {} record R {value:F}}",
        "module M[type T] {trait Entry {value:T} value Row {value:T}} create M[Text] as text create M[Integer] as integer",
    ] {
        let result = report(source);
        assert_eq!(
            result["diagnostics"],
            serde_json::json!([]),
            "{source}\n{result:#}"
        );
        assert_eq!(result["passed"], true, "{result:#}");
    }
    for source in [
        "module M {context C {id:Missing} record R {context:C}}",
        "module M {trait T {id:Missing} record R {value:T}}",
        "module M {value V {id:Missing} record R {value:V}}",
        "module M {value V=Missing record R {value:V}}",
    ] {
        let result = report(source);
        assert_eq!(result["passed"], false, "{result:#}");
        assert!(
            result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["code"] == "E_NAME"),
            "{result:#}"
        );
    }
}

#[test]
fn relation_outputs_distinguish_checked_shape_and_authored_row_type() {
    // collections.check_collection defines output as checked canonical shape and
    // declared_output as the authored row. The old alias key-forwarding failure
    // does not change that report contract.
    for declaration in [
        "type Alias=R",
        "intent Alias:R",
        "value Alias=R",
        "format Alias:R{}",
    ] {
        let result = report(&format!(
            "module M {{record R {{id:Text}} {declaration} source S of Alias {{key(id)}}}}"
        ));
        assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
        assert_eq!(
            result["relation_checks"][0]["output"]["name"], "R",
            "{result:#}"
        );
        assert_eq!(
            result["relation_checks"][0]["declared_output"]["name"], "Alias",
            "{result:#}"
        );
    }
    let result = report(
        "module M[type T] {public record R {id:T} type Alias=R source S of Alias {key(id)}} create M[Text] as text create M[Integer] as integer",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    let checks = result["relation_checks"].as_array().unwrap();
    assert_eq!(checks.len(), 2, "{result:#}");
    let mut field_types = Vec::new();
    for check in checks {
        assert_eq!(check["output"]["name"], "R", "{result:#}");
        assert_eq!(check["declared_output"]["name"], "Alias", "{result:#}");
        let row = check["data_contracts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|contract| contract["type"]["name"] == "R")
            .unwrap();
        field_types.push(row["fields"][0]["value_type"]["name"].as_str().unwrap());
    }
    field_types.sort();
    assert_eq!(field_types, vec!["Integer", "Text"]);
}

#[test]
fn anonymous_query_projection_uses_checked_row_fields() {
    let result = report(
        "module M {record R {id:Text} source S of R {key(id)} query read() {select {from S as item show renamed=item.id}} predicate renamed()=read().renamed == \"x\" predicate original()=read().id == \"x\"}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(result["passed"], true, "{result:#}");
}

#[test]
fn associated_external_targets_have_abstract_extent_metadata_without_a_row() {
    let result = report(
        "module P {public signature Port {associated target Object:external resource function get(object:identity[Object]):Bytes}}",
    );
    assert_eq!(result["diagnostics"], serde_json::json!([]), "{result:#}");
    assert_eq!(result["passed"], true, "{result:#}");
}
