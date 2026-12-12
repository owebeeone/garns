//! Concept callers share the canonical application but retain their own
//! permission to test whether the application is well formed.
use garns_decl::{
    cst::{after_token, position},
    declarations::Core,
};
use garns_engine::db::{Db, Scalar};
use garns_kernel::{FaultKind, Term};
use garns_syntax::Parser;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ResultView {
    Truth(bool),
    Error(FaultKind, usize),
    OpenValue,
    OpenChoice,
}

fn query(db: &Db<'_>, alias: &str) -> ResultView {
    let (_, symbol) = db.core.symbols().find(|(_, s)| s.name == alias).unwrap();
    let at = after_token(symbol.origin.node().unwrap(), "=").unwrap();
    let site = db.site(at, symbol.members().unwrap());
    let term = match db.resolve(site) {
        Ok(term) => db.unalias(term),
        Err((kind, at)) => return ResultView::Error(kind, position(db.loc(at).at).0),
    };
    match db.node(term) {
        Term::PendingValue { .. } => ResultView::OpenValue,
        Term::PendingApplication { .. } => ResultView::OpenChoice,
        _ => {
            let Some(Scalar::Bool(value)) = db.scalar(term) else {
                panic!("expected Boolean for {alias}");
            };
            ResultView::Truth(value)
        }
    }
}

fn check(source: &str, cases: &[(&str, ResultView)]) {
    let parser = Parser::embedded().unwrap();
    let docs = vec![("/p/concepts.garns".into(), parser.parse(source).ok().unwrap().0)];
    for reverse in [false, true] {
        let mut core = Core::new(&parser, &docs).unwrap();
        core.link_all();
        let db = Db::new(core, 512).unwrap();
        let mut order = cases.to_vec();
        if reverse {
            order.reverse();
        }
        let mut cold = None;
        for _ in 0..2 {
            for &(alias, expected) in &order {
                assert_eq!(query(&db, alias), expected, "{alias}");
            }
            let tasks = db.metrics().1.unique_tasks;
            assert_eq!(*cold.get_or_insert(tasks), tasks);
        }
    }
}

#[test]
fn false_specialization_is_valid_and_bare_use_applies_defaults() {
    use ResultView::Truth;
    let source = "concept Flag[value N:Integer=1] = evaluate(MissingPrimaryBody)
        specialize concept Flag[1] = evaluate(false)
        concept Valid[value N:Integer] = supports(Flag[N])
        concept Plain[value N:Integer] = evaluate(Flag)
        module Test { public alias Direct=Flag[1]; public alias Implicit=Plain[0]; public alias Check=Valid[1] }";
    check(source, &[("Direct", Truth(false)), ("Implicit", Truth(false)), ("Check", Truth(true))]);
}

#[test]
fn primary_entry_is_checked_before_a_matching_specialization() {
    use ResultView::{Error, Truth};
    let source = "concept Gate[value N:Integer] requires all evaluate(N>0) = evaluate(true)
        specialize concept Gate[0] = evaluate(MissingBody)
        concept Check[value N:Integer] = supports(Gate[N])
        module Test {public alias Direct=Gate[0]; public alias Probed=Check[0]}";
    check(source, &[("Direct", Error(FaultKind::TemplateRequirement, 4)), ("Probed", Truth(false))]);
}

#[test]
fn only_a_probe_reads_the_successful_concept_admission() {
    use ResultView::{Error, Truth};
    for (mode, expected) in [("supports", Truth(false)), ("evaluate", Error(FaultKind::Member, 4))] {
        let source = format!(
            "concept Signal[value N:Integer] = evaluate(true)
            module Choice[value N] {{public alias Item=Integer}}
            specialize[value K] module Choice[K] requires {mode}(Signal[K]) {{}}
            concept Present[value N] = supports(Choice[N].Item)
            module Test {{public alias Check=Present[1]}}"
        );
        check(&source, &[("Check", expected)]);
    }
}
