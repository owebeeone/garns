//! Target-scope metadata is checked by the actual native creation producer.
use garns_resolver::application_report::check_documents;
use garns_syntax::Parser;
use serde_json::{Value, json};
fn check(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let documents = vec![(
        "attachments.garns".into(),
        parser
            .parse(source)
            .unwrap_or_else(|_| panic!("synthetic source must parse"))
            .0,
    )];
    check_documents(&parser, &documents, 128)
}
#[test]
fn scoped_creations_accept_module_definitions_and_reject_other_targets() {
    let valid = check(
        "module Meta[type T] {} module Leaf {} module Parent {create Leaf as child target_scope Meta[Integer]} create Parent as parent target_scope Meta[Text]",
    );
    assert_eq!(valid["diagnostics"], json!([]), "{valid}");
    assert_eq!(valid["complete"], true);
    for source in [
        "module Leaf {} create Leaf as bad target_scope Integer",
        "module Meta {} create Meta as provider module Leaf {} create Leaf as bad target_scope provider",
        "world Wrong {} module Leaf {} create Leaf as bad target_scope Wrong",
    ] {
        let invalid = check(source);
        assert!(
            invalid["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == "E_TARGET_MODULE"),
            "{invalid}"
        );
        assert_eq!(invalid["complete"], false);
    }
}
