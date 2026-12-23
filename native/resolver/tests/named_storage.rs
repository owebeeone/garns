use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;

const DATA: &str = "module Base[type T] {public record Row {id:T} public resource Rows of Row {identity(id) supplied}}";
fn examine(source: &str, analyze: bool, expected: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let files = [("main".into(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = if analyze {
        docs.analyze("main", 128)
    } else {
        docs.check(false, 128)
    }
    .unwrap();
    let diagnostics = report["diagnostics"].as_array().unwrap();
    if let Some(code) = expected {
        assert!(
            diagnostics.iter().any(|d| d["code"] == code),
            "{source} {diagnostics:?}"
        );
    } else {
        assert!(diagnostics.is_empty(), "{source} {diagnostics:?}");
        if analyze {
            let graph = docs.checked_graph("main", 128).unwrap().to_json().unwrap();
            assert_eq!(
                ResolvedGraph::from_json(&graph).unwrap().to_json().unwrap(),
                graph
            );
        }
    }
}
#[test]
fn metadata() {
    for (value, expected) in [
        ("prefix", None),
        ("Tag[\"a\"]", None),
        ("Tag", Some("E_ARITY")),
        ("Tag[1]", Some("E_CONSTANT_OPERAND_TYPE")),
        ("prefix[1]", Some("E_ARITY")),
        ("Integer", Some("E_TARGET_MODULE")),
        ("missing", Some("E_NAME")),
        ("x", Some("E_TARGET_MODULE")),
    ] {
        examine(
            &format!(
                "module prefix {{}} module Tag[value N:Text] {{}} create prefix as x export create prefix as y target_scope {value}"
            ),
            false,
            expected,
        );
    }
    examine(
        "module prefix {} module Data[type T] {create prefix as x target_scope T} export create Data[Integer] as selected",
        false,
        Some("E_TARGET_MODULE"),
    );
    examine(
        "module prefix {} module Data[module T] {create prefix as x target_scope T} export create Data[prefix] as selected",
        false,
        None,
    );
    examine(
        "module Tag[value N:Text] {} module Data[value T:Text] {record Row {id:Text} resource Rows of Row target_name Tag[T] {identity(id) supplied}} export create Data[\"name\"] as selected",
        false,
        None,
    );
}
#[test]
fn named() {
    for path in ["data.contacts.Rows", "data.accounts.Rows"] {
        let source = format!(
            "{DATA} module Both inherits Base[Text] as contacts, Base[Integer] as accounts {{}} world W {{public create Both as data public query read() {{select {{{path}}}}}}} create W as app build mainBuild {{world app}}"
        );
        examine(&source, false, None);
        examine(&source, true, None);
    }
}
#[test]
fn inherited_alias_keeps_one_inverse_per_owner() {
    examine("module ParentData {public record Parent {id:Text} public resource Parents of Parent {identity(id) supplied}}
    module ChildData[public component P:ParentData.Surface] {
        public record Child {id:Text parent:optional identity[P.Parents] inverse children deletion cascade}
        public resource Children of Child {identity(id) supplied}
    }
    module Derived[component P:ParentData.Surface] inherits ChildData[P] as childData {}
    module Pair {
        public create ParentData as parents
        public query read(p:identity[parents.Parents]) {select {p.children}}
        public create Derived[parents] as children
    }
    create Pair as first create Pair as second",false,None);
}

#[test]
fn bound_storage_requires_distinct_names() {
    for (base, code) in [
        ("Base[Text] {}", "E_INHERITANCE_NAME"),
        ("Nested {}", "E_INHERITANCE_NAME"),
        ("Base[Text] as Rows {}", "E_INHERITANCE_ALIAS"),
        (
            "Base[Text] as X, Base[Integer] as X {}",
            "E_INHERITANCE_ALIAS",
        ),
        (
            "Base[Text] as X {public create Base[Integer] as X}",
            "E_INHERITANCE_ALIAS",
        ),
    ] {
        let source = format!(
            "{DATA} module Nested {{public create Base[Text] as child}} module Both inherits {base} world W {{public create Both as data}} create W as app build mainBuild {{world app}}"
        );
        for analyze in [false, true] {
            examine(&source, analyze, Some(code));
        }
    }
    examine(
        "module A {public type Label=Text} module B inherits A {} world W {public create B as data} create W as app build mainBuild {world app}",
        true,
        None,
    );
}

#[test]
fn diamond_keeps_one_bound_origin_in_each_creation() {
    for name in ["Rows", "left.base.Rows", "right.base.Rows"] {
        let source = format!(
            "{DATA} module L inherits Base[Text] as base {{}} module R inherits Base[Text] as base {{}} module Both inherits L as left, R as right {{}} world W {{public create Both as data public query read() {{select {{data.{name}}}}}}} create W as app build mainBuild {{world app}}"
        );
        examine(&source, true, None);
        if name == "Rows" {
            examine(
                &source.replace(
                    "module R inherits Base[Text]",
                    "module R inherits Base[Integer]",
                ),
                true,
                Some("E_AMBIGUOUS"),
            );
        }
    }
}

#[test]
fn hidden_unnamed_storage_has_one_diagnostic_at_the_inheritance_edge() {
    let parser = Parser::embedded().unwrap();
    let source = "module Base[type Id] {record Row {id:Id} private resource Hidden of Row {identity(id) supplied}}
        module Data[type Id] inherits Base[Id] {}
        world App {public create Data[Text] as a public create Data[Integer] as b}
        deployment mainDeployment {
            create App as app world app store main=backend(\"postgresql\",\"18\")
            import \"names.garns\" as Mapping select {Names}
        }";
    let files = [
        ("main.garns".into(), source.to_owned()),
        (
            "names.garns".into(),
            "export renamer Names {proposal \"names.proposed.garns\"}".to_owned(),
        ),
    ];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = docs.analyze("main.garns", 128).unwrap();
    assert_eq!(report["diagnostics"].as_array().unwrap().len(), 1);
    assert_eq!(report["diagnostics"][0]["code"], "E_INHERITANCE_NAME");
    assert_eq!(report["diagnostics"][0]["line"], 2);
    assert!(report["renamer_proposals"].as_array().unwrap().is_empty());
}

#[test]
fn a_base_label_does_not_shadow_the_definition_in_its_header() {
    let source = format!(
        "{DATA} module D inherits Base[Text] as Base {{}} world W {{public create D as data public query read() {{select {{data.Base.Rows}}}}}} create W as app build mainBuild {{world app}}"
    );
    examine(&source, false, None);
    examine(&source, true, None);
}

#[test]
fn nested_type_argument_resolves_before_base_labels() {
    let source = format!(
        "{DATA} module Types {{public type Label=Text}} module D inherits Base[Types.Label] as Types {{}} world W {{public create D as data public query read() {{select {{data.Types.Rows}}}}}} create W as app build mainBuild {{world app}}"
    );
    examine(&source, false, None);
    examine(&source, true, None);
}

#[test]
fn alias_to_resource_contributes_storage() {
    let source = format!(
        "{DATA} create Base[Text] as globalData module Holder {{public alias globalData.Rows as provided}} module Both inherits Holder {{}} world W {{public create Both as data}} deployment mainDeployment {{create W as app world app store main=backend(\"postgresql\",\"18\")}}"
    );
    examine(&source, false, Some("E_INHERITANCE_NAME"));
    examine(&source, true, Some("E_INHERITANCE_NAME"));
}

#[test]
fn inherited_address_is_independent_of_query_path() {
    let parser = Parser::embedded().unwrap();
    let mut names = "export renamer Names {proposal \"names.proposed.garns\"}".to_owned();
    for (step, name) in ["x.first", "x.first", "y.second"].into_iter().enumerate() {
        let source = format!(
            "{DATA} module L inherits Base[Text] as first {{}} module R inherits Base[Text] as second {{}} module Both inherits L as x, R as y {{}} world W {{public create Both as data public query read() {{select {{data.{name}.Rows}}}}}} deployment mainDeployment {{create W as app world app store main=backend(\"postgresql\",\"18\") import \"names.garns\" as Mapping select {{Names}}}}"
        );
        let files = [
            ("main.garns".into(), source),
            ("names.garns".into(), names.clone()),
        ];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let report = docs.analyze("main.garns", 128).unwrap();
        let proposal = &report["renamer_proposals"][0];
        assert_eq!(proposal["entries"].as_array().unwrap().len(), 2);
        assert_eq!(
            proposal["entries"][0]["path"],
            "mainDeployment.app.data.x.first.Rows"
        );
        if step == 0 {
            names = proposal["text"]
                .as_str()
                .unwrap()
                .replacen("state proposed", "state accepted", 1)
                .replace("state unmapped", "state resolved");
            continue;
        }
        assert_eq!(report["complete"], true, "{}", report["diagnostics"]);
        assert_eq!(
            report["reference_inventory"][0]["selection"]["path"],
            serde_json::json!(["app", "data", "x", "first", "Rows"])
        );
        let live = docs.checked_graph("main.garns", 128).unwrap();
        let graph = live.to_json().unwrap();
        let imported = ResolvedGraph::from_json(&graph).unwrap();
        assert_eq!(imported.to_json().unwrap(), graph);
        for view in [live, imported] {
            let world = view.worlds().next().unwrap();
            let paths = world
                .declarations()
                .unwrap()
                .filter(|d| d.name() == "Rows")
                .map(|d| d.path().join("."))
                .collect::<Vec<_>>();
            assert_eq!(paths, ["app.data.x.first.Rows"]);
        }
    }
}

#[test]
fn deployment_renamers_compare_selected_symbols_before_store_validation() {
    let parser = Parser::embedded().unwrap();
    for (selection, ambiguous) in [
        ("A as First, A as Second", false),
        ("A, B", true),
        ("B, A", true),
    ] {
        for store in ["", "store main=backend(\"postgresql\",\"18\")"] {
            let files = [
                (
                    "main.garns".into(),
                    format!(
                        "world App {{}} create App as app deployment mainDeployment {{ world app {store} import \"names.garns\" as Mapping select {{{selection}}} }}"
                    ),
                ),
                (
                    "names.garns".into(),
                    "export renamer A {proposal \"a.out\"} export renamer B {proposal \"b.out\"}"
                        .to_owned(),
                ),
            ];
            let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
            let report = docs.analyze("main.garns", 128).unwrap();
            let errors = report["diagnostics"].as_array().unwrap();
            let proposals = report["renamer_proposals"].as_array().unwrap();
            if ambiguous {
                assert_eq!(errors.len(), 1, "{report}");
                assert_eq!(errors[0]["code"], "E_RENAMER_AMBIGUOUS");
                assert!(proposals.is_empty());
            } else if store.is_empty() {
                assert_eq!(errors[0]["code"], "E_RENAMER_BACKEND");
            } else {
                assert!(errors.is_empty(), "{report}");
                assert_eq!(proposals.len(), 1);
            }
        }
    }
}

#[test]
fn invalid_mapping_inputs_do_not_cascade_through_collision_checks() {
    let parser = Parser::embedded().unwrap();
    let source = format!(
        "{DATA} world W {{public create Base[Text] as data}} deployment mainDeployment {{create W as app world app store main=backend(\"postgresql\",\"18\") import \"names.garns\" as Mapping select {{Names}}}}"
    );
    let run = |names: &str| {
        let files = [
            ("main.garns".into(), source.clone()),
            ("names.garns".into(), names.to_string()),
        ];
        ApplicationDocuments::parse(&parser, &files)
            .unwrap()
            .analyze("main.garns", 128)
            .unwrap()
    };
    let report = run("export renamer Names {proposal \"names.out\"}");
    let names = report["renamer_proposals"][0]["text"]
        .as_str()
        .unwrap()
        .replacen("state proposed", "state accepted", 1)
        .replace("state unmapped", "state resolved");
    let first = names.find("    rename ").unwrap();
    let end = first + names[first..].find("    }").unwrap() + 5;
    let mut duplicate = names.to_string();
    duplicate.insert_str(first, &names[first..end]);
    for (text, code) in [
        (duplicate, "E_RENAMER_DUPLICATE"),
        (
            names.replace("backend postgresql", "backend sqlite"),
            "E_RENAMER_BACKEND",
        ),
    ] {
        let result = run(&text);
        let ds = result["diagnostics"].as_array().unwrap();
        assert_eq!(ds.len(), 1, "{ds:?}");
        assert_eq!(ds[0]["code"], code);
        assert!(
            result["renamer_proposals"]
                .as_array()
                .unwrap()
                .iter()
                .all(|p| p["writable"] == false && p["naming_valid"] == false)
        );
    }
}
