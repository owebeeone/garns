//! Public contracts can prove particular stored defaults without creating a provider.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn check(source: &str) -> Value {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    ApplicationDocuments::parse(&parser, &files)
        .unwrap()
        .check(true, 128)
        .unwrap()
}

#[test]
fn public_json_and_integer_default() {
    let source = "module Values {public type J=Text|list[J]|object[Text,J] public intent Id:Integer public intent Code:Text requires length($) <= 2}
        module Holder[public module S:Values.Surface] {}
        module M[component C:Holder] {record R {
            x:C.S.J default {} y:C.S.J default [] z:C.S.Id default 1
            tags:list[optional[C.S.Code]] default []
        }}";
    let report = check(source);
    assert_eq!(report["exit_code"], 0, "{report}");
}

#[test]
fn optional_clock() {
    let source = "module Values {primitive Stamp {}}
        module M[component S:Values] {type Time=S.Stamp
            signature Clock {function now():Time}
            requires context clock:Clock
            record R {x:optional Time default clock.now()}
        }";
    let report = check(source);
    assert_eq!(report["exit_code"], 0, "{report}");
}

#[test]
fn retain_unproved_defaults() {
    for source in [
        "module M[type T] {record R {x:list[T] default []}}",
        "module M[type T] {record R {x:optional[T] default 1}}",
        "module P {public type J=Text} module M[module S:P.Surface] {record R {x:S.J default []}}",
        "module P {public type J=object[Integer,Text]} module M[module S:P.Surface] {record R {x:S.J default {}}}",
        "module P {public type J=object[Text,Text] requires false} module M[module S:P.Surface] {record R {x:S.J default {}}}",
        "module P {public format F:object[Text,Text] {max_bytes 1} public type J=F} module M[module S:P.Surface] {record R {x:S.J default {}}}",
        "module P {public intent Id:Integer requires $ > 1} module M[module S:P.Surface] {record R {x:S.Id default 1}}",
        "module P {private type J=list[Text]} module M[module S:P.Surface] {record R {x:S.J default []}}",
        "module P {public primitive Stamp {}} module M[component S:P, component U:P] {signature Clock {function now():S.Stamp} requires context clock:Clock record R {x:optional U.Stamp default clock.now()}}",
    ] {
        let report = check(source);
        assert_eq!(report["exit_code"], 3, "{source}: {report}");
        assert!(
            report["dependent_obligations"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["role"] == "field default"),
            "{source}: {report}"
        );
    }
}

#[test]
fn provider_must_admit_contract_and_selected_default() {
    for (definition, valid) in [
        ("type J=object[Text,Text]", true),
        ("type J=object[Text,Text] requires false", false),
        ("type J=object[Integer,Text]", false),
        ("format J:object[Text,Text] {max_bytes 1}", false),
    ] {
        let source = format!(
            "module P {{public type J=object[Text,Text]}} module Supply {{public {definition}}}
             module M[module S:P.Surface] {{record R {{x:S.J default {{}}}}}}
             world W {{create M[Supply] as data}} create W as w build mainBuild {{world w}}"
        );
        let parser = Parser::embedded().unwrap();
        let files = [("main.garns".to_owned(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        for report in [
            docs.check(true, 128).unwrap(),
            docs.analyze("main.garns", 128).unwrap(),
            docs.check(true, 128).unwrap(),
        ] {
            assert_eq!(
                report["exit_code"],
                if valid { 0 } else { 1 },
                "{definition}: {report}"
            );
        }
    }
}

#[test]
fn contract_empty_arms_preserve_symbolic_type_and_unproven_shape() {
    for (kind, literal) in [("list[J]", "[]"), ("object[Text,J]", "{}")] {
        for (ty, status) in [(format!("Text|{kind}"), 0), ("Text".to_owned(), 3)] {
            let report = check(&format!(
                "module V {{public type J={ty}}} module M[module S:V.Surface] {{record R {{x:S.J default {literal}}}}}"
            ));
            assert_eq!(report["exit_code"], status, "{report}");
            let field = report["declarations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|f| f["name"] == "x")
                .unwrap();
            assert!(field["identity"].is_string());
            assert!(field["category"].is_null());
            assert!(field["target"].is_null());
        }
    }
}

#[test]
fn optional_result_proof_still_checks_arguments() {
    let source = "module Values {primitive Stamp {}}
        module M[component S:Values] {type Time=S.Stamp
            signature Clock {function now(i:Integer):Time}
            requires context clock:Clock
            record R {x:optional Time default clock.now(unknown)}
        }";
    let report = check(source);
    assert_eq!(report["exit_code"], 1, "{report}");
    assert!(
        report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "{report}"
    );
}
