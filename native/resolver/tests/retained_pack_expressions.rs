//! Pack-dependent expressions on the production scheduler. Unknown-length
//! packs remain pending; concrete rebinding and warm reuse preserve outcomes.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

/// (alias, expected alias or PENDING, diagnostic code for an error).
type Check = (&'static str, &'static str, &'static str);

const SUM: &str = "module Sum[...Xs];
    specialize module Sum[] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Sum[H, T...] { public alias Result = H + Sum[T...].Result }";
const TUPLE: &str = "module Tuple[...Items] {}";

fn programs() -> Vec<(&'static str, String, Vec<Check>)> {
    vec![
        (
            "pack length guard",
            "module Many[...Xs] { public alias Result = Text }
            specialize[type H, ...Xs] module Many[H, Xs...] requires evaluate(pack_length[Xs...] > 0) { public alias Result = Integer }
            module Test { public alias I = Integer; public alias T = Text;
                public alias Zero = Many[].Result; public alias One = Many[Integer].Result;
                public alias Two = Many[Integer, Text].Result; public alias Three = Many[Integer, Text, Boolean].Result }"
                .to_owned(),
            vec![
                ("Zero", "T", ""),
                ("One", "T", ""),
                ("Two", "I", ""),
                ("Three", "I", ""),
            ],
        ),
        (
            "pack element and pack index guards",
            "module First[...Xs] { public alias Result = Text }
            specialize[value H:Integer, ...T] module First[H, T...] requires evaluate(pack_element[0, T...] == H) { public alias Result = Integer }
            module Second[...Xs] { public alias Result = Text }
            specialize[value H:Integer, ...T] module Second[H, T...] requires evaluate(T...[0] > H) { public alias Result = Integer }
            module Test { public alias I = Integer; public alias T = Text;
                public alias Same = First[1, 1].Result; public alias Differ = First[1, 2].Result;
                public alias Short = First[1].Result; public alias Wrong = First[1, \"x\"].Result;
                public alias Up = Second[1, 5, 0].Result; public alias Down = Second[5, 1].Result;
                public alias Missing = Second[5].Result }"
                .to_owned(),
            vec![
                ("Same", "I", ""),
                ("Differ", "T", ""),
                ("Short", "T", ""),
                ("Wrong", "T", ""),
                ("Up", "I", ""),
                ("Down", "T", ""),
                ("Missing", "T", ""),
            ],
        ),
        (
            "written index failures stay hard",
            "module Bad[...Xs] { public alias Result = Text }
            specialize[type H, ...T] module Bad[H, T...] requires evaluate(pack_length[T...] > \"x\") { public alias Result = Integer }
            module Closed[...Xs] { public alias Result = Text }
            specialize[value H:Integer, ...T] module Closed[H, T...] requires evaluate(pack_element[true, T...] == H) { public alias Result = Integer }
            module Test { public alias A = Bad[Integer, Text].Result; public alias B = Closed[1, 1].Result }"
                .to_owned(),
            vec![("A", "", "E_CONSTANT_OPERAND_TYPE"), ("B", "", "E_PACK_INDEX")],
        ),
        (
            "pending pack length against an outer value",
            "module Holder[value V:Integer] {
                public module P[...Xs] { public alias Result = Text }
                specialize[type H, ...Xs] module P[H, Xs...] requires evaluate(pack_length[Xs...] > V) { public alias Result = Integer }
                public alias Result = P[Integer, Text, Text].Result
            }
            module Test { public alias Open = Holder.Result; public alias Yes = Holder[1].Result;
                public alias No = Holder[5].Result; public alias I = Integer; public alias T = Text }"
                .to_owned(),
            vec![
                ("Open", "PENDING", ""),
                ("Yes", "I", ""),
                ("No", "T", ""),
            ],
        ),
        (
            "unbound outer pack and index remain pending",
            "module Holder[...Ys] {
                public module P[...Xs] { public alias Result = Text }
                specialize[type H, ...Xs] module P[H, Xs...] requires evaluate(pack_length[Ys...] > 1) { public alias Result = Integer }
                public alias Result = P[Integer].Result
            }
            module Index[value V:Integer] {
                public module Q[...Xs] { public alias Result = Text }
                specialize[value H:Integer, ...Xs] module Q[H, Xs...] requires evaluate(Xs...[V] > H) { public alias Result = Integer }
                public alias Result = Q[1, 5].Result
            }
            module Test { public alias I = Integer; public alias T = Text;
                public alias OuterPack = Holder.Result; public alias BoundPack = Holder[1, 2].Result;
                public alias OpenIndex = Index.Result; public alias BoundIndex = Index[0].Result }"
                .to_owned(),
            vec![
                ("OuterPack", "PENDING", ""),
                ("BoundPack", "I", ""),
                ("OpenIndex", "PENDING", ""),
                ("BoundIndex", "I", ""),
            ],
        ),
        (
            "entry requirement over a pack",
            "module Small[...Xs] requires evaluate(pack_length[Xs...] < 3) { public alias Result = Integer }
            module Test { public alias I = Integer; public alias Ok = Small[1, 2].Result; public alias Big = Small[1, 2, 3].Result }"
                .to_owned(),
            vec![("Ok", "I", ""), ("Big", "", "E_TEMPLATE_REQUIREMENT")],
        ),
        (
            "pack expansion in a support guard",
            format!("{SUM}
            module Use[...Xs] {{ public alias Result = Text }}
            specialize[...Xs] module Use[Xs...] requires supports(Sum[Xs...]) {{ public alias Result = Integer }}
            module Mixed[...Xs] {{ public alias Result = Text }}
            specialize[...Xs] module Mixed[Xs...] requires supports(Sum[1, Xs...]) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Empty = Use[].Result; public alias Good = Use[1, 2].Result; public alias Bad = Use[\"x\", 2].Result;
                public alias MixedEmpty = Mixed[].Result; public alias MixedBad = Mixed[true].Result }}"),
            vec![
                ("Empty", "I", ""),
                ("Good", "I", ""),
                ("Bad", "T", ""),
                ("MixedEmpty", "I", ""),
                ("MixedBad", "I", ""),
            ],
        ),
        (
            "non-deduced scalar beside a pack capture",
            "module Off[...Xs] { public alias Result = Text }
            specialize[value K:Integer, ...Rest] module Off[K, K + 1, Rest...] requires evaluate(pack_length[Rest...] < 2) { public alias Result = Integer }
            module Holder[value V:Integer] { public alias Result = Off[1, V].Result }
            module Test { public alias I = Integer; public alias T = Text;
                public alias Match = Off[1, 2].Result; public alias Tail = Off[1, 2, Text].Result;
                public alias Long = Off[1, 2, Text, Text].Result; public alias Mismatch = Off[1, 3].Result;
                public alias Kind = Off[\"a\", 2].Result; public alias Open = Holder.Result; public alias Bound = Holder[2].Result }"
                .to_owned(),
            vec![
                ("Match", "I", ""),
                ("Tail", "I", ""),
                ("Long", "T", ""),
                ("Mismatch", "T", ""),
                ("Kind", "T", ""),
                ("Open", "PENDING", ""),
                ("Bound", "I", ""), // the same Off[1, 2] instance as Match
            ],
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
    let outcome = match (&actual, expected) {
        (Err(error), "") => error.code == code,
        (Ok(term), "PENDING") => session.store.contains_dependent(*term),
        (Ok(term), want) if !want.is_empty() && want != "PENDING" => {
            resolve(session, scope, want).ok() == Some(*term)
        }
        _ => false,
    };
    assert!(
        outcome,
        "{label}: {alias}: {:?}",
        actual.map_err(|e| e.code)
    );
    support::assert_scheduler_roots(session);
}

/// The production scheduler enforces the accepted pack-expression outcomes.
#[test]
fn pack_expressions_are_retained_with_the_existing_outcomes() {
    for (label, source, checks) in programs() {
        program(&source, |s, scope| {
            for &item in &checks {
                check(s, scope, item, label);
            }
        });
    }
}

/// Both query orders reuse completed root requests on the warm pass.
#[test]
fn caller_order_and_warm_repeats_reuse_completed_pack_expressions() {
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
                let cold_tasks = s.metrics().1.unique_tasks;
                assert!(cold_tasks > 0, "{label}: cold");
                for &item in &order {
                    check(s, scope, item, label);
                }
                assert_eq!(s.metrics().1.unique_tasks, cold_tasks, "{label}: warm");
                assert_eq!(cold, s.route_audit.scheduler, "{label}: warm");
            });
        }
    }
}

/// A support guard accepts the expanded pack.
#[test]
fn support_expansions_compose_structural_atoms() {
    program(
        &format!("{SUM}
        module Use[...Xs] {{ public alias Result = Text }}
        specialize[...Xs] module Use[Xs...] requires supports(Sum[Xs...]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[1, 2].Result; public alias I = Integer }}"),
        |s, scope| {
            let want = resolve(s, scope, "I").unwrap();
            assert_eq!(resolve(s, scope, "A").unwrap(), want);
        },
    );
}

fn check_result(source: &str, alias: &str, expected: &str) {
    program(source, |s, scope| {
        let want = resolve(s, scope, expected).unwrap();
        assert_eq!(resolve(s, scope, alias).unwrap(), want, "{alias}");
    });
}

fn numbers(size: usize) -> String {
    (1..=size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// A pack-length guard at every level of a shared-tail recursion.
fn guarded_tail(size: usize) {
    check_result(
        &format!("module Count[...Xs];
        specialize module Count[] {{ public alias Result = 0 }}
        specialize[value H:Integer, ...T] module Count[H, T...] requires evaluate(pack_length[T...] >= 0) {{ public alias Result = Count[T...].Result + 1 }}
        module Test {{ public alias A = Count[{}].Result; public alias N = {size} }}", numbers(size)),
        "A",
        "N",
    )
}

/// One last-element guard over a large captured pack.
fn last_element(size: usize) {
    check_result(
        &format!("module Last[...Xs] {{ public alias Result = Text }}
        specialize[value H:Integer, ...T] module Last[H, T...] requires evaluate(pack_element[pack_length[T...] - 1, T...] == {size}) {{ public alias Result = Integer }}
        module Test {{ public alias A = Last[{}].Result; public alias I = Integer }}", numbers(size)),
        "A",
        "I",
    )
}

/// A support guard expanding a large captured pack.
fn expansion_support(size: usize) {
    check_result(
        &format!("{SUM}
        module Use[...Xs] {{ public alias Result = Text }}
        specialize[...Xs] module Use[Xs...] requires supports(Sum[Xs...]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[{}].Result; public alias I = Integer }}", numbers(size)),
        "A",
        "I",
    )
}

/// The D-28 non-deduced generator: n non-deduced pattern elements K + i beside
/// a pack capture, replayed and rechecked once.
fn non_deduced(size: usize) {
    let pattern = (1..size)
        .map(|i| format!("K + {i}"))
        .collect::<Vec<_>>()
        .join(", ");
    check_result(
        &format!("module Off[...Xs] {{ public alias Result = Text }}
        specialize[value K:Integer, ...Rest] module Off[K, {pattern}, Rest...] {{ public alias Result = Integer }}
        module Test {{ public alias A = Off[{}, Text].Result; public alias I = Integer }}", numbers(size)),
        "A",
        "I",
    )
}

/// Full-size conformance generator `pack_expressions/guarded_tail`
#[test]
fn a_pack_length_guard_checks_each_tail() {
    guarded_tail(8);
    guarded_tail(32);
}

/// Full-size conformance generator `pack_expressions/last_element`
#[test]
fn a_guard_can_read_the_last_element() {
    last_element(8);
    last_element(32);
}

/// Full-size conformance generator `pack_expressions/expansion_support`
#[test]
fn support_checks_the_expanded_pack() {
    expansion_support(8);
    expansion_support(32);
}

/// Full-size conformance generator `pack_expressions/non_deduced`
#[test]
fn non_deduced_patterns_are_checked_beside_a_pack() {
    non_deduced(8);
    non_deduced(32);
}

/// Repeated certification of one bound pack: k guard uses of the enclosing
/// module's `Ys` over n bound elements, with k = n. Preflight certifies the
/// bound array once; without the array certificate each use rescans it (n * k).
fn repeated_certification(size: usize) {
    let uses = (0..size)
        .map(|i| format!("pack_element[{i}, Ys...] > 0"))
        .collect::<Vec<_>>()
        .join(" and ");
    check_result(
        &format!("module Holder[...Ys] {{
            public module P[...Xs] {{ public alias Result = Text }}
            specialize[type H, ...Xs] module P[H, Xs...] requires evaluate({uses}) {{ public alias Result = Integer }}
            public alias Result = P[Integer].Result
        }}
        module Test {{ public alias A = Holder[{}].Result; public alias I = Integer }}", numbers(size)),
        "A",
        "I",
    )
}

/// Full-size conformance generator `pack_expressions/repeated_certification`
#[test]
fn guards_can_reuse_one_bound_pack() {
    repeated_certification(8);
    repeated_certification(32);
}
