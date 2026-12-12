//! The same stalled calls can be observed through different entry points.
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::db::Db;
use garns_kernel::FaultKind;
use garns_syntax::Parser;

fn check(source: &str, expected: &[(&str, FaultKind, usize, usize)]) {
    let parser = Parser::embedded().unwrap();
    let files = vec![("/p/loop.garns".into(), parser.parse(source).ok().unwrap().0)];
    for reverse in [true, false] {
        let mut core = Core::new(&parser, &files).unwrap();
        core.link_all();
        let db = Db::new(core, 128).unwrap();
        let mut cases = expected.to_vec();
        if reverse {
            cases.reverse();
        }
        for _ in 0..2 {
            for &(name, want, line, column) in &cases {
                let (_, s) = db.core.symbols().find(|(_, s)| s.name == name).unwrap();
                let node = after_token(s.origin.node().unwrap(), "=").unwrap();
                let site = db.site(node, s.members().unwrap());
                let (kind, at) = db.resolve(site).expect_err(name);
                assert_eq!((kind, position(db.loc(at).at)), (want, (line, column)), "{name}");
            }
        }
    }
}

#[test]
fn the_reentering_call_belongs_to_each_application() {
    let source = "concept C[value N:Integer] = supports(M[N])
module M[value N:Integer] {}
specialize[value K:Integer] module M[K] requires evaluate(C[K]) {}
module Test {public alias Flag=C[1]; public alias Instance=M[1]}";
    check(source, &[("Flag", FaultKind::ConceptCycle, 3, 60), ("Instance", FaultKind::AliasCycle, 1, 40)]);
}

#[test]
fn the_first_hard_candidate_can_belong_to_another_component() {
    let source = "concept C[value N:Integer] = supports(M[N])
module M[value N:Integer] {}
specialize module M[0] requires evaluate(C[1]) {}
specialize[value K:Integer] module M[K] requires evaluate(C[K]) {}
module Test {public alias A=M[0]; public alias B=C[0]; public alias D=M[1]}";
    check(
        source,
        &[
            ("A", FaultKind::ConceptCycle, 4, 60),
            ("B", FaultKind::ConceptCycle, 4, 60),
            ("D", FaultKind::AliasCycle, 1, 40),
        ],
    );
}

#[test]
fn a_signature_default_can_reenter_its_application() {
    let source="module Base {} module Some[module T = Base] {} module M[type X, module F[module T]]; specialize[type X, module F[module T = M[X, Some]]] module M[X, F] { public alias R = Integer }
module Test {public alias A=M[Integer,Some].R}";
    check(source, &[("A", FaultKind::AliasCycle, 1, 126)]);
}

#[test]
fn a_member_probe_cannot_hide_a_separate_source_edge() {
    let source = "module M[type T] {}
alias X[type T]=C[T]
specialize[type T] module M[T] requires evaluate(X[T]) {}
concept C[type T]=supports(W[T].Item)
module W[type T] {public alias Item=M[T]}
module Test {alias A=M[Text];alias B=C[Text]}";
    check(source, &[("A", FaultKind::ConceptCycle, 2, 18), ("B", FaultKind::ConceptCycle, 2, 18)]);
    let only_probe = source.replace("evaluate(X[T])", "evaluate(C[T])");
    check(&only_probe, &[("A", FaultKind::AliasCycle, 5, 38), ("B", FaultKind::ConceptCycle, 3, 51)]);
}
