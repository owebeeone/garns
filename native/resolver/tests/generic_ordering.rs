//! A replayed expression is checked for equality at a concrete pattern.
//! Deduction variables remain variables when ordering two partial patterns.
mod support;
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;
use support::{program, resolve};

fn full_wins(prefix: &str, formals: &str, free: &str, pattern: &str, fixed: &str, actual: &str) {
    let partial = format!("specialize[{free}] module F[{pattern}] {{}}");
    let full = format!("specialize module F[{fixed}] {{}}");
    let parser = Parser::embedded().unwrap();
    for candidates in [[&partial, &full], [&full, &partial]] {
        let source = format!(
            "{prefix} module F[{formals}] {{}} {} {} export create F[{actual}] as selected",
            candidates[0], candidates[1]
        );
        let expected_column = source.find("specialize module").unwrap() + 1;
        let files = [("a".into(), source)];
        let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
        let report = docs.check(true, 128).unwrap();
        assert_eq!(report["diagnostics"], serde_json::json!([]), "{files:?}");
        let applications = report["template_applications"].as_array().unwrap();
        assert_eq!(applications.len(), 1, "{files:?}");
        assert_eq!(
            applications[0]["selected"]["column"], expected_column,
            "{files:?}"
        );
        // An open list[T] header can remain pending in a strict library check.
        // The concrete creation itself must have no outstanding obligations.
        for pending in report["dependent_obligations"].as_array().unwrap() {
            assert_eq!(pending["role"], "header", "{files:?}");
        }
    }
}

#[test]
fn contextual_lists_order_by_typed_value() {
    for ty in ["Integer", "Text"] {
        for (slot, literal) in [
            ("list[T]", "[]"),
            ("list[T]", "([])"),
            ("list[list[T]]", "[[],[]]"),
            ("list[list[T]]", "([([]),([])])"),
        ] {
            let concrete = format!("{ty},{literal}");
            full_wins(
                "module Types {public intent Limit:Integer requires $>=0}",
                &format!("type T,value V:{slot}"),
                "type U",
                &format!("U,{literal}"),
                &concrete,
                &concrete,
            );
        }
    }
}

#[test]
fn non_deduced_expressions_order_by_evaluated_identity() {
    full_wins(
        "alias One=1;",
        "value A:Integer,value B:Integer",
        "value N:Integer",
        "N,N+1",
        "1,2",
        "1,1+1",
    );
    full_wins(
        "alias One=1;",
        "type T,value V:list[list[T]]",
        "type U",
        "U,[[],[1]]",
        "Integer,[[],[1]]",
        "Integer,[[],[1]]",
    );
    full_wins(
        "alias One=1;",
        "type T,value V:list[T]",
        "type U",
        "U,[One]",
        "Integer,[1]",
        "Integer,[1]",
    );
}

#[test]
fn replay_does_not_order_intersecting_partial_patterns() {
    let left = "specialize[value N:Integer,value X:Integer] module F[N,N+1,X] {}";
    let right = "specialize[value K:Integer] module F[K,2,1] {}";
    for candidates in [[left, right], [right, left]] {
        for closed in [
            "",
            "specialize module F[1,2,1] {public alias Result=Boolean}",
        ] {
            let source = format!(
                "module F[value A:Integer,value B:Integer,value C:Integer] {{}} {} {} {closed}
                 module Test {{public alias Chosen=F[1,2,1].Result; public alias Expected=Boolean}}",
                candidates[0], candidates[1]
            );
            program(&source, |s, scope| {
                let expected = resolve(s, scope, "Expected").unwrap();
                for _ in 0..2 {
                    let choice = resolve(s, scope, "Chosen");
                    if closed.is_empty() {
                        assert_eq!(choice.unwrap_err().code, "E_SPECIALIZATION_AMBIGUOUS");
                    } else {
                        assert_eq!(choice.unwrap(), expected);
                    }
                }
                support::assert_scheduler_roots(s);
            });
        }
    }
}
