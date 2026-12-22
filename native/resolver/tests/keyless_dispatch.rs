//! Resource constraints refine target admission without changing the target's identity.
mod support;

use support::{program, resolve};

const TYPES: &str = "
    module Data {
        public record Row { id:Integer }
        public resource Items of Row { identity(id) supplied }
        public keyless resource Links of Row {}
    }
    alias Data.Items as Items
    alias Data.Links as Links
    module Holder[type T] {
        public record Row { id:Integer }
        public resource Items of Row { identity(id) supplied }
        public keyless resource Links of Row {}
    }
";

#[test]
fn target_constraints_dispatch_in_either_order() {
    let keyed = "specialize[target K:resource] module Pick[K] { public alias Result=Integer }";
    let keyless =
        "specialize[target U:keyless resource] module Pick[U] { public alias Result=Text }";
    for cases in [[keyed, keyless], [keyless, keyed]] {
        let source = format!(
            "{TYPES}
            module Pick[target R];
            {} {}
            module Test {{
                public alias A=Pick[Items].Result
                public alias B=Pick[Links].Result
                public alias C=Pick[Holder[Text].Items].Result
                public alias D=Pick[Holder[Text].Links].Result
                public alias I=Integer
                public alias S=Text
            }}",
            cases[0], cases[1]
        );
        program(&source, |s, scope| {
            for (name, expected) in [("A", "I"), ("B", "S"), ("C", "I"), ("D", "S")] {
                assert_eq!(
                    resolve(s, scope, name).unwrap(),
                    resolve(s, scope, expected).unwrap()
                );
            }
            support::assert_scheduler_roots(s);
        });
    }
}

#[test]
fn mismatched_constraints_and_identity_are_hard_at_direct_use() {
    let source = format!(
        "{TYPES}
        module Need[target R:resource] {{}}
        module Bag[target R:keyless resource] {{}}
        module Forward[target R] {{ public alias Id=identity[R] }}
        module Test {{
            public alias A=Need[Links]
            public alias B=Bag[Items]
            public alias C=identity[Links]
            public alias D=Forward[Links].Id
            public alias E=optional[identity[Holder[Text].Links]]
            public alias F=Forward[Items].Id
            public alias G=identity[Items]
            public alias H=Need[Items]
            public alias I=Bag[Links]
        }}"
    );
    program(&source, |s, scope| {
        for name in ["A", "B", "C", "D", "E"] {
            assert_eq!(
                resolve(s, scope, name).unwrap_err().code,
                "E_CONSTRAINT",
                "{name}"
            );
        }
        assert_eq!(
            resolve(s, scope, "F").unwrap(),
            resolve(s, scope, "G").unwrap()
        );
        for name in ["H", "I"] {
            resolve(s, scope, name).unwrap();
        }
        support::assert_scheduler_roots(s);
    });
}

#[test]
fn capture_mismatch_allows_fallback_and_overlapping_cases_stay_ambiguous() {
    let source = format!(
        "{TYPES}
        module Choose[target R] {{public alias Result=Boolean}}
        specialize[target R:keyless resource] module Choose[R] {{public alias Result=Text}}
        module Clash[target A,target B] {{}}
        specialize[target X:keyless resource,target Y] module Clash[X,Y] {{}}
        specialize[target X,target Y:resource] module Clash[X,Y] {{}}
        module Test {{
            public alias A=Choose[Items].Result
            public alias B=Boolean
            public alias C=Clash[Links,Items]
        }}"
    );
    program(&source, |s, scope| {
        assert_eq!(
            resolve(s, scope, "A").unwrap(),
            resolve(s, scope, "B").unwrap()
        );
        assert_eq!(
            resolve(s, scope, "C").unwrap_err().code,
            "E_SPECIALIZATION_AMBIGUOUS"
        );
        support::assert_scheduler_roots(s);
    });
}

#[test]
fn invalid_specialization_constraints_remain_hard() {
    let source = format!(
        "{TYPES}
        module Broken[target R] {{}}
        specialize[target X:Missing] module Broken[X] {{}}
        module Test {{ public alias A=Broken[Links] }}"
    );
    program(&source, |s, scope| {
        assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_NAME");
        support::assert_scheduler_roots(s);
    });
}

#[test]
fn constraints_are_not_target_values() {
    // The contextual prefix is legal in a constraint, never as an argument.
    let parser = garns_syntax::Parser::embedded().unwrap();
    for family in ["Any", "identity"] {
        let source = |arg: &str| {
            format!(
                "{TYPES} module Any[target R] {{}} module Test {{ public alias A={family}[{arg}] }}"
            )
        };
        assert!(parser.parse(&source("Items")).is_ok());
        assert!(parser.parse(&source("keyless resource")).is_err());
    }
}

#[test]
fn an_open_keyless_formal_cannot_supply_an_identity() {
    program(
        "module Test[target R:keyless resource] { public alias A=identity[R] }",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_CONSTRAINT");
        },
    );
}

#[test]
fn selected_world_uses_both_target_specializations() {
    use garns_resolver::resolved_graph::ApplicationDocuments;
    let parser = garns_syntax::Parser::embedded().unwrap();
    let text = "
        module Pick[target R];
        specialize[target K:resource] module Pick[K] { public alias Result=Integer }
        specialize[target U:keyless resource] module Pick[U] { public alias Result=Text }
        world Demo {
            record Row {id:Integer}
            resource Items of Row {identity(id) supplied}
            keyless resource Links of Row {}
            record ResultRow {
                first:Pick[Items].Result default 1
                second:Pick[Links].Result default \"link\"
            }
        }
        create Demo as demo
        build mainBuild {world demo}";
    let files = [("main.garns".to_owned(), text.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for report in [
        docs.check(false, 128).unwrap(),
        docs.analyze("main.garns", 128).unwrap(),
    ] {
        assert_eq!(report["passed"], true, "{}", report["diagnostics"]);
    }
}
