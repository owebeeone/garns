//! Open requirements can need a concrete alias body or an instance identity.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn check(parser: &Parser, source: &str, expected: &[&str], exit: i32) {
    let files = [("main.garns".to_owned(), source.to_owned())];
    let report = ApplicationDocuments::parse(parser, &files)
        .unwrap()
        .check(true, 128)
        .unwrap();
    let mut codes = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect::<Vec<_>>();
    codes.sort_unstable();
    assert_eq!(codes, expected, "{source} {report}");
    assert_eq!(report["exit_code"], exit, "{source} {report}");
}

#[test]
fn forwarded_predicate() {
    let parser = Parser::embedded().unwrap();
    for callee in ["M.check", "(Forward[M])"] {
        let program = |body, arg| {
            format!(
                "module P {{public predicate check(x:Integer)={body}}}
             alias Forward[module M] = M.check;
             module F[module M] requires supports({callee}({arg})) {{}}
             create F[P] as x"
            )
        };
        // Strict library mode still records open generic obligations.
        check(&parser, &program("true", "1"), &[], 3);
        check(
            &parser,
            &program("true", "\"x\""),
            &["E_TEMPLATE_REQUIREMENT"],
            1,
        );
        check(&parser, &program("Unknown", "1"), &["E_NAME"], 1);
        check(
            &parser,
            &program("Unknown", "\"x\""),
            &["E_NAME", "E_TEMPLATE_REQUIREMENT"],
            1,
        );
        check(&parser, &program("true", "Missing"), &["E_NAME"], 1);
    }
}

#[test]
fn specialized_target_identity() {
    let parser = Parser::embedded().unwrap();
    let program = |owner| {
        format!(
            "module F[type T];
         specialize module F[Text] {{
             public record S {{id:Text}}
             public resource R of S {{identity(id) supplied}}
         }}
         create F[Text] as one create F[Text] as two
         module Need[target R:one.R] {{}}
         create Need[{owner}.R] as checked"
        )
    };
    check(&parser, &program("one"), &[], 0);
    check(&parser, &program("two"), &["E_CONSTRAINT"], 1);
}
