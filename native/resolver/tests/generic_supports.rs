//! supports only needs the signature of a callable. Its result is never executed.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use serde_json::Value;

fn reports(parser: &Parser, source: &str) -> [Value; 2] {
    applied(parser, source, "P")
}

fn applied(parser: &Parser, source: &str, actual: &str) -> [Value; 2] {
    let source = format!(
        "{source}\nworld App {{public create F[{actual}] as x}} create App as app build mainBuild {{world app}}"
    );
    let docs = ApplicationDocuments::parse(parser, &[("main".into(), source)]).unwrap();
    [
        docs.check(false, 128).unwrap(),
        docs.analyze("main", 128).unwrap(),
    ]
}

fn choice(parser: &Parser, provider: &str, probe: &str, viable: bool) {
    let source = format!(
        "{provider}\nmodule F[module M] {{}}\nspecialize[module M] module F[M] requires supports({probe}) {{}}"
    );
    for report in reports(parser, &source) {
        assert_eq!(
            report["exit_code"], 0,
            "{source}: {} {}",
            report["diagnostics"], report["dependent_obligations"]
        );
        let choices = report["template_applications"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|app| app["family"]["name"] == "F")
            .map(|app| app["selected"]["line"].as_u64().unwrap())
            .collect::<Vec<_>>();
        assert!(
            !choices.is_empty()
                && choices
                    .iter()
                    .all(|line| *line == if viable { 3 } else { 2 }),
            "{source}: {choices:?}"
        );
    }
}

#[test]
fn predicate_signature_uses_names_and_positions() {
    let parser = Parser::embedded().unwrap();
    let provider = "module P {public predicate check(x:Integer,y:Text)=true}";
    for (args, ok) in [
        (r#"1,"ok""#, true),
        (r#"1,y="ok""#, true),
        (r#"y="ok",1"#, true),
        (r#"1/0,y="ok""#, true),
        (r#"Integer,y="ok""#, false),
        (r#"y="ok",x=1"#, true),
        (r#"y=1,x="bad""#, false),
        (r#"wrong=1,y="ok""#, false),
        ("x=1,x=2", false),
        ("1,x=2", false),
        ("", false),
        ("1", false),
    ] {
        choice(&parser, provider, &format!("M.check({args})"), ok);
    }
    let source = format!(
        "{provider} concept C[module M]=supports(M.check(y=\"ok\",x=1)) module F[module M] requires evaluate(C[M]) {{}}"
    );
    for report in reports(&parser, &source) {
        assert_eq!(report["exit_code"], 0, "{}", report["diagnostics"]);
    }
}

#[test]
fn nested_application_and_alias_defer_until_the_receiver_is_known() {
    let parser = Parser::embedded().unwrap();
    let provider = "module P {public module Inner[type T] {} public alias Make[type T]=Inner[T];}";
    for name in ["Inner", "Make"] {
        choice(&parser, provider, &format!("M.{name}[Integer]"), true);
        choice(&parser, provider, &format!("M.{name}[Integer,Text]"), false);
    }
}

#[test]
fn callable_result_and_declared_value_participate_in_boolean_validity() {
    let parser = Parser::embedded().unwrap();
    let provider = "module P {requires pure function f(x:Integer):Boolean requires value flag:Boolean public signature S {function f(x:Integer):Boolean} public predicate check(x:Integer)=true}";
    for probe in [
        "M.f(1)",
        "M.f(1) and M.flag",
        "not M.flag",
        "M.S.f(1)",
        "M.check(1) and true",
    ] {
        choice(&parser, provider, probe, true);
    }
    choice(&parser, provider, r#"M.f("wrong")"#, false);
    choice(
        &parser,
        "module P {requires pure function f(x:Boolean):Boolean requires value flag:Boolean}",
        "M.f(M.f(M.flag))",
        true,
    );
    choice(
        &parser,
        "module P {requires pure function f(x:Integer):Text}",
        "M.f(1) and true",
        false,
    );
}

#[test]
fn probe_dependencies_do_not_hide_independent_failures() {
    let parser = Parser::embedded().unwrap();
    let dependent = "module Empty {} module Provider[module R] {public predicate check(x:R.Missing)=true}\nmodule F[module M] {}\nspecialize[module M] module F[M] requires supports(M.check(1)) {}";
    for report in applied(&parser, dependent, "Provider[Empty]") {
        assert_eq!(report["exit_code"], 0, "{}", report["diagnostics"]);
        assert!(
            report["template_applications"]
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a["family"]["name"] == "F" && a["selected"]["line"] == 2)
        );
    }
    for (declaration, probe, expected) in [
        (
            "public predicate check(x:R.Missing,y:Unknown)=true",
            "M.check(1,1)",
            "E_NAME",
        ),
        (
            "requires pure function check(x:R.Missing):Unknown",
            "M.check(1)",
            "E_NAME",
        ),
        (
            "public predicate check(x:Integer,y:Unknown)=true",
            "M.check()",
            "E_NAME",
        ),
        (
            "public predicate check(x:Empty.Missing)=true",
            "M.check(1)",
            "E_MEMBER",
        ),
        (
            "public predicate check(x:Integer)=true",
            r#"M.check(1+"x")"#,
            "E_CONSTANT_OPERAND_TYPE",
        ),
        (
            "public predicate check(x:Integer)=true",
            "M.missing(Unknown)",
            "E_NAME",
        ),
    ] {
        let source = format!(
            "module Empty {{}} module Provider[module R] {{{declaration}}} module F[module M] {{}} specialize[module M] module F[M] requires supports({probe}) {{}}"
        );
        for report in applied(&parser, &source, "Provider[Empty]") {
            let errors = report["diagnostics"].as_array().unwrap();
            assert!(
                errors.iter().any(|d| d["code"] == expected),
                "{source} {} {errors:?}",
                report["mode"]
            );
        }
    }
}

#[test]
fn a_record_declaration_is_not_an_instance_of_that_record() {
    let parser = Parser::embedded().unwrap();
    let provider = "module P {public record R {x:Text} requires value item:R public predicate check(x:R)=true}";
    choice(&parser, provider, "M.check(M.R)", false);
    choice(&parser, provider, "M.check(M.item)", true);
    choice(&parser, provider, "M.check(x=(M.R))", false);
    choice(&parser, provider, "M.check(x=(M.item))", true);
    let structural = "module P {public signature Shape {x:Text} public record R {x:Text} public record S {x:Integer} requires value v:R requires value wrong:S public predicate check(x:Shape)=true}";
    choice(&parser, structural, "M.check(M.v)", true);
    choice(&parser, structural, "M.check(M.R)", false);
    choice(&parser, structural, "M.check(M.wrong)", false);
}

#[test]
fn selected_schema_error_survives_alias_member_and_call_probes() {
    let parser = Parser::embedded().unwrap();
    for target in ["Broken", "Forward"] {
        for suffix in [
            "",
            ".Good",
            ".check(1)",
            ".check(1) and true",
            ".flag and true",
        ] {
            let source = format!(
                "module Broken[type T] {{public type Item=T.Missing public type Good=Text requires value flag:Boolean public predicate check(x:Integer)=true}} alias Forward[type T]=Broken[T]; module F[type T] {{}} specialize[type T] module F[T] requires supports({target}[T]{suffix}) {{}}"
            );
            for report in applied(&parser, &source, "Integer") {
                let errors = report["diagnostics"].as_array().unwrap();
                assert!(
                    errors.iter().any(|d| d["code"] == "E_MEMBER"
                        && d["message"].as_str().unwrap().contains("Missing")),
                    "{source}: {} {errors:?}",
                    report["mode"]
                );
            }
        }
    }
}
