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

/// (alias, expected alias or "" for an error, expected error code, retained route)
type Check = (&'static str, &'static str, &'static str, bool);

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
            vec![("Zero", "E0", "", true), ("One", "E1", "", true), ("Three", "E3", "", true)],
        ),
        (
            "value elements and a captured admission failure",
            format!("{SUM}\nmodule Test {{ public alias S0 = Sum[].Result; public alias S3 = Sum[1, 2, 3].Result;
                public alias Bad = Sum[1, \"x\"].Result; public alias E0 = 0; public alias E6 = 6 }}"),
            vec![("S0", "E0", "", true), ("S3", "E6", "", true), ("Bad", "", "E_NO_SPECIALIZATION", true)],
        ),
        (
            "written scalar candidate under a pack primary",
            "module Pick[...Args] { public alias Result = Boolean }
            specialize[value N:Integer] module Pick[N] { public alias Result = Integer }
            module Test { public alias A = Pick[1].Result; public alias B = Integer; public alias C = Pick[\"text\"].Result;
                public alias D = Boolean; public alias E = Pick[].Result; public alias F = Pick[1, 2].Result }"
                .to_owned(),
            vec![("A", "B", "", true), ("C", "D", "", true), ("E", "D", "", true), ("F", "D", "", true)],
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
            vec![("A", "B", "", true), ("C", "D", "", true), ("E", "B", "", true), ("Empty", "", "E_NO_SPECIALIZATION", true)],
        ),
        (
            "scalar guard beside a pack capture",
            "module G[...Xs] { public alias Result = Text }
            specialize[value H:Integer, ...T] module G[H, T...] requires evaluate(H > 0) { public alias Result = Integer }
            module Test { public alias A = G[1, Text].Result; public alias B = Integer; public alias C = G[-1, Text].Result;
                public alias D = Text; public alias E = G[2].Result }"
                .to_owned(),
            vec![("A", "B", "", true), ("C", "D", "", true), ("E", "B", "", true)],
        ),
        (
            "pack family owned by a specialization",
            "module Outer[type T];
            specialize[type X] module Outer[list[X]] { public module Inner[...Ys]; specialize module Inner[] { public alias Result = X } specialize[type H, ...Tail] module Inner[H, Tail...] { public alias Result = Inner[Tail...].Result } }
            module Test { public alias A = Outer[list[Integer]].Inner[Text, Boolean].Result; public alias B = Integer;
                public alias C = Outer[list[Text]].Inner[].Result; public alias D = Text }"
                .to_owned(),
            vec![("A", "B", "", true), ("C", "D", "", true)],
        ),
        (
            "expansion of an already formed captured pack",
            format!("{SUM}\nmodule Forward[...Ys] {{ public alias Result = Sum[Ys...].Result }}
            module Test {{ public alias A = Forward[1, 2, 3].Result; public alias B = 6; public alias Bad = Forward[1, true].Result }}"),
            vec![("A", "B", "", true), ("Bad", "", "E_NO_SPECIALIZATION", true)],
        ),
        (
            "scalar default on a candidate under a pack primary",
            "module Pick[...Args] { public alias Result = Boolean }
            specialize[value N:Integer = 5] module Pick[N] { public alias Result = N }
            module Test { public alias A = Pick[1].Result; public alias One = 1; public alias B = Pick[].Result;
                public alias D = Boolean; public alias C = Pick[1, 2].Result }"
                .to_owned(),
            vec![("A", "One", "", true), ("B", "D", "", true), ("C", "D", "", true)],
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
            vec![("Z", "E0", "", true), ("O", "E1", "", true), ("W", "D", "", true)],
        ),
        (
            "entry requirement on a pack primary",
            "module Req[...Xs] requires evaluate(true) { public alias Result = Boolean }
            specialize[type H, ...T] module Req[H, T...] requires evaluate(true) { public alias Result = H }
            module Test { public alias A = Req[Text, Integer].Result; public alias T = Text;
                public alias E = Req[].Result; public alias D = Boolean }"
                .to_owned(),
            vec![("A", "T", "", true), ("E", "D", "", true)],
        ),
    ]
}

fn check(
    session: &mut Session<'_>,
    scope: garns_resolver::declarations::model::ScopeId,
    item: Check,
    route: bool,
    label: &str,
) {
    let (alias, expected, code, retained) = item;
    let before = session.store.counters.retained_runs;
    let actual = resolve(session, scope, alias);
    let routed = session.store.counters.retained_runs > before;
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
    if route {
        assert_eq!(routed, retained, "{label}: {alias} route");
    }
}

/// Closure case 4: outcomes equal the existing route's (recorded before the
/// eligibility change), now produced by retained selection.
#[test]
fn flat_pack_selection_is_retained_with_the_existing_outcomes() {
    for (label, source, checks) in programs() {
        program(&source, |s, scope| {
            for &item in &checks {
                check(s, scope, item, true, label);
            }
        });
    }
}

/// Cold queries in two orders give the same results; a second pass reuses the
/// completed selections without new retained runs, tasks or records.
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
                    check(s, scope, item, false, label);
                }
                let c = &s.store.counters;
                let cold = (
                    c.retained_runs,
                    c.retained_tasks,
                    c.selection_records,
                    c.retained_admissions,
                );
                for &(alias, expected, code, _) in &order {
                    check(s, scope, (alias, expected, code, false), true, label);
                }
                let c = &s.store.counters;
                assert_eq!(
                    cold,
                    (
                        c.retained_runs,
                        c.retained_tasks,
                        c.selection_records,
                        c.retained_admissions
                    ),
                    "{label}: warm"
                );
            });
        }
    }
}

/// One decision record per memoized selection and one entry per candidate.
#[test]
fn shared_tail_ranking_records_one_entry_per_candidate() {
    let (_, source, _) = programs()
        .into_iter()
        .find(|p| p.0 == "shared-tail ranking")
        .unwrap();
    program(&source, |s, scope| {
        let (records, candidates) = (
            s.store.counters.selection_records,
            s.store.counters.selection_candidates,
        );
        resolve(s, scope, "A").unwrap();
        assert_eq!(s.store.counters.selection_records - records, 1);
        assert_eq!(s.store.counters.selection_candidates - candidates, 2);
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
            let pair = s.core.lookup("Pair", scope).unwrap();
            assert_eq!(resolve(s, scope, "A").unwrap(), resolve(s, scope, "B").unwrap());
            assert_eq!(s.route_selections(pair), (1, 0));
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
    for (pack, child) in [(true, SUM.to_owned()), (false, "module Sum[value H:Integer, value J:Integer];
        specialize[value H:Integer, value J:Integer] module Sum[H, J] { public alias Result = H + J }".to_owned())] {
        program(
            &format!("{child}
            module Use[value K] {{ public alias Result = Text }}
            specialize[value K] module Use[K] requires supports(Sum[K, 1]) {{ public alias Result = Integer }}
            module Outer[value K] {{ public alias Result = Text }}
            specialize[value K] module Outer[K] requires supports(Use[K]) {{ public alias Result = Integer }}
            module Test {{ public alias A = Use[2].Result; public alias I = Integer; public alias T = Text; public alias B = Use[\"x\"].Result;
                public alias Deep = Outer[\"x\"].Result }}"),
            |s, scope| {
                let used = s.core.lookup("Use", scope).unwrap();
                for _ in 0..2 {
                    assert_eq!(resolve(s, scope, "A").unwrap(), resolve(s, scope, "I").unwrap());
                    assert_eq!(resolve(s, scope, "B").unwrap(), resolve(s, scope, "T").unwrap());
                    // Depth 2: Use["x"] resolves (to Text), so Outer's support holds.
                    assert_eq!(resolve(s, scope, "Deep").unwrap(), resolve(s, scope, "I").unwrap());
                }
                assert_eq!(s.route_selections(used), (2, 0));
                assert_eq!(s.store.counters.support_structural_atoms > 0, pack);
            },
        );
    }
}

fn count_work(size: usize) -> Vec<(&'static str, u64)> {
    let items = vec!["Integer"; size].join(", ");
    let source = format!(
        "{COUNT}\nmodule Test {{ public alias Cold = Count[{items}].Result; public alias Expected = {size} }}"
    );
    let mut work = Vec::new();
    program(&source, |s, scope| {
        let expected = resolve(s, scope, "Expected").unwrap();
        let start = s.store.counters.clone();
        assert_eq!(resolve(s, scope, "Cold").unwrap(), expected);
        let c = &s.store.counters;
        // M1/M1b: the member read is one retained graph containing the root
        // selection and one member call per suffix, instead of one retained
        // run per suffix.
        assert_eq!(c.retained_runs - start.retained_runs, 1, "one member graph");
        assert!(
            c.source_alias_bodies - start.source_alias_bodies >= size as u64,
            "alias producers cover the suffixes"
        );
        work = vec![
            (
                "alias bodies",
                c.source_alias_bodies - start.source_alias_bodies,
            ),
            (
                "alias projections",
                c.source_alias_projections - start.source_alias_projections,
            ),
            (
                "alias projection nodes",
                c.source_alias_projection_nodes - start.source_alias_projection_nodes,
            ),
            ("runs", c.retained_runs - start.retained_runs),
            ("tasks", c.retained_tasks - start.retained_tasks),
            ("polls", c.retained_polls - start.retained_polls),
            ("requests", c.retained_requests - start.retained_requests),
            ("joins", c.retained_join_slots - start.retained_join_slots),
            ("records", c.selection_records - start.selection_records),
            (
                "candidates",
                c.selection_candidates - start.selection_candidates,
            ),
            ("causes", c.selection_causes - start.selection_causes),
            ("paths", c.selection_paths - start.selection_paths),
            (
                "projections",
                c.selection_projections - start.selection_projections,
            ),
            (
                "preflight requests",
                c.retained_preflight_requests - start.retained_preflight_requests,
            ),
            (
                "preflight headers",
                c.retained_preflight_headers - start.retained_preflight_headers,
            ),
            ("pattern steps", c.pattern_steps - start.pattern_steps),
            ("pack elements", c.pack_elements - start.pack_elements),
            ("terms", c.terms - start.terms),
            ("environments", c.environments - start.environments),
            ("bindings", c.bindings - start.bindings),
            ("markers", c.retained_markers - start.retained_markers),
            (
                "stalls",
                c.retained_stall_passes - start.retained_stall_passes,
            ),
        ];
    });
    work
}

/// Shared tails: a 1,024-element chain does at most 4.5x the work of 256.
#[test]
fn shared_tail_recursion_grows_linearly() {
    let small = count_work(256);
    let large = count_work(1024);
    for ((name, a), (_, b)) in small.iter().zip(&large) {
        eprintln!("count 256/1024: {name} = {a}/{b}");
    }
    for ((name, a), (_, b)) in small.into_iter().zip(large) {
        assert!(b * 10 <= a.max(1) * 45, "{name}: {a} -> {b} exceeds 4.5x");
    }
}
