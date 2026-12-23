//! Rust expectations reviewed in Phase 6, independent of the retired oracle.
use garns_resolver::resolved_graph::ApplicationDocuments;
use garns_syntax::Parser;

fn check(source: &str, limit: usize, expected: Option<&str>) {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    let result = docs.check(false, limit).unwrap();
    let codes: Vec<_> = result["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, expected.into_iter().collect::<Vec<_>>(), "{source}");
}

#[test]
fn fixed_errors_in_dependent_lists_survive_candidate_selection() {
    for tail in ["", ",1"] {
        let source = format!(
            r#"alias Choose[type T,value V:Integer] = T;
            specialize[type T,value V:Integer,value W:T=[V+"x"{tail}]] alias Choose[list[T],V] = T;
            module M {{public record Row {{item:Choose[list[Integer],1]}}}} export create M as x"#
        );
        check(&source, 128, Some("E_CONSTANT_OPERAND_TYPE"));
        check(&source.replace("\"x\"", "1"), 128, None);
    }
}

#[test]
fn inner_specialization_fixes_the_outer_argument_type() {
    let source = r#"alias Literal[type T] = 1; specialize[type T] alias Literal[list[T]] = "x";
        alias Bad[value P:Integer] = P; alias Choose[type T] = 1;
        specialize[type T] alias Choose[list[T]] = Bad[Literal[list[T]]];
        module M[value N:Integer] {} export create M[Choose[list[Text]]] as x"#;
    for ty in ["Text", "Integer"] {
        let source = source.replace("list[Text]", &format!("list[{ty}]"));
        check(&source, 128, Some("E_CONSTANT_OPERAND_TYPE"));
        check(&source.replace("\"x\"", "2"), 128, None);
    }
}

#[test]
fn recursive_carrier_does_not_make_host_input_constant() {
    let source = "module A {public value Doc=null|Text|list[Doc] public value Seed {content:Doc}
        requires value seed:Seed} module Need[value S:A.Seed] {}";
    check(source, 128, None);
    check(
        &format!("{source} create Need[A.seed] as app"),
        128,
        Some("E_CONSTRAINT"),
    );
}

#[test]
fn numeric_representation_respects_configured_depth() {
    let source = "module D {
        public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000}
        public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000}
    } module C[value N:Integer]; specialize module C[0] {public type T = D.Instant}
    specialize[value N:Integer] module C[N] {public type T = C[N-1].T}
    representation_catalogue Catalogue {backend storage {default representation for C[33].T=D.Physical}}";
    check(source, 8, Some("E_ALIAS_LIMIT"));
    check_pending(source);
    for depth in [128, 65536] {
        check(source, depth, None);
    }
    check(
        &source.replace("C[N-1]", "C[N]"),
        128,
        Some("E_ALIAS_CYCLE"),
    );
}

#[test]
fn finite_expansion_keeps_its_open_library_obligation() {
    let source = "module C[value N:Integer]; specialize module C[0] {public type T = Integer} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} module Need[type V:Integer] {} create Need[C[33].T] as k";
    check_pending(source);
}

fn check_pending(source: &str) {
    let parser = Parser::embedded().unwrap();
    let files = [("main.garns".to_owned(), source.to_owned())];
    let docs = ApplicationDocuments::parse(&parser, &files).unwrap();
    for (strict, exit) in [(false, 0), (true, 3)] {
        let report = docs.check(strict, 65536).unwrap();
        assert_eq!(report["exit_code"], exit);
        assert_eq!(report["coverage"]["pending"], 1);
        assert_eq!(report["diagnostics"], serde_json::json!([]));
    }
}
