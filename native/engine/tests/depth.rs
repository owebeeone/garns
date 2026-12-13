use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::{
    catalogue::Site,
    db::{Db, Detail},
};
use garns_kernel::FaultKind;
use garns_syntax::Parser;

fn session(source: &str, depth: usize, run: impl FnOnce(&Db<'_>)) {
    let parser = Parser::embedded().unwrap();
    let docs = vec![("/p/main.garns".into(), parser.parse(source).unwrap_or_else(|_| panic!("syntax")).0)];
    let mut core = Core::new(&parser, &docs).unwrap();
    core.link_all();
    run(&Db::new(core, depth).unwrap());
}

fn body(db: &Db<'_>, name: &str) -> Site {
    let (_, alias) = db.core.symbols().find(|(_, s)| s.name == name).unwrap();
    db.site(after_token(alias.origin.node().unwrap(), "=").unwrap(), alias.members().unwrap())
}

#[test]
fn nested_signature_limits_are_retryable_without_a_runtime_depth_failure() {
    let source = "module F[module A[module B[module C[module D[type T]]]]] {}
        module Use[module G[module A[module B[module C[module D[type T]]]]]] {}
        module Test {public alias Result=Use[F]}";
    session(source, 3, |db| {
        let site = body(db, "Result");
        assert_eq!(db.resolve(site).unwrap_err().0, FaultKind::Limit);
        assert_eq!(db.metrics().1.limits, 0);
        assert!(db.metrics().1.evicted > 0);
        db.store().max_depth = 64;
        let value = db.resolve(site).unwrap();
        db.store().max_depth = 0;
        assert_eq!(db.resolve(site), Ok(value));
    });
}

#[test]
fn alias_budget_is_reported_at_the_requested_body() {
    let source = "module Test {public alias A=B
        public alias B=C
        public alias C=Text}";
    session(source, 1, |db| {
        for (limit, target) in [(1, "B"), (2, "C")] {
            db.store().max_depth = limit;
            let error = db.resolve_in(body(db, "A"), db.empty()).unwrap_err();
            assert_eq!(error, (FaultKind::Limit, body(db, target), Detail::Plain));
        }
    });
}

#[test]
fn concept_budget_retains_the_failing_source_location_and_recovers() {
    let source = "concept Countdown[value N:Integer] = evaluate(Countdown[N-1])
        specialize concept Countdown[0] = evaluate(true)
        module Test {public alias Deep=Countdown[20];public alias Shallow=Countdown[1]}";
    session(source, 12, |db| {
        let deep = body(db, "Deep");
        for _ in 0..2 {
            let (kind, site, detail) = db.resolve_in(deep, db.empty()).unwrap_err();
            assert_eq!((kind, detail), (FaultKind::Limit, Detail::ConceptLimit));
            assert_eq!(position(db.loc(site).at), (1, 27));
            db.resolve(body(db, "Shallow")).unwrap();
        }
        db.store().max_depth = 4096;
        db.resolve(deep).unwrap();
    });
}

#[test]
fn a_closed_probe_keeps_the_concept_limit_among_sibling_failures() {
    let source = "module Empty {}
        module Pair[...Items] {}
        concept Deep[value N:Integer]=evaluate(Deep[N-1])
        specialize concept Deep[0]=evaluate(true)
        module Inner[module X] {}
        specialize[module X] module Inner[X] requires supports(Pair[X.Missing, Deep[80]]) {}
        module Outer[module M] {}
        specialize[module M] module Outer[M] requires supports(Pair[M.Other, Inner[M]]) {}
        module Test {public alias Check=Outer[Empty]}";
    session(source, 35, |db| {
        let site = body(db, "Check");
        for _ in 0..2 {
            let (kind, at, detail) = db.resolve_in(site, db.empty()).unwrap_err();
            assert_eq!((kind, detail), (FaultKind::Limit, Detail::ConceptLimit));
            assert_eq!(position(db.loc(at).at).0, 3);
        }
        db.store().max_depth = 4096;
        db.resolve(site).unwrap();
    });
}
