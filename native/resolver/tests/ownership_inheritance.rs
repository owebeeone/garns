use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

const CATALOGUE: &str = "module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}";
fn check(source: &str, expected: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let files = [("a".into(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = docs.check(false, 128).unwrap();
    let diagnostics = &report["diagnostics"];
    let codes = diagnostics
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect::<Vec<_>>();
    if let Some(code) = expected {
        assert!(codes.contains(&code), "{source}: {diagnostics}");
    } else {
        assert!(codes.is_empty(), "{source}: {diagnostics}");
        assert_eq!(report["exit_code"], 0, "{source}: {report}");
    }
}

#[test]
fn named_shared_origins() {
    check(
        &format!(
            "{CATALOGUE}create Catalogue[Text] as data module Joined {{public shared inherit data as L public shared inherit data as R type Key=identity[Items]}}"
        ),
        None,
    );
    check(
        &format!(
            "{CATALOGUE}create Catalogue[Text] as data create Catalogue[Text] as other module Joined {{public shared inherit data as L public shared inherit other as R type Key=identity[Items]}}"
        ),
        Some("E_MEMBER"),
    );
}

#[test]
fn shared_protected_access() {
    let base =
        "module Base {protected type Hidden=Text private type Secret=Text} create Base as base ";
    check(
        &format!(
            "{base}module Child {{public shared inherit base public type Exposed=Hidden}} create Child as child module Use {{type T=child.Exposed}}"
        ),
        None,
    );
    check(
        &format!(
            "{base}module Child {{public shared inherit base}} create Child as child module Use {{type T=child.Hidden}}"
        ),
        Some("E_VISIBILITY"),
    );
    check(
        &format!(
            "{base}module Child {{public shared inherit base as Source public type Exposed=Hidden}} create Child as child module Use {{type T=child.Exposed}}"
        ),
        None,
    );
    check(
        &format!("{base}module Child {{public shared inherit base public type Exposed=Secret}}"),
        Some("E_VISIBILITY"),
    );
}

#[test]
fn module_base_in_world() {
    check(
        &format!(
            "{CATALOGUE}world Root inherits Catalogue[Text] as catalogue {{type Key=identity[Items]}} create Root as root build Server {{world root}}"
        ),
        None,
    );
    check(
        &format!(
            "{CATALOGUE}world Root[type Id]; specialize world Root[Text] inherits Catalogue[Text] as catalogue {{type Key=identity[Items]}} create Root[Text] as root"
        ),
        None,
    );
    check("world Root inherits Integer {}", Some("E_BASE"));
}

#[test]
fn bare_base_argument_admission() {
    check(
        "module Base[type T] {} module Bad inherits Base {}",
        Some("E_ARITY"),
    );
    check(
        "module Base[type T] {public type V=T} module Child[type U] inherits Base[U] {} create Child[Text] as x",
        None,
    );
    check(
        "module Base[type T=Text] {public type V=T} module Child inherits Base {} module Needs[type T:Text] {} create Needs[Child.V] as ok",
        None,
    );
}

#[test]
fn named_shared_provider_survives_graph_import() {
    use garns_resolver::resolved_graph::ResolvedGraph;
    let source = "module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}}
        create Data as data module Bridge {public shared inherit data as Left public shared inherit data as Right}
        create Bridge as bridge world Root {record Item {id:Text} resource Items of Item {identity(id) supplied}
        query find(){select {Items as i where exists bridge.Rows e where true}}}
        create Root as root build mainBuild {world root}";
    let parser = Parser::embedded().unwrap();
    let files = [("main".into(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(true, 128).unwrap(),
        docs.analyze("main", 128).unwrap(),
    ] {
        assert_eq!(report["exit_code"], 0, "{}", report["diagnostics"]);
    }
    let graph = docs.checked_graph("main", 128).unwrap().to_json().unwrap();
    assert_eq!(
        ResolvedGraph::from_json(&graph).unwrap().to_json().unwrap(),
        graph
    );
}
