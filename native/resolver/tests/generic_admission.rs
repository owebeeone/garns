//! Selection, substitution and declared conformance at the library boundary.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn check(source: &str, limit: usize, code: Option<&str>) -> Value {
    let p = Parser::embedded().unwrap();
    let docs = ApplicationDocuments::parse(&p, &[("main".into(), source.to_owned())]).unwrap();
    let r = docs.check(false, limit).unwrap();
    let errors = r["diagnostics"].as_array().unwrap();
    if let Some(code) = code {
        assert!(
            errors.iter().any(|d| d["code"] == code),
            "{source} {errors:?}"
        );
    } else {
        assert!(errors.is_empty(), "{source} {errors:?}");
    }
    r
}

#[test]
fn references_enforce_requirements_even_without_brackets() {
    for (kind, body) in [
        ("alias", "=Integer;"),
        ("type", "=Integer"),
        ("intent", ":Integer"),
        ("value", "=Integer"),
        ("record", "{id:Integer}"),
        ("trait", "{id:Integer}"),
    ] {
        for flag in [true, false] {
            let src = format!(
                "module M {{public {kind} Item requires evaluate({flag}) {body} public alias Selected=Item;}} create M as x"
            );
            check(&src, 128, (!flag).then_some("E_TEMPLATE_REQUIREMENT"));
        }
    }
}

#[test]
fn alias_target_failure_needs_a_causal_input() {
    let prefix = "alias Choose[type T] = T; specialize[type T] alias Choose[list[T]] = ";
    let use_site = "; module M {public record Row {item:Choose[list[Text]]}} export create M as x";
    check(&format!("{prefix}T.Missing{use_site}"), 128, None);
    check(
        &format!("{prefix}Text.Missing{use_site}"),
        128,
        Some("E_MEMBER"),
    );
    let literal = r#"alias Literal[value N:Integer] = N; specialize alias Literal[1] = "x"; alias Bad[value P:Integer] = P; alias Choose[value V:Integer] = V; specialize[value V:Integer] alias Choose[V] = Bad[Literal[V]]; module M[value N:Integer] {} export create M[Choose[1]] as x"#;
    check(literal, 128, None);
    check(
        &literal.replace("Literal[V]", "Literal[1]"),
        128,
        Some("E_CONSTANT_OPERAND_TYPE"),
    );
}

#[test]
fn no_implementation_is_independent_of_the_argument() {
    for target in ["Target", "Via"] {
        let src = format!(
            "module Target[type T]; alias Via[type T] = Target[T]; module F[type T] {{}} specialize[type T] module F[T] requires supports({target}[T]) {{}} create F[Text] as x"
        );
        check(&src, 128, Some("E_NO_SPECIALIZATION"));
    }
}

#[test]
fn conformance_includes_resource_identity_and_trait_admission() {
    let resource = "module M {public signature Key {key:Text} public extern resource R conforms Key {identity Text}}";
    check(resource, 128, None);
    check(
        &resource.replace("key:Text", "key:Integer"),
        128,
        Some("E_CONFORMANCE"),
    );
    let record = "module A {public value Pair[type T] {value:T} public intent Actual=Pair[Text] public trait Wrapped[intent S:Pair] {use S as pair} public record Row conforms Wrapped[Actual] {}}";
    check(record, 128, None);
    check(
        &record.replace("Actual=Pair[Text]", "Actual=Text"),
        128,
        Some("E_CONSTRAINT"),
    );
}

#[test]
fn finite_substitution_uses_configured_depth() {
    let source = "module C[value N:Integer]; specialize module C[0] {public type T = Integer} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} module Need[type V:Integer] {} create Need[C[33].T] as k";
    check(source, 128, None);
    check(source, 8, Some("E_ALIAS_LIMIT"));
}

#[test]
fn external_identity_cannot_supply_other_signature_fields() {
    for fields in [
        "other:Text",
        "key:Text;other:Text",
        "other:Text;key:Text",
        "key:Text optional",
    ] {
        let source = format!(
            "module M {{public signature Key {{{fields}}} public extern resource R conforms Key {{identity Text}}}}"
        );
        check(&source, 128, Some("E_CONFORMANCE"));
    }
}
