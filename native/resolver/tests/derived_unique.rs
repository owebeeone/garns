//! Runtime declarations share one checker between library and selected visits.
use garns_resolver::resolved_graph::{ApplicationDocuments, ResolvedGraph};
use garns_syntax::Parser;

fn verify(body: &str, error: Option<&str>, graph: bool) {
    let parser = Parser::embedded().unwrap();
    let source =
        format!("world Demo {{ {body} }} create Demo as demo build mainBuild {{ world demo }}");
    let files = [("main.garns".to_owned(), source)];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(false, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        let diagnostics = &report["diagnostics"];
        assert_eq!(report["passed"], error.is_none(), "{body}: {diagnostics}");
        if let Some(code) = error {
            assert!(
                diagnostics
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == code),
                "{body}: {diagnostics}"
            );
        }
    }
    if graph {
        let live = docs.checked_graph("main.garns", 128).unwrap();
        let json = live.to_json().unwrap();
        assert_eq!(
            ResolvedGraph::from_json(&json).unwrap().to_json().unwrap(),
            json
        );
    }
}

const WORLD: &str = "
    intent Code:Text requires length($)<=20
    requires pure function normalize(raw:Text):Text
    record Item {id:Integer code:Code derived folded:Text=normalize(code)}
    resource Items of Item {identity(id) supplied unique(id, folded)}";

#[test]
fn unique_accepts_a_named_pure_calculation_over_a_stored_input() {
    verify(WORLD, None, true);
    verify(
        &WORLD.replace("unique(id, folded)", "unique(folded)"),
        None,
        true,
    );
}

#[test]
fn derived_uniqueness_does_not_change_identity_or_source_keys() {
    verify(
        &WORLD.replace("identity(id)", "identity(folded)"),
        Some("E_MEMBER"),
        false,
    );
    verify(
        &format!("{WORLD} source Input of Item {{key(folded)}}"),
        Some("E_COLLECTION_KEY"),
        false,
    );
    verify(
        &WORLD.replace("id, folded", "folded, folded"),
        Some("E_MEMBER"),
        false,
    );
}

#[test]
fn reject_nonlocal_cyclic_and_unchecked_calculations() {
    for expr in [
        "folded",
        "normalize(folded)",
        "transaction_time()",
        "normalize(other)",
        "normalize(\"constant\")",
    ] {
        let body = WORLD.replace("normalize(code)", expr);
        verify(
            &format!("requires context other:Text {body}"),
            Some("E_MEMBER"),
            false,
        );
    }
    verify(
        &WORLD.replace("normalize(code)", "normalize(id)"),
        Some("E_ARGUMENT_KIND"),
        false,
    );
    verify(
        &WORLD.replace("folded:Text", "folded:Boolean"),
        Some("E_TYPE"),
        false,
    );
}

#[test]
fn a_calculation_does_not_prove_a_join_on_the_input_or_derived_member() {
    let body = WORLD.replace("unique(id, folded)", "unique(folded)");
    for field in ["code", "folded"] {
        verify(
            &format!(
                "{body} query lookup() {{ from Items as a join Items as b on a.code == b.{field} }}"
            ),
            Some("E_COLLECTION_JOIN"),
            false,
        );
    }
}

#[test]
fn reject_non_scalar_results_and_empty_inputs() {
    verify(
        &WORLD
            .replace("):Text", "):list[Text]")
            .replace("folded:Text", "folded:list[Text]"),
        Some("E_MEMBER"),
        false,
    );
    verify(
        &WORLD
            .replace("raw:Text", "")
            .replace("normalize(code)", "normalize()"),
        Some("E_MEMBER"),
        false,
    );
}
