//! Member values and diagnostic reuse through the production scheduler.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

/// Alias, expected alias (empty for failure), and required diagnostic code.
type Check = (&'static str, &'static str, &'static str);

const COUNT: &str = "module Count[...Xs];
    specialize module Count[] { public alias Result = 0 }
    specialize[type H, ...Tail] module Count[H, Tail...] { public alias Result = Count[Tail...].Result + 1 }";
const SUM: &str = "module Sum[...Xs];
    specialize module Sum[] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Sum[H, T...] { public alias Result = H + Sum[T...].Result }";

fn programs() -> Vec<(&'static str, String, Vec<Check>)> {
    vec![
        (
            "shared-tail member recursion",
            format!("{COUNT}\n{SUM}
            module Test {{ public alias Zero = Count[].Result; public alias Three = Count[Integer, Text, Boolean].Result;
                public alias Six = Sum[1, 2, 3].Result; public alias E0 = 0; public alias E3 = 3; public alias E6 = 6 }}"),
            vec![("Zero", "E0", ""), ("Three", "E3", ""), ("Six", "E6", "")],
        ),
        (
            "nested member failure stays hard",
            format!("{SUM}
            module Test {{ public alias Bad = Sum[1, \"x\"].Result }}"),
            vec![("Bad", "", "E_NO_SPECIALIZATION")],
        ),
        (
            "member values through several families",
            format!("{SUM}
            module Twice[value N:Integer] {{ public alias Result = N + N }}
            module Mix[...Xs] {{ public alias Result = Sum[Xs...].Result * 2 + Twice[Sum[Xs...].Result].Result }}
            module Test {{ public alias A = Mix[1, 2].Result; public alias E = 12 }}"),
            vec![("A", "E", "")],
        ),
        (
            "guarded specializations choose the member body",
            "module Sign[value N:Integer] { public alias Result = 0 }
            specialize[value N:Integer] module Sign[N] requires evaluate(N > 0) { public alias Result = 1 }
            specialize[value N:Integer] module Sign[N] requires evaluate(N < 0) { public alias Result = -1 }
            module Test { public alias P = Sign[5].Result; public alias M = Sign[-5].Result; public alias Z = Sign[0].Result;
                public alias One = 1; public alias MinusOne = -1; public alias E0 = 0 }"
                .to_owned(),
            vec![("P", "One", ""), ("M", "MinusOne", ""), ("Z", "E0", "")],
        ),
        (
            "self-referential member is a cycle",
            "module Loop[value N:Integer] { public alias X = Loop[N].X }
            module Test { public alias A = Loop[1].X }"
                .to_owned(),
            vec![("A", "", "E_ALIAS_CYCLE")],
        ),
        (
            "shared failing child reports each caller's site",
            "module F[value K:Integer];
            specialize[value K:Integer] module F[K] requires evaluate(K > 0) { public alias R = K }
            module G[value K:Integer] { public alias R = F[K].R + 1 }
            specialize[value K:Integer] module G[K] requires evaluate(true) { public alias R = F[K].R + 1 }
            module H[value K:Integer] { public alias R = F[K].R + 2 }
            specialize[value K:Integer] module H[K] requires evaluate(true) { public alias R = F[K].R + 2 }
            module Test { public alias A = G[-1].R; public alias B = H[-1].R }"
                .to_owned(),
            vec![
                ("A", "", "E_NO_SPECIALIZATION"),
                ("B", "", "E_NO_SPECIALIZATION"),
            ],
        ),
        (
            "cycle through a member graph",
            "module Loop[value N:Integer] { public alias X = 0 }
            specialize[value N:Integer] module Loop[N] requires evaluate(N > 0) { public alias X = Loop[N].X + 1 }
            module Test { public alias A = Loop[1].X; public alias B = Loop[0].X; public alias E0 = 0 }"
                .to_owned(),
            vec![("A", "", "E_ALIAS_CYCLE"), ("B", "E0", "")],
        ),
        (
            "pack elements may be types; pack lengths are values",
            "module Index[...Args] { public alias First = Args...[0]; public alias Size = pack_length[Args...] }
            module Test { public alias First = Index[Integer, Text].First; public alias I = Integer;
                public alias Size = Index[Integer, Text].Size; public alias Two = 2 }"
                .to_owned(),
            vec![("First", "I", ""), ("Size", "Two", "")],
        ),
        (
            "type-valued members keep the existing route",
            "module Pick[type T] { public alias Result = T }
            module Test { public alias A = Pick[Integer].Result; public alias I = Integer }"
                .to_owned(),
            vec![("A", "I", "")],
        ),
    ]
}

fn check(
    session: &mut Session<'_>,
    scope: garns_resolver::declarations::model::ScopeId,
    item: Check,
    label: &str,
) {
    let (alias, expected, code) = item;
    let actual = resolve(session, scope, alias);
    if expected.is_empty() {
        assert_eq!(actual.unwrap_err().code, code, "{label}: {alias}");
    } else {
        let want = resolve(session, scope, expected).unwrap();
        assert_eq!(
            actual.unwrap_or_else(|e| panic!("{label}: {alias}: {e:?}")),
            want,
            "{label}: {alias}"
        );
    }
    assert!(
        session.route_audit.root.is_empty(),
        "{label}: legacy root transitions"
    );
    assert!(
        session.route_audit.in_task.is_empty(),
        "{label}: legacy nested transitions"
    );
}

#[test]
fn member_values_are_retained_graphs_with_the_existing_outcomes() {
    for (label, source, checks) in programs() {
        program(&source, |s, scope| {
            for &item in &checks {
                check(s, scope, item, label);
            }
        });
    }
}

#[test]
fn caller_order_and_warm_repeats_reuse_member_values() {
    for (label, source, checks) in programs() {
        for reverse in [false, true] {
            program(&source, |s, scope| {
                let mut order = checks.clone();
                if reverse {
                    order.reverse();
                }
                for &item in &order {
                    check(s, scope, item, label);
                }
                let cold = s.route_audit.scheduler.clone();
                for &item in &order {
                    check(s, scope, item, label);
                }
                if !label.contains("cycle") {
                    assert_eq!(s.route_audit.scheduler, cold, "{label}: warm");
                }
            });
        }
    }
}

fn chain(size: usize, sum: bool) {
    let (family, items) = if sum {
        (SUM, (1..=size).map(|_| "1").collect::<Vec<_>>().join(", "))
    } else {
        (COUNT, vec!["Integer"; size].join(", "))
    };
    let source = format!(
        "{family}\nmodule Test {{ public alias A = {}[{items}].Result; public alias N = {size} }}",
        if sum { "Sum" } else { "Count" }
    );
    program(&source, |s, scope| {
        let want = resolve(s, scope, "N").unwrap();
        assert_eq!(resolve(s, scope, "A").unwrap(), want);
        assert!(s.route_audit.root.is_empty());
        assert!(s.route_audit.in_task.is_empty());
    });
}

/// Full-size conformance generator `member_values/chain:type`
#[test]
fn type_member_chains_return_the_element_count() {
    chain(8, false);
    chain(32, false);
}

/// Full-size conformance generator `member_values/chain:sum`
#[test]
fn value_member_chains_return_the_sum() {
    chain(8, true);
    chain(32, true);
}
