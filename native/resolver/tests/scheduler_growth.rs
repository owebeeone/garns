//! Exercise the authored programs and their resolved output through the facade.
//! The conformance registry lists the full growth inputs.
//! Its keys below follow conformance/cases/growth-generators.txt.
mod support;
use garns_resolver::cst::after_token;
use garns_resolver::declarations::model::ScopeId;
use garns_resolver::templates::{Session, Term, TermId};

fn resolve(s: &mut Session<'_>, scope: ScopeId, name: &str) -> TermId {
    let view = s.core.symbol(s.core.names(scope).get(name).unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    s.resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
        .unwrap()
}
fn report(s: &Session<'_>, term: TermId) -> u64 {
    let mut pending = vec![term];
    let mut nodes = 0;
    while let Some(term) = pending.pop() {
        nodes += 1;
        match s.store.term(s.store.unalias(term)) {
            Term::Application { arguments, .. } | Term::Pack(arguments) => {
                pending.extend(s.store.elements(*arguments))
            }
            _ => {}
        }
    }
    nodes
}
fn work(n: usize, shape: &str) {
    let types = (0..n).map(|_| "Text").collect::<Vec<_>>().join(",");
    let peel = "module Count[...Xs]; specialize module Count[] { public alias Result = Integer } specialize[type H, ...Tail] module Count[H, Tail...] { public alias Result = Count[Tail...].Result }";
    let prefix = "module Tuple[...Xs] {} module Forward[...Xs] { public alias Result = Tuple[Boolean, Xs..., Integer, Xs...] }";
    let numbers = (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    let constructor = "module Len[module X]; specialize module Len[Tuple[]] { public alias Result = 0 } specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 }";
    let mut source = format!(
        "{peel} {prefix} {constructor} module Test {{ public alias Seed = Count[{types}]; public alias Forwarded = Forward[{types}].Result; public alias Constructed = Len[Tuple[{numbers}]].Result; public alias A = Seed.Result;"
    );
    if shape == "fanout" {
        for i in 0..n {
            source.push_str(&format!("public alias A{i} = Seed.Result;"));
        }
    }
    source.push('}');
    support::program(&source, |s, scope| {
        for pass in 0..2 {
            if shape == "constructor" {
                let value = resolve(s, scope, "Constructed");
                assert_eq!(
                    s.constant_value(value),
                    Some(&garns_values::Constant::integer(n))
                );
                assert_eq!(report(s, value), 1);
            } else if shape == "forward" {
                let value = resolve(s, scope, "Forwarded");
                assert_eq!(report(s, value), (2 * n + 4) as u64);
            } else if shape == "fanout" {
                let mut names: Vec<_> = (0..n).map(|i| format!("A{i}")).collect();
                if pass == 1 {
                    names.reverse();
                }
                for name in names {
                    let value = resolve(s, scope, &name);
                    assert!(
                        matches!(s.store.term(s.store.unalias(value)), Term::Nominal { symbol, .. } if s.core.symbol(*symbol).name == "Integer")
                    );
                    assert_eq!(report(s, value), 1);
                }
            } else {
                let value = resolve(s, scope, "A");
                assert!(
                    matches!(s.store.term(s.store.unalias(value)), Term::Nominal { symbol, .. } if s.core.symbol(*symbol).name == "Integer")
                );
                assert_eq!(report(s, value), 1);
            }
        }
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
    });
}
#[test]
fn scheduler_peeling_forwarding_and_shared_fanout_growth() {
    for shape in ["peel", "forward", "fanout", "constructor"] {
        // scheduler/work:peel, scheduler/work:forward, scheduler/work:fanout,
        // scheduler/work:constructor
        for n in [4, 16] {
            work(n, shape);
        }
    }
}
fn mixed_cycle_work(n: usize) {
    let mut source = "module Base {} module Some[module T = Base] {} ".to_owned();
    for i in 0..n {
        source.push_str(&format!("module M{i}[type X, module F[module T]]; "));
    }
    for i in 0..n {
        source.push_str(&format!("specialize[type X, module F[module T = M{}[X, Some]]] module M{i}[X, F] {{ public alias R = Integer }} ", (i + 1) % n));
    }
    source.push_str(
        "module Test { public alias A = M0[Integer, Some].R; public alias Good = Integer }",
    );
    support::program_with_depth(&source, 65536, |s, scope| {
        let view = s.core.symbol(s.core.names(scope).get("A").unwrap());
        let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
        let error = s
            .resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
            .unwrap_err();
        assert_eq!(error.code, "E_ALIAS_CYCLE");
        resolve(s, scope, "Good");
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
    });
}

#[test]
fn mixed_cycles_share_one_linear_source_aware_retirement_pass() {
    // scheduler/mixed_cycle
    for n in [4, 16] {
        mixed_cycle_work(n);
    }
}

fn causal_source(n: usize, shape: &str) -> (String, Vec<String>) {
    let numbers = (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    if shape == "x15_fixed" {
        return (
            format!(
                "module Rec[value K:Integer,...Xs]; specialize[value K:Integer] module Rec[K] {{public alias Result=Integer}} specialize[value K:Integer,value H:Integer,...T] module Rec[K,H,T...] requires supports(Aux[K,0,T...]) {{public alias Result=Integer}} module Aux[value K:Integer,...Xs]; specialize[value K:Integer,value Z:Integer,...T] module Aux[K,Z,T...] requires supports(Rec[K,T...]) {{public alias Result=Integer}} module Test {{public alias A=Rec[7,{numbers}].Result}}"
            ),
            vec!["A".into()],
        );
    }
    if shape == "x15" {
        return (
            format!(
                "module Rec[...Xs]; specialize module Rec[] {{public alias Result=Integer}} specialize[value H:Integer,...T] module Rec[H,T...] requires supports(Aux[0,T...]) {{public alias Result=Integer}} module Aux[...Xs]; specialize[value Z:Integer,...T] module Aux[Z,T...] requires supports(Rec[T...]) {{public alias Result=Integer}} module Test {{public alias A=Rec[{numbers}].Result}}"
            ),
            vec!["A".into()],
        );
    }
    let mut source = format!(
        "module Tuple[...Xs] {{}} module Chk[module X]; specialize module Chk[Tuple[{numbers}]] {{public alias Result=Integer}} "
    );
    let mut aliases = String::new();
    let mut names = Vec::new();
    for i in 0..n {
        source.push_str(&format!("module F{i}[module M] {{public alias Result=Text}} specialize[module M] module F{i}[M] requires supports(Chk[M]) {{public alias Result=Integer}} "));
        if shape.starts_with("x14_projected") {
            source.push_str(&format!("module G{i}[module M] {{public alias Result=Text}} specialize[module M] module G{i}[M] requires supports(F{i}[M].Result) {{public alias Result=Integer}} "));
            aliases.push_str(&format!("public alias A{i}=G{i}[TT].Result;"));
        } else {
            source.push_str(&format!("module G{i}[value K] {{public alias Result=Text}} specialize[value K] module G{i}[K] requires supports(F{i}[Test.TT].Result) {{public alias Result=Integer}} "));
            aliases.push_str(&format!("public alias A{i}=G{i}[0].Result;"));
        }
        names.push(format!("A{i}"));
    }
    let actual = if shape.ends_with("failure") {
        (1..=n)
            .map(|i| {
                if i == n {
                    (i + 1).to_string()
                } else {
                    i.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(",")
    } else {
        numbers
    };
    source.push_str(&format!(
        "module Test {{public alias TT=Tuple[{actual}];{aliases}}}"
    ));
    (source, names)
}
fn causal_work(n: usize, shape: &str) {
    let (source, mut names) = causal_source(n, shape);
    support::program_with_depth(&source, 65536, |s, scope| {
        for _ in 0..2 {
            for name in &names {
                let value = resolve(s, scope, name);
                assert!(
                    matches!(s.store.term(s.store.unalias(value)),Term::Nominal{symbol,..} if s.core.symbol(*symbol).name=="Integer")
                );
            }
            names.reverse();
        }
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
    });
}
#[test]
fn causal_variadic_growth() {
    for shape in [
        "x14",
        "x14_failure",
        "x14_projected",
        "x14_projected_failure",
        "x15",
        "x15_fixed",
    ] {
        // scheduler/causal_work:x14, scheduler/causal_work:x14_failure,
        // scheduler/causal_work:x14_projected, scheduler/causal_work:x14_projected_failure,
        // scheduler/causal_work:x15 and scheduler/causal_work:x15_fixed.
        for n in [4, 16] {
            causal_work(n, shape);
        }
    }
}

#[test]
fn small_prefix_tail_composition_matches_the_exact_definition() {
    causal_work(4, "x15");
    causal_work(4, "x15_fixed");
    causal_work(4, "x14_projected");
}

// The two proof-report delta rows were dropped from the growth registry.
// Their query inputs are covered by scheduler/causal_work:x15 and
// scheduler/causal_work:x15_fixed. Keep the small queries as facade checks.
fn check_result(n: usize, shape: &str) {
    let (source, _) = causal_source(n, shape);
    support::program_with_depth(&source, 65536, |s, scope| {
        let term = resolve(s, scope, "A");
        assert!(
            matches!(s.store.term(s.store.unalias(term)), Term::Nominal { symbol, .. }
                if s.core.symbol(*symbol).name == "Integer")
        );
        assert_eq!(resolve(s, scope, "A"), term);
        assert!(s.route_audit.root.is_empty());
        assert!(s.route_audit.in_task.is_empty());
    });
}

#[test]
fn fixed_parameter_results_survive_fresh_sessions() {
    for _ in 0..2 {
        check_result(8, "x15_fixed");
    }
}

// Former growth row fixed_parameters_do_not_force_eager_tail_reporting.
#[test]
fn fixed_parameter_results_survive_longer_tails() {
    for n in [4, 16] {
        check_result(n, "x15_fixed");
    }
}

#[test]
fn prefix_tail_result_is_stable_on_a_warm_read() {
    check_result(8, "x15");
}

// Former growth row exact_proof_reporting_growth_gate.
#[test]
fn prefix_tail_results_survive_longer_tails() {
    for n in [4, 8, 16] {
        check_result(n, "x15");
    }
}
fn causal_failure_work(n: usize) {
    let (source, _) = causal_source(n, "x15");
    let source = source.replace(
        "specialize module Rec[] {public alias Result=Integer}",
        "specialize module Rec[] requires evaluate(false) {public alias Result=Integer}",
    );
    support::program_with_depth(&source, 65536, |s, scope| {
        for _ in 0..2 {
            let symbol = s.core.names(scope).get("A").unwrap();
            let view = s.core.symbol(symbol);
            let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
            let error = s
                .resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
                .unwrap_err();
            assert_eq!(error.code, "E_NO_SPECIALIZATION");
        }
        assert!(s.route_audit.root.is_empty());
        assert!(s.route_audit.in_task.is_empty());
    });
}
#[test]
fn shared_prefix_tail_failures_keep_linear_semantic_work() {
    // scheduler/causal_failure
    for n in [4, 16] {
        causal_failure_work(n);
    }
}

fn recursive_family_forwarding_work(n: usize) {
    let input = std::iter::repeat_n("Text", n).collect::<Vec<_>>().join(",");
    let source = format!(
        "alias Call[module F[...Args],...Xs]=F[Xs...]
         module Count[...Xs];
         specialize module Count[] {{public alias Result=Integer}}
         specialize[type H,...T] module Count[H,T...] {{public alias Result=Call[Count,T...].Result}}
         module Test {{public alias A=Count[{input}].Result;public alias Expected=Integer}}"
    );
    support::program_with_depth(&source, 65536, |s, scope| {
        let actual = resolve(s, scope, "A");
        let expected = resolve(s, scope, "Expected");
        assert_eq!(s.store.unalias(actual), s.store.unalias(expected));
        let cold = s.metrics().0;
        assert_eq!(resolve(s, scope, "A"), actual);
        let warm = s.metrics().0;
        assert_eq!(warm.work.pack_elements, cold.work.pack_elements);
        assert_eq!(warm.packs.stored_elements, cold.packs.stored_elements);
        assert_eq!(
            warm.semantic_packs.stored_elements,
            cold.semantic_packs.stored_elements
        );
        assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
        assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
    });
}

#[test]
fn recursive_formed_family_forwarding_shares_captured_tails() {
    // scheduler/family_forwarding measures the whole script. Check the
    // additional work of the final read separately at both original sizes.
    for n in [64, 256] {
        recursive_family_forwarding_work(n);
    }
}
