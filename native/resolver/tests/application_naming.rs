//! Native naming facts preserve authored routes and concrete storage ownership.
use garns_resolver::application_report::analyze_documents;
use garns_syntax::Parser;
use serde_json::Value;

fn analyze(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let tree = parser
        .parse(source)
        .unwrap_or_else(|_| panic!("invalid synthetic source: {source}"))
        .0;
    analyze_documents(
        &parser,
        &[("main.garns".to_owned(), tree)],
        "main.garns",
        128,
    )
}

const SOURCE: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App { public create Data[Text] as left public create Data[Integer] as right }
renamer Names { proposal "names.proposed.garns" }
deployment mainDeployment {
    create App as application world application
    store main = backend("postgresql", "18")
    alias Names as mapping
}
"#;

#[test]
fn naming_facts_are_pending_and_include_distinct_storage_occurrences() {
    let report = analyze(SOURCE);
    let inputs = report["native_naming_inputs"].as_array().unwrap();
    assert_eq!(inputs.len(), 1, "{report:#}");
    let input = &inputs[0];
    assert_eq!(input["objects"].as_array().unwrap().len(), 6, "{report:#}");
    assert!(
        input["paths"]
            .get("mainDeployment.application.left.Rows.id")
            .is_some(),
        "{report:#}"
    );
    assert_ne!(
        input["paths"]["mainDeployment.application.left.Rows"],
        input["paths"]["mainDeployment.application.right.Rows"]
    );
    assert_eq!(report["complete"], false);
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NATIVE_NAMING_PENDING"),
        "{report:#}"
    );
    assert_eq!(report["coverage_status"], "checked", "{report:#}");
}

#[test]
fn aliases_keep_source_paths_and_share_storage_keys() {
    let report = analyze(&SOURCE.replace(
        "public create Data[Integer] as right",
        "public alias left as right",
    ));
    let input = &report["native_naming_inputs"][0];
    assert_eq!(input["objects"].as_array().unwrap().len(), 3, "{report:#}");
    assert_eq!(
        input["paths"]["mainDeployment.application.left.Rows"],
        input["paths"]["mainDeployment.application.right.Rows"]
    );
}

#[test]
fn distinct_selected_renamers_are_ambiguous_without_proposals() {
    let report = analyze(
        &SOURCE
            .replace(
                "renamer Names {",
                "renamer Other {proposal \"other.out\"} renamer Names {",
            )
            .replace(
                "alias Names as mapping",
                "alias Names as mapping alias Other as second",
            ),
    );
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_RENAMER_AMBIGUOUS"),
        "{report:#}"
    );
    assert_eq!(report["renamer_proposals"], serde_json::json!([]));
    assert_eq!(report["native_naming_inputs"], serde_json::json!([]));
}

#[test]
fn shared_provider_paths_preserve_one_physical_inventory() {
    let source = r#"
module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
create Data as provider
world App {public shared inherit provider as left public shared inherit provider as right}
renamer Names {proposal "shared.proposed.garns"}
deployment mainDeployment {create App as application world application
store main=backend("postgresql","18") alias Names as mapping}
"#;
    let report = analyze(source);
    let input = &report["native_naming_inputs"][0];
    assert_eq!(input["objects"].as_array().unwrap().len(), 2, "{report:#}");
    assert_eq!(
        input["paths"]["mainDeployment.application.left.Rows"],
        input["paths"]["mainDeployment.application.right.Rows"]
    );
    assert!(
        input["paths"]
            .get("mainDeployment.application.left.Rows")
            .is_some(),
        "{report:#}"
    );
}

#[test]
fn supplied_component_retains_actual_argument_provenance() {
    let source = r#"module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
create Data as data
world App[public component D] {}
deployment mainDeployment {create App[data] as application world application store main=backend("postgresql","18") alias Names as mapping}
renamer Names {proposal "out.garns"}"#;
    let report = analyze(source);
    let relation = report["native_naming_inputs"][0]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["kind"] == "relation")
        .unwrap();
    assert_eq!(
        report["native_naming_inputs"][0]["portable_facts"]
            [relation["portable_selection"].as_str().unwrap()]["provenance"],
        serde_json::json!([{"file":"main.garns","line":4,"argument":"argument App.D"}]),
        "{report:#}"
    );
}

#[test]
fn forwarded_component_binding_keeps_ordered_actual_origin_chain() {
    let source = r#"module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
create Data as data
module Reader[public component C] {}
world App[component D] {public create Reader[D] as consumer}
deployment mainDeployment {create App[data] as application world application store main=backend("postgresql","18") alias Names as mapping}
renamer Names {proposal "out.garns"}"#;
    let report = analyze(source);
    let relation = report["native_naming_inputs"][0]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["kind"] == "relation")
        .unwrap();
    assert_eq!(
        report["native_naming_inputs"][0]["portable_facts"]
            [relation["portable_selection"].as_str().unwrap()]["provenance"],
        serde_json::json!([
            {"file":"main.garns","line":5,"argument":"argument App.D"},
            {"file":"main.garns","line":4,"argument":"argument Reader.C"}
        ]),
        "{report:#}"
    );
}

#[test]
fn generic_row_field_retains_its_instantiated_record_bindings() {
    let source = r#"module Data {public record Row[type T] {id:T} public resource Rows of Row[Text] {identity(id) supplied}}
world App {public create Data as data}
deployment mainDeployment {create App as application world application store main=backend("postgresql","18") alias Names as mapping}
renamer Names {proposal "out.garns"}"#;
    let report = analyze(source);
    let field = report["native_naming_inputs"][0]["objects"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["kind"] == "field")
        .unwrap();
    assert!(
        report["native_naming_inputs"][0]["portable_facts"]
            [field["portable_selection"].as_str().unwrap()]["bindings"]
            .get("main.garns:31:parameter:T")
            .is_some(),
        "{report:#}"
    );
}

#[test]
fn whole_check_selects_nonconventional_concrete_deployment_before_orphans() {
    let source = r#"world App {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
renamer Names {proposal "out.garns"}
deployment Library {create App as application world application store main=backend("postgresql","18") alias Names as mapping}"#;
    let parser = Parser::embedded().unwrap();
    let tree = parser
        .parse(source)
        .unwrap_or_else(|_| panic!("invalid synthetic program"))
        .0;
    let report = garns_resolver::application_report::check_documents(
        &parser,
        &[("main.garns".to_owned(), tree)],
        128,
    );
    assert_eq!(
        report["native_naming_inputs"][0]["target"], "Library",
        "{report:#}"
    );
    assert_eq!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["code"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["E_NATIVE_NAMING_PENDING"],
        "{report:#}"
    );
}

#[test]
fn inherited_store_shadowing_and_direct_renamer_selection_use_consumer_context() {
    let source = r#"world App {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
renamer First {proposal "first.garns"} renamer Other {proposal "other.garns"}
deployment Base {create App as application world application store main=backend("postgresql","18") alias First as names}
deployment mainDeployment extends Base {store main=backend("sqlite","3") alias Other as selectedNames}"#;
    let report = analyze(source);
    let input = &report["native_naming_inputs"][0];
    assert_eq!(
        report["native_naming_inputs"].as_array().unwrap().len(),
        1,
        "{report:#}"
    );
    assert_eq!(input["renamer"], "Other", "{report:#}");
    assert_eq!(
        input["stores"],
        serde_json::json!([["sqlite", "3"]]),
        "{report:#}"
    );
    assert_eq!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["code"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["E_NATIVE_NAMING_PENDING"],
        "{report:#}"
    );
}

#[test]
fn previously_failed_composition_cannot_become_an_empty_valid_naming_inventory() {
    let source = SOURCE.replace("module Data[type Id] {", "module Base[type Id] {record R {id:Id} private resource Hidden of R {identity(id) supplied}} module Data[type Id] inherits Base[Id] {");
    let report = analyze(&source);
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_INHERITANCE_NAME"),
        "{report:#}"
    );
    assert_eq!(
        report["native_naming_inputs"][0]["inventory_valid"], false,
        "{report:#}"
    );
}

#[test]
fn naming_structural_facts_share_nested_generic_actuals_as_a_linear_dag() {
    for depth in [3, 6, 9, 18] {
        let mut actual = "Text".to_owned();
        for _ in 0..depth {
            actual = format!("Shape.Box[{actual}]");
        }
        let source = format!(
            r#"module Shape {{public record Box[type U] {{value:U}}}}
module Data[type T] {{public record Row {{id:Text value:T}} public resource Rows of Row {{identity(id) supplied}}}}
world App {{public create Data[{actual}] as data}}
deployment mainDeployment {{create App as application world application store main=backend("postgresql","18") alias Names as mapping}}
renamer Names {{proposal "out.garns"}}"#
        );
        let report = analyze(&source);
        let input = &report["native_naming_inputs"][0];
        assert_eq!(input["inventory_valid"], true, "depth {depth}: {report:#}");
        let facts = input["portable_facts"].as_object().unwrap();
        let edges = facts
            .values()
            .map(|fact| {
                fact["arguments"].as_array().map(Vec::len).unwrap_or(0)
                    + fact["bindings"]
                        .as_object()
                        .map(serde_json::Map::len)
                        .unwrap_or(0)
                    + usize::from(fact["role_owner"].is_string())
            })
            .sum::<usize>();
        let bytes = serde_json::to_vec(input).unwrap().len();
        println!(
            "depth={depth} facts={} edges={edges} bytes={bytes}",
            facts.len()
        );
        assert!(
            facts.len() <= depth + 12,
            "depth {depth}: {} facts",
            facts.len()
        );
        assert!(edges <= 4 * depth + 16, "depth {depth}: {edges} edges");
        assert!(
            bytes <= 2048 * (facts.len() + edges),
            "depth {depth}: {bytes} bytes"
        );
    }
}
