use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn check(text: &str, error: Option<&str>) -> serde_json::Value {
    let parser = Parser::embedded().unwrap();
    let files = [("main".into(), text.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let report = docs.check(true, 128).unwrap();
    let codes: Vec<_> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert_eq!(
        codes,
        error.into_iter().collect::<Vec<_>>(),
        "{text} {report}"
    );
    report
}

#[test]
fn accepts_record_shapes() {
    let prefix = "module D {public record Empty {} public record R {x:Text} public record Box[type T] {v:T} public alias Name=R; public type Other=R public value V {x:Text} public value W=R public type Items=list[Text] public intent I:Text} module Need[type T:{}] {}";
    for arg in ["{}", "D.Empty", "D.R", "D.Box[Text]", "D.Name", "D.Other"] {
        check(&format!("{prefix} create Need[{arg}] as x"), None);
    }
    for arg in ["Text", "list[Text]", "D.V", "D.W", "D.Items", "D.I"] {
        check(
            &format!("{prefix} create Need[{arg}] as x"),
            Some("E_CONSTRAINT"),
        );
    }
    for arg in ["D", "1", "D.Box"] {
        check(
            &format!("{prefix} create Need[{arg}] as x"),
            Some("E_ARGUMENT_KIND"),
        );
    }
}

#[test]
fn context_and_defaults() {
    for text in [
        "module M[type T] {} export create M[{}] as x",
        "module M[type T={}] {} create M as x",
        "module M[type T:{}={}] {} create M as x",
        "module M[record R] {} create M[{}] as x",
        "module D {public type Shape={}} module M[type T:D.Shape] {} create M[{}] as x",
        "module M[type T] {} create M[list[{}]] as x",
        "module M[type T:{}] {} module F[type U] {create M[U] as inner} create F[{}] as x",
    ] {
        check(text, None);
    }
}

#[test]
fn value_contexts_stay_values() {
    check(
        "module M[value N:Integer]{} create M[{}] as x",
        Some("E_CONSTANT_UNSUPPORTED"),
    );
    check("module M[type T]{} create M[{item=1}] as x", Some("E_NAME"));
    check(
        "module M[value N:Integer={}]{} create M as x",
        Some("E_CONSTANT_UNSUPPORTED"),
    );
}

#[test]
fn dependent_uses_recheck_the_record_constraint() {
    let need = "module Need[type T:{}] {}";
    for arg in ["list[T]", "optional T", "optional[T]", "object[Text,T]"] {
        check(
            &format!("{need} module F[type T] {{create Need[{arg}] as n}}"),
            Some("E_CONSTRAINT"),
        );
    }
    let forward = "module Need[type T:{}] {} module F[type U] {create Need[U] as n} ";
    check(forward, None);
    check(
        &format!("{forward} create F[Text] as x"),
        Some("E_CONSTRAINT"),
    );
    check(&format!("{forward} create F[{{}}] as x"), None);
}

#[test]
fn exact_pattern_is_not_an_authored_record() {
    let shape =
        "module D {public record Empty {}} module Pick[type T]; specialize module Pick[{}] {}";
    check(&format!("{shape} create Pick[{{}}] as x"), None);
    check(
        &format!("{shape} create Pick[D.Empty] as x"),
        Some("E_NO_SPECIALIZATION"),
    );
}

#[test]
fn object_defaults_still_check_as_values() {
    check("module D {record R {x:object[Text,Text] default {}}}", None);
    check(
        "module D {record R {x:Integer default {}}}",
        Some("E_CONSTRAINT"),
    );
}

#[test]
fn explicit_type_default_and_selected_build() {
    for body in [
        "module M[type T] {} export create M[{}] as x",
        "module M[type T:{}={}] {} create M as x",
        "module D {public type Shape={}} module M[type T:D.Shape] {} create M[{}] as x",
    ] {
        assert_eq!(check(body, None)["exit_code"], 0);
    }
    for (arg, ok) in [("{}", true), ("Text", false)] {
        let parser = Parser::embedded().unwrap();
        let files = [(
            "main".into(),
            format!(
                "module Need[type T:{{}}] {{}} world W {{create Need[{arg}] as member}} create W as w build mainBuild {{world w}}"
            ),
        )];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let result = docs.analyze("main", 128).unwrap();
        assert_eq!(result["exit_code"], i64::from(!ok), "{result}");
        if !ok {
            assert_eq!(result["diagnostics"][0]["code"], "E_CONSTRAINT");
        }
    }
}

#[test]
fn supports_checks_the_declared_record_operand() {
    let parser = Parser::embedded().unwrap();
    for (decl, operand, selected) in [
        ("value V=R requires value v:V", "M.v", 2),
        ("value V=R requires pure function f():V", "M.f()", 2),
        ("value V=R requires value v:R", "M.v", 3),
        ("type V=R requires value v:V", "M.v", 3),
        ("type V=R requires pure function f():V", "M.f()", 3),
    ] {
        let source = format!(
            "module P {{public record R {{x:Text}} public {decl} public predicate check(x:{{}})=true}}
module F[module M] {{}}
specialize[module M] module F[M] requires supports(M.check({operand})) {{}}
world W {{public create F[P] as x}} create W as w build mainBuild {{world w}}"
        );
        let docs = ApplicationDocuments::parse(&parser, &[("main".into(), source)]).unwrap();
        for report in [
            docs.check(false, 128).unwrap(),
            docs.analyze("main", 128).unwrap(),
        ] {
            assert_eq!(report["exit_code"], 0, "{decl}: {}", report["diagnostics"]);
            let mut choices = report["template_applications"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|app| app["family"]["name"] == "F")
                .peekable();
            assert!(choices.peek().is_some(), "{decl}");
            for choice in choices {
                assert_eq!(choice["selected"]["line"], selected, "{decl}");
            }
        }
    }
}
