//! The same Boolean check must run in library and selected application analysis.
use garns_resolver::resolved_graph::{
    ApplicationDocuments, ResolvedGraph, resolve_application_program,
};
use garns_syntax::Parser;

fn app(guard: &str) -> String {
    format!(
        r#"world W {{
        public enum State {{candidate, released}}
        public enum Other {{candidate, released}}
        public intent Count: Integer requires $ >= 0
        public record Item {{ id: Text state: State used: Count limit: Count }}
        public resource Items of Item {{identity(id) supplied}}
        public record Member {{ id: Text item: identity[Items] label: optional[Text] }}
        public resource Members of Member {{identity(id) supplied}}
        public operation submit(item: identity[Items], member: identity[Members], amount: Count, flag: Boolean) {{
            require {{ {guard} }}
            effects {{ set item {{state = State.released}} }}
        }}
    }} create W as w build mainBuild {{world w}}"#
    )
}

fn verify(source: &str, error: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for r in [
        docs.check(false, 128).unwrap(),
        docs.check(true, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        let errors = r["diagnostics"].as_array().unwrap();
        if let Some(code) = error {
            assert!(
                errors.iter().any(|e| e["code"] == code),
                "{source}: {errors:?}"
            );
        } else {
            assert_eq!(r["passed"], true, "{source}: {r}");
            assert!(errors.is_empty(), "{source}: {errors:?}");
        }
    }
    if error.is_none() {
        let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
        let json = graph.to_json().unwrap();
        assert!(json.contains("require_section"));
        assert_eq!(
            ResolvedGraph::from_json(&json).unwrap().to_json().unwrap(),
            json
        );
    }
}

const HAS: &str = "exists Members m where m.item == item";

#[test]
fn guards() {
    for condition in [
        "true; flag",
        "exists Items i where i == item",
        "member.item.used + amount <= item.limit",
        "item.state == State.candidate",
        "item.used <= item.limit",
        "not exists Members n where n.item == item and (n.label == null or exists Members f where f.item == n.item)",
    ] {
        verify(&app(&format!("{HAS}; {condition}")), None);
    }
}

#[test]
fn invalid_guards() {
    for (condition, code) in [
        ("true; 1", "E_TYPE"),
        ("item.used", "E_TYPE"),
        ("item.state == Other.candidate", "E_TYPE"),
        ("member == item", "E_TYPE"),
        ("item < item", "E_TYPE"),
        ("item.state > State.candidate", "E_TYPE"),
        ("item.absent == 1", "E_MEMBER"),
        ("exists Members m where m.item == member", "E_TYPE"),
        ("exists Members m where m.label", "E_TYPE"),
        ("exists Members item where true", "E_DUPLICATE"),
        ("exists Members m where true; m.item == item", "E_NAME"),
    ] {
        verify(&app(&format!("{HAS}; {condition}")), Some(code));
    }
}

#[test]
fn component_contract_supplies_the_field_type() {
    let source = r#"
        module Ledger {
            public record Balance { id: Text spent: Integer limit: Integer }
            public resource Balances of Balance {identity(id) supplied}
        }
        module Client[component L: Ledger] {
            public record Entry { id: Text account: identity[L.Balances] cost: Integer }
            public resource Entries of Entry { identity(id) supplied }
            public operation post(entry: identity[Entries]) {
                require { entry.account.spent + entry.cost <= entry.account.limit }
                effects { set entry {cost = 0} }
            }
        }
        world W { public create Ledger as ledger public create Client[ledger] as client }
        create W as w build mainBuild {world w}
    "#;
    verify(source, None);
    verify(
        &source.replace("account.limit", "account.unknown"),
        Some("E_MEMBER"),
    );
}

#[test]
fn guard_alias_must_remain_bound_on_import() {
    let files = [("main.garns".to_owned(), app(HAS))];
    let parser = Parser::embedded().unwrap();
    let graph = resolve_application_program(&parser, &files, "main.garns", 128).unwrap();
    let mut graph: serde_json::Value = serde_json::from_str(&graph.to_json().unwrap()).unwrap();
    let tokens = graph["nodes"].as_object_mut().unwrap();
    let alias = tokens
        .values_mut()
        .filter(|n| n["text"] == "m")
        .max_by_key(|n| n["origin"]["start"].as_u64())
        .unwrap();
    alias["text"] = "unbound".into();
    assert!(ResolvedGraph::from_json(&graph.to_string()).is_err());
}

#[test]
fn different_units_are_not_interchangeable() {
    let source = app(&format!("{HAS}; item.used + amount <= item.limit"))
        .replace(
            "public intent Count",
            "public intent Duration: Integer requires $ >= 0 public intent Count",
        )
        .replace("amount: Count", "amount: Duration");
    verify(&source, Some("E_TYPE"));
}

#[test]
fn simple_insert_checks_all_preconditions_before_effects() {
    let source = r#"module D {
        public record Row { id: Text n: Integer }
        public resource Rows of Row { identity(id) supplied }
        public operation store(n: Integer) {
            require { true; n >= 0 }
            effects { new Rows { id = "x", n = n } }
        }
    }
    world W { public create D as data }
    create W as w build mainBuild { world w }"#;
    verify(source, None);
    verify(&source.replace("true;", "42;"), Some("E_TYPE"));
    verify(&source.replace("n = n", "n = unknown"), Some("E_NAME"));
}

#[test]
fn conditionals_and_keyless_existence_retain_checked_reads() {
    let source = app(HAS).replace(
        "set item {state = State.released}",
        "if item.state == State.candidate { set item {state = State.released} }",
    );
    verify(&source, None);
    verify(
        &source
            .replace(
                "public resource Members of Member {identity(id) supplied}",
                "public keyless resource Members of Member {}",
            )
            .replace("member: identity[Members], ", ""),
        None,
    );
}
