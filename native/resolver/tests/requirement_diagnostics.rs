//! Keep the origin of a rejected requirement or default.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn check(parser: &Parser, source: &str, expected: &str) -> Value {
    let report = ApplicationDocuments::parse(parser, &[("main.garns".into(), source.to_owned())])
        .unwrap()
        .check(false, 128)
        .unwrap();
    let diagnostics = &report["diagnostics"];
    if expected.is_empty() {
        assert_eq!(report["exit_code"], 0, "{report}");
    } else {
        assert_eq!(diagnostics.as_array().unwrap().len(), 1, "{report}");
        assert_eq!(diagnostics[0]["code"], expected, "{report}");
    }
    diagnostics[0].clone()
}

#[test]
fn call_context() {
    let parser = Parser::embedded().unwrap();
    for program in [
        "module P {requires pure function f(x:Integer):Boolean} module F[module M] requires evaluate(M.f(1)) {} create F[P] as x",
        "module A {public predicate Check(x:Integer)=true} concept C[module M] = evaluate(M.Check(1)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x",
    ] {
        check(&parser, program, "E_CONSTANT_UNSUPPORTED");
        check(&parser, &program.replacen("evaluate", "supports", 1), "");
    }
}

#[test]
fn validation_marker() {
    let parser = Parser::embedded().unwrap();
    let program = "module A {public intent B:Text requires length(value)>0}";
    let d = check(&parser, program, "E_NAME");
    assert_eq!(d["column"], program.find("value").unwrap() + 1);
    assert!(
        d["message"]
            .as_str()
            .unwrap()
            .contains("use $ for the validation input")
    );
    check(
        &parser,
        "module A {requires value value:Integer public intent B:Integer requires $>value}",
        "",
    );
    check(
        &parser,
        "module A {public predicate P(value:Text)=length(value)>0}",
        "",
    );
    check(&parser, &program.replace("value", "$"), "");
}

#[test]
fn invalid_field_type() {
    let parser = Parser::embedded().unwrap();
    check(&parser, "module M {record R {field:Integer}}", "");
    check(&parser, "module M {record R {field:Missing(1)}}", "E_NAME");
    check(
        &parser,
        "module M {record R {field:length(\"text\")}}",
        "E_CONSTRAINT_FORM",
    );
}

#[test]
fn single_default_error() {
    let parser = Parser::embedded().unwrap();
    for value in ["[]", "[1]", "\"x\""] {
        let source = format!(
            "alias Choose[type T] = T; specialize[type T,value W:Integer={value}] alias Choose[list[T]] = T;
             module M {{public record Row {{item:Choose[list[Integer]]}}}} export create M as x"
        );
        let repaired = source.replace(&format!("W:Integer={value}"), "W:Integer=1");
        check(&parser, &repaired, "");
        let code = if value == "[]" {
            "E_CONSTANT_INVALID_VALUE"
        } else {
            "E_CONSTANT_OPERAND_TYPE"
        };
        let d = check(&parser, &source, code);
        if value == "[]" {
            assert!(d["message"].as_str().unwrap().contains("scalar"));
        }
        assert_eq!(d["column"], source.find(value).unwrap() + 1);
        assert!(
            d["related"]
                .as_array()
                .unwrap()
                .iter()
                .any(|n| n["declaration"] == "W")
        );
    }
}
