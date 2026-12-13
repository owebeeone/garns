//! Declaration-time pack rules (variadic plan D2, D3, D4; Rust plan Phase 2).

use garns_resolver::declarations::{link_program, Core, Linked};
use garns_resolver::templates::Session;
use garns_syntax::Parser;

const LIBRARY: &str = "module Tuple[...Items] {}\nmodule Box[type T] {}\nmodule Pair[type K, type V] {}\nmodule Use[type T] {}\n";

fn parser() -> Parser {
    Parser::embedded().expect("embedded parser table")
}

fn link(parser: &Parser, source: &str) -> Linked {
    let files = vec![("/p/a.garns".to_owned(), format!("{LIBRARY}{source}"))];
    link_program(parser, &files).expect("links")
}

fn codes(parser: &Parser, source: &str) -> Vec<&'static str> {
    let linked = link(parser, source);
    linked.diagnostics.iter().map(|d| d.code).collect()
}

/// The diagnostic positions on the line after the library, as (code, column).
fn at(parser: &Parser, source: &str) -> Vec<(&'static str, usize)> {
    let linked = link(parser, source);
    linked.diagnostics.iter().map(|d| (d.code, d.column)).collect()
}

#[test]
fn valid_pack_uses_are_accepted() {
    let parser = parser();
    let programs = [
        // Forwarding, elementwise, concatenation and indexing.
        "module F[type T, ...Rest] {\n create Tuple[Rest...] as a\n create Tuple[Box[Rest]...] as b\n create Tuple[T, Rest..., Integer, Rest...] as c\n create Use[Rest...[0]] as d\n create Use[Box[Rest]...[0]] as e\n create Tuple[A | Rest...] as f\n}",
        // pack_length in a requires clause, and evaluate over an indexed element.
        "module G[...Xs] requires pack_length[Xs...] > 0 and evaluate(Xs...[0] == 1) {}",
        // Zip of two packs, and a pack expanded inside an outer expansion of another.
        "module Outer[...Ks] { module Inner[...Vs] {\n create Tuple[Pair[Ks, Vs]...] as z\n create Tuple[Pair[Ks, Tuple[Vs...]]...] as n\n} }",
        // A specialization header may declare several packs, anywhere.
        "module Count[...Xs];\nspecialize[type H, ...Rest] module Count[H, Rest...] {public alias T = Count[Rest...].T}",
        "module F2[type X, type Y];\nspecialize[...A, type T, ...B] module F2[Tuple[A...], Tuple[T, B...]] {}",
        // A family formal may declare one trailing pack.
        "module Takes[module M[type T, ...Xs]] {}",
        // A family's nested pack is visible in its result-surface contract.
        "module Shape[...Ys] {} module Takes[module M[...Xs]:Shape[Xs...].Surface] {}",
    ];
    for program in programs {
        let linked = link(&parser, program);
        assert!(linked.diagnostics.is_empty(), "{program}\n{:?}", linked.diagnostics);
    }
}

#[test]
fn a_nearer_binding_shadows_a_pack() {
    let parser = parser();
    let programs = [
        "module S[...Xs] { module G[type Xs] { create Use[Xs] as u } }",
        "module S[...Xs] { module H { type Xs = Integer\n create Use[Xs] as v } }",
        "module S[...Xs] { operation run(Xs: Integer) {require {Xs > 0}} }",
        "module S[...Xs] requires every Xs in [1] {Xs > 0} {}",
    ];
    for program in programs {
        assert_eq!(codes(&parser, program), Vec::<&str>::new(), "{program}");
    }
    // The binder's own collection is outside its scope.
    assert_eq!(codes(&parser, "module S[...Xs] requires every x in Xs {x > 0} {}"), vec!["E_PACK_UNEXPANDED"]);
    // The family formal's nested pack does not escape into the outer body.
    assert_eq!(codes(&parser, "module Shape[...Ys] {} module Takes[module M[...Xs]:Shape[Xs...].Surface] {create Tuple[Xs...] as bad}"), vec!["E_EXPANSION_NOT_PACK"]);
}

#[test]
fn header_shape_d2() {
    let parser = parser();
    assert_eq!(at(&parser, "module F[...Xs, type T] {}"), vec![("E_PACK_POSITION", 10)]);
    assert_eq!(at(&parser, "module F[...Xs, ...Ys] {}"), vec![("E_PACK_MULTIPLE", 17)]);
    assert_eq!(at(&parser, "module F[...A, ...B, type C] {}"), vec![("E_PACK_MULTIPLE", 16), ("E_PACK_POSITION", 10)]);
    assert_eq!(codes(&parser, "module G[module M[...A, ...B]] {}"), vec!["E_PACK_MULTIPLE"]);
    assert_eq!(codes(&parser, "module G[module M[...A, type T]] {}"), vec!["E_PACK_POSITION"]);
    assert_eq!(at(&parser, "module F[public ...Xs] {}"), vec![("E_PACK_PUBLIC", 10)]);
    assert_eq!(codes(&parser, "module C[...Xs];\nspecialize[public ...R] module C[R...] {}"), vec!["E_PACK_PUBLIC"]);
    // A second pack's diagnostic notes the first.
    let linked = link(&parser, "module F[...Xs, ...Ys] {}");
    assert_eq!(linked.diagnostics[0].related[0].declaration, "Xs");
}

#[test]
fn a_pack_default_is_a_parse_error() {
    let parser = parser();
    let files = vec![("/p/a.garns".to_owned(), "module F[...Xs = Integer] {}".to_owned())];
    let failure = link_program(&parser, &files).err().expect("syntax error");
    assert!(failure.starts_with("syntax error"), "{failure}");
}

#[test]
fn expansion_sites_d3() {
    let parser = parser();
    let program = |body: &str| format!("module F[...Xs] {{ {body} }}");
    // A pack used without `...`, and not as the pattern of `...[I]`.
    let unexpanded = link(&parser, &program("create Use[Xs] as u"));
    assert_eq!(unexpanded.diagnostics.iter().map(|d| (d.code, d.column)).collect::<Vec<_>>(), vec![("E_PACK_UNEXPANDED", 30)]);
    assert_eq!(unexpanded.diagnostics[0].related[0].declaration, "Xs");
    assert_eq!(unexpanded.diagnostics[0].related[0].column, 10);
    assert_eq!(codes(&parser, &program("create Use[Xs.Item] as u")), vec!["E_PACK_UNEXPANDED"]);
    assert_eq!(codes(&parser, &program("create Use[Xs[0]] as u")), vec!["E_PACK_UNEXPANDED"]);
    assert_eq!(codes(&parser, "module G[...Xs] requires pack_length[Xs] > 0 {}"), vec!["E_PACK_UNEXPANDED"]);
    // `...` or `...[` over a pattern that names no pack.
    assert_eq!(codes(&parser, &program("create Tuple[Integer...] as t")), vec!["E_EXPANSION_NOT_PACK"]);
    assert_eq!(codes(&parser, &program("create Use[Integer...[0]] as t")), vec!["E_EXPANSION_NOT_PACK"]);
    assert_eq!(codes(&parser, &program("create Tuple[Xs...[0]...] as t")), vec!["E_EXPANSION_NOT_PACK"]);
    // A pack already expanded inside the pattern.
    assert_eq!(codes(&parser, &program("create Tuple[Box[Xs...]...] as t")), vec!["E_PACK_NESTED_EXPANSION"]);
    assert_eq!(codes(&parser, &program("create Tuple[Pair[Xs, Tuple[Xs...]]...] as t")), vec!["E_PACK_NESTED_EXPANSION"]);
    assert_eq!(codes(&parser, &program("create Use[Box[Xs...]...[0]] as t")), vec!["E_PACK_NESTED_EXPANSION"]);
}

#[test]
fn specialization_pattern_shape_d4() {
    let parser = parser();
    assert_eq!(codes(&parser, "module C[...Xs];\nspecialize[...A, ...B] module C[A..., B...] {}"), vec!["E_PACK_PATTERN"]);
    assert_eq!(codes(&parser, "module D[type X];\nspecialize[...A] module D[Tuple[A..., Integer]] {}"), vec!["E_PACK_PATTERN"]);
    assert_eq!(codes(&parser, "module D[type X];\nspecialize[...A] module D[Tuple[Box[A]...]] {}"), vec!["E_PACK_PATTERN"]);
    assert_eq!(codes(&parser, "module D[type X];\nspecialize[...A] module D[Tuple[Integer...]] {}"), vec!["E_EXPANSION_NOT_PACK"]);
    // Outside the pattern, the specialization body may expand elementwise.
    let body = "module D[type X];\nspecialize[...A] module D[Tuple[A...]] {create Tuple[Box[A]...] as b}";
    assert_eq!(codes(&parser, body), Vec::<&str>::new());
}

// link_program consumes the Core. Link the same input for a metrics snapshot
// before any resolution request.
fn pack_lookups(parser: &Parser, source: &str) -> u64 {
    let (root, _) = parser
        .parse(&format!("{LIBRARY}{source}"))
        .unwrap_or_else(|_| panic!("invalid pack program"));
    let documents = [("/p/a.garns".to_owned(), root)];
    garns_resolver::stack::run(garns_syntax::MAX_CST_DEPTH, || {
        let mut core = Core::new(parser, &documents).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty());
        Session::new(core, 4096).unwrap().metrics().2[5]
    })
    .unwrap()
}

#[test]
fn long_lists_of_pack_expansions_are_accepted() {
    let parser = parser();
    let program = |n: usize| {
        let arguments = vec!["Box[Xs]..., Xs..."; n].join(", ");
        format!("module F[...Xs] {{ create Tuple[{arguments}] as t }}")
    };
    let small_source = program(256);
    let large_source = program(1_024);
    let small = link(&parser, &small_source);
    let large = link(&parser, &large_source);
    assert!(small.diagnostics.is_empty() && large.diagnostics.is_empty());
    let a = pack_lookups(&parser, &small_source);
    let b = pack_lookups(&parser, &large_source);
    assert!(a >= 512 && b * 2 <= a * 9, "pack lookups grew from {a} to {b}");
}
