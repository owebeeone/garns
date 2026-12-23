//! A literal cut on an exact time grid leaves the parameter nominal.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

#[test]
fn exact_primitive_bounds_are_local_to_literal_comparisons() {
    let parser = Parser::embedded().unwrap();
    for (expression, valid) in [
        ("v >= -2 and v <= 3", true),
        ("0.5 < v and -0.25 <= v", true),
        ("v > 0.5", true),
        ("v == 1.0", true),
        ("2 != v", true),
        ("v == wrong", false),
        ("v > n", false),
        ("v < wrong", false),
        ("v > true", false),
        ("v + 1 > 0", false),
        ("wrong < 0.5", false),
    ] {
        let source = format!(
            "module Bounds {{
               public primitive Tick {{epoch unix; unit microsecond; precision exact; minimum -8; maximum 9}}
               public intent Small:Tick requires $ >= -1 and $ < 1.5
               public predicate within(v:Tick,n:Integer,wrong:Text)={expression}
             }}"
        );
        let docs = ApplicationDocuments::parse(&parser, &[("main.garns".into(), source)]).unwrap();
        for strict in [false, true] {
            let report = docs.check(strict, 128).unwrap();
            assert_eq!(
                report["passed"], valid,
                "{expression}: {}",
                report["diagnostics"]
            );
        }
    }
}
