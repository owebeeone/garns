//! Proving the kind of a generic type does not bind a concrete component.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn check(text: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), text.to_owned())];
    ApplicationDocuments::parse(&parser, &files)
        .unwrap()
        .check(true, 128)
        .unwrap()
}

#[test]
fn signatures_and_fields_need_only_a_type_domain() {
    let r = check(
        "module M[type T, target K:resource] {signature Hooks {function get():optional[T]} record Row {item:optional T other:list[optional[T]] keyId:identity[K]}}",
    );
    assert_eq!(r["exit_code"], 0, "{r}");
}

#[test]
fn nested_public_contracts_prove_only_their_declared_members() {
    let r = check(
        "module Values {public intent Code:Text public type Json=Text|Integer}
       module Holder[public module S:Values.Surface] {}
       module M[component C:Holder] {record R {x:C.S.Code y:optional[object[Text,C.S.Json]]}}",
    );
    assert_eq!(r["exit_code"], 0, "{r}");
}

#[test]
fn preserve_open_alias_default_and_unpromised_member_obligations() {
    for text in [
        "module M {type Value[type T]=optional[T]}",
        "module M[type T] {type Value=optional[T]}",
        "module M[type T] {record R {x:optional[T] default null}}",
        "module M[module S] {record R {x:S.Extra}}",
        "module P {private type Hidden=Text} module M[component S:P] {record R {x:S.Hidden}}",
        "module P {} module M[module S:P.Surface] {record R {x:list[S.Extra]}}",
        "module M[target R] {record Row {x:identity[R]}}",
        "module P[type T] {public type X=Text} specialize module P[Integer] {} module M[component S:P] {record R {x:S.X}}",
    ] {
        let r = check(text);
        assert_eq!(r["exit_code"], 3, "{text}: {r}");
    }
}

#[test]
fn selected_applications_recheck_actual_targets() {
    let text = "module P {public record Row {id:Text} public resource Items of Row {identity(id) supplied}}
        module M[component S:P] {public record Entry {x:set[identity[S.Items]]}}
        world Demo {create P as p create M[p] as m}
        create Demo as demo build mainBuild {world demo}";
    for (source, expected) in [
        (text.to_owned(), 0),
        (
            text.replace(
                "resource Items of Row {identity(id) supplied}",
                "keyless resource Items of Row {}",
            ),
            1,
        ),
    ] {
        let parser = Parser::embedded().unwrap();
        let files = [("main.garns".to_owned(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(true, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
        ] {
            assert_eq!(report["passed"], expected == 0, "{}", report["diagnostics"]);
            assert_eq!(
                report["complete"],
                expected == 0,
                "{}",
                report["dependent_obligations"]
            );
            if expected == 1 {
                assert!(
                    report["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["code"] == "E_CONSTRAINT"),
                    "{report}"
                );
            }
        }
    }
}

#[test]
fn checked_relationship_shapes_and_plain_local_type_names() {
    let text = "module Schema {public primitive Time {} public record R {id:Integer} public resource Rows of R {identity(id) supplied}}
        module M[component S:Schema] {type Stamp=S.Time record R {
            identity a:S.Rows
            identity b:optional S.Rows
            identity c:optional[identity[S.Rows]]
            t:optional Stamp
        }}";
    let r = check(text);
    assert_eq!(r["exit_code"], 0, "{r}");
    for change in ["S.Time", "S.Unknown", "list[S.Rows]"] {
        let r = check(&text.replace("a:S.Rows", &format!("a:{change}")));
        assert_ne!(r["exit_code"], 0, "{r}");
    }
}

#[test]
fn proving_a_member_preserves_the_symbolic_reference() {
    let report = check(
        "module P {public type Code=Text} module M[module S:P.Surface] {record R {x:S.Code}}",
    );
    assert_eq!(report["exit_code"], 0, "{report}");
    let field = report["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["name"] == "x")
        .unwrap();
    assert!(field["identity"].is_string());
    assert!(field["target"].is_null());
    assert!(field["category"].is_null());
}

#[test]
fn public_record_of_a_fixed_family_requires_the_exact_argument_contract() {
    let text = "module Values {public type Code=Text}
        module Other {public type Code=Text}
        module Holder[module A:Values.Surface] {public record Item {value:A.Code}}
        module Consumer[module S:Values.Surface] {record Row {x:Holder[S].Item}}";
    let r = check(text);
    assert_eq!(r["exit_code"], 0, "{r}");
    for source in [
        text.replace("S:Values.Surface", "S:Other.Surface"),
        text.replace("S:Values.Surface", "S"),
        text.replace("public record Item", "private record Item"),
        text.replace("Holder[S].Item", "Holder[S].Missing"),
        text.replace(
            "] {public record Item",
            "] requires supports(A.Code) {public record Item",
        ),
        format!("{text} specialize module Holder[Values] {{}}"),
    ] {
        let r = check(&source);
        assert_eq!(r["exit_code"], 3, "{source}: {r}");
    }
}

#[test]
fn generic_inverse_requires_an_identity_after_optional_wrappers() {
    for ty in [
        "T",
        "optional[T]",
        "optional[optional[T]]",
        "list[T]",
        "optional[list[T]]",
    ] {
        let text = format!("module M[type T] {{record R {{x:{ty} inverse items}}}}");
        let report = check(&text);
        if ty.contains("list") {
            assert!(
                report["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == "E_INVERSE_ROLE"),
                "{ty}: {report}"
            );
        } else {
            assert_eq!(report["exit_code"], 3, "{ty}: {report}");
        }
    }
    let proved =
        check("module M[target K:resource] {record R {x:optional[identity[K]] inverse items}}");
    assert_eq!(proved["exit_code"], 0, "{proved}");
}

#[test]
fn optional_relationship_shorthand_applies_only_at_the_outer_constructor() {
    let prefix =
        "module D {public record R {id:Integer} public resource Rows of R {identity(id) supplied}}";
    for (ty, valid) in [
        ("optional[A.Rows]", true),
        ("optional[identity[A.Rows]]", true),
        ("optional[optional[identity[A.Rows]]]", true),
        ("optional[optional[A.Rows]]", false),
    ] {
        let def =
            format!("{prefix} module M[component A:D] {{public record E {{identity e:{ty}}}}}");
        let open = check(&def);
        assert_eq!(open["exit_code"], if valid { 0 } else { 3 }, "{ty}: {open}");
        let source = format!(
            "{def} world W {{create D as d create M[d] as m}} create W as w build mainBuild {{world w}}"
        );
        let parser = Parser::embedded().unwrap();
        let files = [("main.garns".to_owned(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for r in [
            docs.check(true, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
        ] {
            assert_eq!(r["passed"], valid, "{ty}: {}", r["diagnostics"]);
            if !valid {
                assert!(
                    r["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["code"] == "E_ARGUMENT_KIND"),
                    "{ty}: {}",
                    r["diagnostics"]
                );
            }
        }
    }
}
