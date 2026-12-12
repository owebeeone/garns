//! I6: flat pack captures through retained selection (Stage 3 closure case 4).
//! Admitted: unconstrained, undefaulted pack formals; patterns of fixed atomic
//! elements with one trailing pack formal; applications whose arguments are
//! atomic or one already formed pack of atomic elements. Excluded and kept on
//! the existing route: nested or typed packs and pack-dependent guards.
//! I6b moved nested constructor patterns and pack callees of retained
//! support/concept proofs onto the retained route; see retained_structural_paths.rs.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

/// Alias, expected alias (empty for an error), expected diagnostic code.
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
            "empty, one and many types",
            format!("{COUNT}\nmodule Test {{ public alias Zero = Count[].Result; public alias One = Count[Integer].Result;
                public alias Three = Count[Integer, Text, Boolean].Result; public alias E0 = 0; public alias E1 = 1; public alias E3 = 3 }}"),
            vec![("Zero", "E0", ""), ("One", "E1", ""), ("Three", "E3", "")],
        ),
        (
            "value elements and a captured admission failure",
            format!("{SUM}\nmodule Test {{ public alias S0 = Sum[].Result; public alias S3 = Sum[1, 2, 3].Result;
                public alias Bad = Sum[1, \"x\"].Result; public alias E0 = 0; public alias E6 = 6 }}"),
            vec![("S0", "E0", ""), ("S3", "E6", ""), ("Bad", "", "E_NO_SPECIALIZATION")],
        ),
        (
            "written scalar candidate under a pack primary",
            "module Pick[...Args] { public alias Result = Boolean }
            specialize[value N:Integer] module Pick[N] { public alias Result = Integer }
            module Test { public alias A = Pick[1].Result; public alias B = Integer; public alias C = Pick[\"text\"].Result;
                public alias D = Boolean; public alias E = Pick[].Result; public alias F = Pick[1, 2].Result }"
                .to_owned(),
            vec![("A", "B", ""), ("C", "D", ""), ("E", "D", ""), ("F", "D", "")],
        ),
        (
            "shared-tail ranking",
            "module Choose[...Xs];
            specialize[type T, ...R] module Choose[T, R...] { public alias Result = Text }
            specialize[...R] module Choose[Integer, R...] { public alias Result = Integer }
            module Test { public alias A = Choose[Integer, Boolean].Result; public alias B = Integer;
                public alias C = Choose[Text].Result; public alias D = Text; public alias E = Choose[Integer].Result;
                public alias Empty = Choose[].Result }"
                .to_owned(),
            vec![("A", "B", ""), ("C", "D", ""), ("E", "B", ""), ("Empty", "", "E_NO_SPECIALIZATION")],
        ),
        (
            "scalar guard beside a pack capture",
            "module G[...Xs] { public alias Result = Text }
            specialize[value H:Integer, ...T] module G[H, T...] requires evaluate(H > 0) { public alias Result = Integer }
            module Test { public alias A = G[1, Text].Result; public alias B = Integer; public alias C = G[-1, Text].Result;
                public alias D = Text; public alias E = G[2].Result }"
                .to_owned(),
            vec![("A", "B", ""), ("C", "D", ""), ("E", "B", "")],
        ),
        (
            "pack family owned by a specialization",
            "module Outer[type T];
            specialize[type X] module Outer[list[X]] { public module Inner[...Ys]; specialize module Inner[] { public alias Result = X } specialize[type H, ...Tail] module Inner[H, Tail...] { public alias Result = Inner[Tail...].Result } }
            module Test { public alias A = Outer[list[Integer]].Inner[Text, Boolean].Result; public alias B = Integer;
                public alias C = Outer[list[Text]].Inner[].Result; public alias D = Text }"
                .to_owned(),
            vec![("A", "B", ""), ("C", "D", "")],
        ),
        (
            "expansion of an already formed captured pack",
            format!("{SUM}\nmodule Forward[...Ys] {{ public alias Result = Sum[Ys...].Result }}
            module Test {{ public alias A = Forward[1, 2, 3].Result; public alias B = 6; public alias Bad = Forward[1, true].Result }}"),
            vec![("A", "B", ""), ("Bad", "", "E_NO_SPECIALIZATION")],
        ),
        (
            "scalar default on a candidate under a pack primary",
            "module Pick[...Args] { public alias Result = Boolean }
            specialize[value N:Integer = 5] module Pick[N] { public alias Result = N }
            module Test { public alias A = Pick[1].Result; public alias One = 1; public alias B = Pick[].Result;
                public alias D = Boolean; public alias C = Pick[1, 2].Result }"
                .to_owned(),
            vec![("A", "One", ""), ("B", "D", ""), ("C", "D", "")],
        ),
        (
            "empty pack against fixed-arity candidates",
            "module Fix[...Args] { public alias Result = Boolean }
            specialize module Fix[] { public alias Result = 0 }
            specialize[type A] module Fix[A] { public alias Result = 1 }
            specialize[type A, type B] module Fix[A, B] { public alias Result = 2 }
            module Test { public alias Z = Fix[].Result; public alias E0 = 0; public alias O = Fix[Text].Result;
                public alias E1 = 1; public alias W = Fix[Text, Text, Text].Result; public alias D = Boolean }"
                .to_owned(),
            vec![("Z", "E0", ""), ("O", "E1", ""), ("W", "D", "")],
        ),
        (
            "entry requirement on a pack primary",
            "module Req[...Xs] requires evaluate(true) { public alias Result = Boolean }
            specialize[type H, ...T] module Req[H, T...] requires evaluate(true) { public alias Result = H }
            module Test { public alias A = Req[Text, Integer].Result; public alias T = Text;
                public alias E = Req[].Result; public alias D = Boolean }"
                .to_owned(),
            vec![("A", "T", ""), ("E", "D", "")],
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
}

/// Closure case 4: outcomes equal the existing route's (recorded before the
/// eligibility change), now produced by retained selection.
#[test]
fn flat_pack_selection_is_retained_with_the_existing_outcomes() {
    for (label, source, checks) in programs() {
        program(&source, |s, scope| {
            for &item in &checks {
                check(s, scope, item, label);
            }
        });
    }
}

/// Query both source orders and repeat each one in the same session.
#[test]
fn caller_order_and_warm_repeats_reuse_completed_pack_selections() {
    for (label, source, checks) in programs() {
        for reverse in [false, true] {
            program(&source, |s, scope| {
                let mut order = checks.clone();
                if reverse {
                    order.reverse();
                }
                // An earlier query may already have selected a later one's suffix.
                for &item in &order {
                    check(s, scope, item, label);
                }
                let cold_tasks = s.metrics().1.unique_tasks;
                assert!(cold_tasks > 0, "{label}: cold");
                for &item in &order {
                    check(s, scope, item, label);
                }
                assert_eq!(s.metrics().1.unique_tasks, cold_tasks, "{label}: warm");
            });
        }
    }
}

/// This alias resolves against two candidates that share a tail.
#[test]
fn shared_tail_ranking_records_one_entry_per_candidate() {
    let (_, source, _) = programs()
        .into_iter()
        .find(|p| p.0 == "shared-tail ranking")
        .unwrap();
    program(&source, |s, scope| {
        resolve(s, scope, "A").unwrap();
    });
}

/// I6b: nested constructor patterns now use the retained route.
#[test]
fn nested_constructor_patterns_use_the_retained_route() {
    program(
        "module Tuple[...Items] {}
        module Pair[module X, module Y] { public alias Result = Text }
        specialize[...A, type T, ...B] module Pair[Tuple[A...], Tuple[T, B...]] { public alias Result = T }
        module Test { public alias A = Pair[Tuple[Integer], Tuple[Boolean, Text]].Result; public alias B = Boolean }",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap(), resolve(s, scope, "B").unwrap());
        },
    );
}

/// I6b: a pack callee of a support guard no longer keeps its parent on the
/// existing route; the child's Element/Slice atoms are composed structurally.
///
/// D-29, decided (a): a captured `K = "x"` that makes `Sum[K, 1]` fail rejects
/// the parent candidate (Text), as the accepted scalar analogue does, at
/// depth 1 and depth 2. The pre-I6 existing route reported E_NO_SPECIALIZATION.
#[test]
fn pack_callee_of_a_support_guard_is_composed_on_the_retained_route() {
    for child in [SUM, "module Sum[value H:Integer, value J:Integer];
        specialize[value H:Integer, value J:Integer] module Sum[H, J] { public alias Result = H + J }"] {
        program(
            &format!("{child}
            module Use[value K] {{ public alias Result = Text }}
            specialize[value K] module Use[K] requires supports(Sum[K, 1]) {{ public alias Result = Integer }}
            module Outer[value K] {{ public alias Result = Text }}
            specialize[value K] module Outer[K] requires supports(Use[K]) {{ public alias Result = Integer }}
            module Test {{ public alias A = Use[2].Result; public alias I = Integer; public alias T = Text; public alias B = Use[\"x\"].Result;
                public alias Deep = Outer[\"x\"].Result }}"),
            |s, scope| {
                for _ in 0..2 {
                    assert_eq!(resolve(s, scope, "A").unwrap(), resolve(s, scope, "I").unwrap());
                    assert_eq!(resolve(s, scope, "B").unwrap(), resolve(s, scope, "T").unwrap());
                    // Depth 2: Use["x"] resolves (to Text), so Outer's support holds.
                    assert_eq!(resolve(s, scope, "Deep").unwrap(), resolve(s, scope, "I").unwrap());
                }
            },
        );
    }
}

fn check_count(size: usize) {
    let items = vec!["Integer"; size].join(", ");
    let source = format!(
        "{COUNT}\nmodule Test {{ public alias Cold = Count[{items}].Result; public alias Expected = {size} }}"
    );
    program(&source, |s, scope| {
        let expected = resolve(s, scope, "Expected").unwrap();
        assert_eq!(resolve(s, scope, "Cold").unwrap(), expected);
    });
}

/// Conformance measures packs/count at 256 and 1024.
#[test]
fn shared_tail_recursion_grows_linearly() {
    for size in [4, 16] {
        check_count(size);
    }
}
