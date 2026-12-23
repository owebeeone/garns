//! Application-level admission must keep instance identity and selected bindings.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn check(text: &str, error: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let files = [("main".into(), text.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = docs.check(false, 128).unwrap();
    let diagnostics = report["diagnostics"].as_array().unwrap();
    let codes: Vec<_> = diagnostics
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert_eq!(
        codes,
        error.into_iter().collect::<Vec<_>>(),
        "{text} {diagnostics:?}"
    );
}

#[test]
fn runtime_inputs_stay_out_of_constant_arguments() {
    let source = "module Inputs {public value Seed {validated:Boolean} requires value supplied:Seed} module App[value S:Inputs.Seed] {} create App[Inputs.supplied] as app";
    check(source, Some("E_CONSTRAINT"));
    check(
        &source.replace("supplied:Seed", "supplied:Text"),
        Some("E_CONSTRAINT"),
    );
}

#[test]
fn component_slots_keep_exact_component_bindings() {
    let source = "module Data {} create Data as first create Data as second
        module Bundle[public component C:Data.Surface] {}
        create Bundle[first] as one create Bundle[second] as two
        module Need[module D:Bundle[first].Surface] {} create Need[one] as good";
    check(source, None);
    check(
        &source.replace("Need[one]", "Need[two]"),
        Some("E_CONSTRAINT"),
    );
    check(
        "module Data {} create Data as original alias Existing=original; module Consumer[component C] {} create Consumer[Existing] as consumer",
        None,
    );
}

#[test]
fn applied_component_surface_preserves_selected_type() {
    let source = "module Data[public type T] {public record Row {id:T} public resource Items of Row {identity(id) supplied}} module Need[component X:Data[Text].Surface] {} create Data[Text] as d create Need[d] as good";
    check(source, None);
    check(
        &source.replace("create Data[Text]", "create Data[Integer]"),
        Some("E_CONSTRAINT"),
    );
}

#[test]
fn external_key_checks_the_requested_signature() {
    let source = "module External {public signature Shape {key:Text} public extern resource Slot {identity Text}} module Need[target S:External.Shape] {} create Need[External.Slot] as good";
    check(source, None);
    for field in [
        "key:Integer",
        "other:Text",
        "key:optional Text",
        "key:Text optional",
    ] {
        check(&source.replace("key:Text", field), Some("E_CONSTRAINT"));
    }
}

#[test]
fn source_surface_checks_key_and_row() {
    let shape = "public record R {id:Text;tag:Text} public source S of R {key(id)}";
    for (provider, valid) in [
        (shape.to_owned(), true),
        (shape.replace("key(id)", "key(tag)"), false),
        (shape.replace("id:Text", "id:Integer"), false),
    ] {
        check(
            &format!(
                "module Contract {{{shape}}} module Provider {{{provider}}} module Need[module M:Contract.Surface] {{}} create Need[Provider] as n"
            ),
            (!valid).then_some("E_CONSTRAINT"),
        );
    }
}

#[test]
fn intent_ancestors_and_bare_value_families() {
    let source = "module D {public intent Positive:Integer requires $>0 public intent More:Positive} module M[type T:D.Positive] {} create M[D.More] as good";
    check(source, None);
    check(
        &source.replace("More:Positive", "More:Integer"),
        Some("E_CONSTRAINT"),
    );
    let family = "module D {public value Pair[type T] {value:T} public intent TextPair=Pair[Text]} module Need[intent S:D.Pair] {} create Need[D.TextPair] as good";
    check(family, None);
    check(
        &family.replace("TextPair=Pair[Text]", "TextPair=Text"),
        Some("E_CONSTRAINT"),
    );
}

#[test]
fn inherited_surface_is_checked_after_family_selection() {
    let source = "module Surface[type V] {public record Row {value:V}} module F[type T]; specialize module F[Text] inherits Surface[Text] {} specialize module F[Integer] inherits Surface[Text] {} module C[module Maker[type V]:Surface[V].Surface,type Value] {create Maker[Value] as selected} create C[F,Text] as good";
    check(source, None);
    check(
        &source.replace("C[F,Text]", "C[F,Integer]"),
        Some("E_FAMILY_RESULT_SURFACE"),
    );
}

#[test]
fn field_modifier_matches_only_an_optional_contract() {
    let source = "module D {public signature Shape {x:optional Text} public record R {use Text as x {optional}}} module Need[type T:D.Shape] {} create Need[D.R] as checked";
    check(source, None);
    check(
        &source.replace("x:optional Text", "x:Text"),
        Some("E_CONSTRAINT"),
    );
    check(&source.replace("x {optional}", "x"), Some("E_CONSTRAINT"));
}

#[test]
fn component_reexport_preserves_alias_guard() {
    let source = "module Data {} create Data as original alias Existing requires evaluate(true) = original; module Consumer[component C] {} create Consumer[Existing] as consumer";
    check(source, None);
    check(
        &source.replace("evaluate(true)", "evaluate(false)"),
        Some("E_TEMPLATE_REQUIREMENT"),
    );
}
