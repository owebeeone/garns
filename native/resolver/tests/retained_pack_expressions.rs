//! I7: pack-dependent expressions on the retained route (Stage 3 closure case 5).
//!
//! Admitted: `pack_length[...]`, `pack_element[i, ...]` and `Xs...[i]` over an
//! unconstrained, undefaulted pack formal in scalar guards, requirements and
//! non-deduced pattern elements; `...` expansions of such a formal in support
//! and concept call arguments. Typed/defaulted packs, nested packs and member
//! uses of pack results remain on the existing route.
//!
//! Set `G6AU_LEGACY_ORACLE=1` with the pre-I7 eligibility to compare the same
//! table with the existing route; only `LEGACY_DIFFERENCES` may disagree.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

/// (alias; expected alias, "" for an error, or "PENDING"; error code; observed
/// family; its uncached root selections as (retained, existing route))
type Check = (&'static str, &'static str, &'static str, &'static str, Route);
type Route = (u64, u64);
const R: Route = (1, 0);
const E: Route = (0, 1);
const N: Route = (0, 0);

const SUM: &str = "module Sum[...Xs];
    specialize module Sum[] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Sum[H, T...] { public alias Result = H + Sum[T...].Result }";
const TUPLE: &str = "module Tuple[...Items] {}";

/// The only disagreements with the pre-I7 route, as (label, alias, legacy code;
/// "" for a legacy result that was not the expected pending one):
/// - `Short`, `Missing`: an index past the end of a captured empty pack in an
///   `evaluate` guard. The existing route reported hard E_PACK_INDEX; retained
///   rejects the candidate, as P3-083 requires for dependent index failures in
///   an immediate context. A written index failure stays hard (`B` above).
/// - `Wrong`: a captured Text element compared with an Integer. The existing
///   route reported hard E_CONSTANT_OPERAND_TYPE; retained rejects, as the
///   retained scalar analogue (`evaluate(J == H)` with J = "x") already does.
/// - `Open`: with `V` unbound, the existing route chose a concrete winner while
///   the guard `pack_length[Xs...] > V` was unresolved; retained stays pending
///   (D-20).
const LEGACY_DIFFERENCES: &[(&str, &str, &str)] = &[
    ("pack element and pack index guards", "Short", "E_PACK_INDEX"),
    ("pack element and pack index guards", "Missing", "E_PACK_INDEX"),
    ("pack element and pack index guards", "Wrong", "E_CONSTANT_OPERAND_TYPE"),
    ("pending pack length against an outer value", "Open", ""),
];

fn oracle() -> bool {
    std::env::var_os("G6AU_LEGACY_ORACLE").is_some()
}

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
                ("Zero", "T", "", "Many", R),
                ("One", "T", "", "Many", R),
                ("Two", "I", "", "Many", R),
                ("Three", "I", "", "Many", R),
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
                ("Same", "I", "", "First", R),
                ("Differ", "T", "", "First", R),
                ("Short", "T", "", "First", R),
                ("Wrong", "T", "", "First", R),
                ("Up", "I", "", "Second", R),
                ("Down", "T", "", "Second", R),
                ("Missing", "T", "", "Second", R),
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
            vec![("A", "", "E_CONSTANT_OPERAND_TYPE", "Bad", R), ("B", "", "E_PACK_INDEX", "Closed", R)],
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
                ("Open", "PENDING", "", "Holder.P", R),
                ("Yes", "I", "", "Holder.P", R),
                ("No", "T", "", "Holder.P", R),
            ],
        ),
        (
            "unbound outer pack and pending index keep the existing route",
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
                ("OuterPack", "I", "", "Holder.P", E),
                ("BoundPack", "I", "", "Holder.P", R),
                ("OpenIndex", "", "E_CONSTANT_RUNTIME", "Index.Q", E), // the existing route's own result
                ("BoundIndex", "I", "", "Index.Q", R),
            ],
        ),
        (
            "entry requirement over a pack",
            "module Small[...Xs] requires evaluate(pack_length[Xs...] < 3) { public alias Result = Integer }
            module Test { public alias I = Integer; public alias Ok = Small[1, 2].Result; public alias Big = Small[1, 2, 3].Result }"
                .to_owned(),
            vec![("Ok", "I", "", "Small", R), ("Big", "", "E_TEMPLATE_REQUIREMENT", "Small", R)],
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
                ("Empty", "I", "", "Use", R),
                ("Good", "I", "", "Use", R),
                ("Bad", "T", "", "Use", R),
                ("MixedEmpty", "I", "", "Mixed", R),
                ("MixedBad", "I", "", "Mixed", R),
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
                ("Match", "I", "", "Off", R),
                ("Tail", "I", "", "Off", R),
                ("Long", "T", "", "Off", R),
                ("Mismatch", "T", "", "Off", R),
                ("Kind", "T", "", "Off", R),
                ("Open", "PENDING", "", "Off", N),
                ("Bound", "I", "", "Off", N), // the same Off[1, 2] instance as Match
            ],
        ),
    ]
}

fn family(session: &Session<'_>, scope: garns_resolver::declarations::model::ScopeId, path: &str) -> garns_resolver::declarations::model::SymbolId {
    let mut names = path.split('.');
    let mut symbol = session.core.lookup(names.next().unwrap(), scope).unwrap();
    for name in names {
        let members = session.core.symbol(symbol).members().unwrap();
        symbol = session.core.lookup(name, members).unwrap();
    }
    symbol
}

fn check(
    session: &mut Session<'_>,
    scope: garns_resolver::declarations::model::ScopeId,
    item: Check,
    cold: bool,
    label: &str,
) {
    let (alias, expected, code, observed, route_want) = item;
    let observed = family(session, scope, observed);
    let route = session.route_selections(observed);
    let actual = resolve(session, scope, alias);
    let after = session.route_selections(observed);
    let outcome = match (&actual, expected) {
        (Err(error), "") => error.code == code,
        (Ok(term), "PENDING") => session.store.contains_dependent(*term),
        (Ok(term), want) if !want.is_empty() && want != "PENDING" => {
            resolve(session, scope, want).ok() == Some(*term)
        }
        _ => false,
    };
    if oracle() {
        if !outcome {
            let got: Option<&str> = actual.as_ref().err().map(|e| &*e.code);
            // `G6AU_LEGACY_ORACLE=list` reports every disagreement instead.
            if std::env::var("G6AU_LEGACY_ORACLE").as_deref() == Ok("list") {
                eprintln!("LEGACY-DIFFERENCE {label}: {alias}: {got:?}");
                return;
            }
            assert!(
                LEGACY_DIFFERENCES
                    .iter()
                    .any(|&(l, a, c)| l == label && a == alias && got.unwrap_or("") == c),
                "{label}: {alias}: unlisted legacy difference {got:?}"
            );
        }
        return;
    }
    assert!(outcome, "{label}: {alias}: {:?}", actual.map_err(|e| e.code));
    if cold {
        let delta = (after.0 - route.0, after.1 - route.1);
        assert_eq!(delta, route_want, "{label}: {alias} route (retained, existing)");
    }
}

/// Closure case 5 (I7 forms): outcomes equal the existing route's, now produced
/// by retained selection.
#[test]
fn pack_expressions_are_retained_with_the_existing_outcomes() {
    for (label, source, checks) in programs() {
        program(&source, |s, scope| {
            for &item in &checks {
                check(s, scope, item, true, label);
            }
        });
    }
}

/// Both cold orders agree; a warm pass adds no retained runs, tasks, records,
/// admissions, replays or guard evaluations.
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
                    check(s, scope, item, false, label);
                }
                // The existing route re-selects a failed application on repeat;
                // warm reuse is asserted for retained programs only.
                if oracle() || label.ends_with("keep the existing route") {
                    return;
                }
                let snapshot = |s: &Session<'_>| {
                    let c = &s.store.counters;
                    (
                        c.retained_runs,
                        c.retained_tasks,
                        c.selection_records,
                        c.retained_admissions,
                        c.retained_replays,
                        c.retained_guards,
                    )
                };
                let cold = snapshot(s);
                for &item in &order {
                    check(s, scope, item, false, label);
                }
                assert_eq!(cold, snapshot(s), "{label}: warm");
            });
        }
    }
}

/// Expansion arguments compose the support child's pack atoms structurally.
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
            assert!(s.store.counters.support_structural_atoms > 0);
        },
    );
}

/// Every work counter, so growth checks cannot omit scheduler, guard,
/// composition, projection or consumer work.
fn counters(s: &Session<'_>) -> Vec<(&'static str, u64)> {
    let c = &s.store.counters;
    vec![
        ("retained_preflight_nodes", c.retained_preflight_nodes.get()),
        ("environment_steps", c.environment_steps.get()),
        ("constraint_pairs", c.constraint_pairs),
        ("constraint_members", c.constraint_members),
        ("validity_nodes", c.validity_nodes),
        ("causal_value_nodes", c.causal_value_nodes),
        ("terms", c.terms),
        ("environments", c.environments),
        ("instances", c.instances),
        ("bindings", c.bindings),
        ("expansion_elements", c.expansion_elements),
        ("pack_elements", c.pack_elements),
        ("pattern_steps", c.pattern_steps),
        ("selection_records", c.selection_records),
        ("selection_candidates", c.selection_candidates),
        ("selection_causes", c.selection_causes),
        ("selection_paths", c.selection_paths),
        ("selection_projections", c.selection_projections),
        ("retained_tasks", c.retained_tasks),
        ("retained_runs", c.retained_runs),
        ("retained_concept_bodies", c.retained_concept_bodies),
        ("retained_concept_requests", c.retained_concept_requests),
        ("retained_expression_tasks", c.retained_expression_tasks),
        ("retained_scalar_operators", c.retained_scalar_operators),
        ("retained_scalar_source_visits", c.retained_scalar_source_visits),
        ("retained_boolean_operands", c.retained_boolean_operands),
        ("retained_operator_nodes", c.retained_operator_nodes),
        ("retained_operator_lookups", c.retained_operator_lookups),
        ("retained_plan_entries", c.retained_plan_entries),
        ("retained_plan_lookups", c.retained_plan_lookups),
        ("retained_preflight_requests", c.retained_preflight_requests),
        ("retained_preflight_headers", c.retained_preflight_headers),
        ("retained_preflight_edges", c.retained_preflight_edges),
        ("retained_preflight_propagations", c.retained_preflight_propagations),
        ("retained_failure_recipe_visits", c.retained_failure_recipe_visits),
        ("retained_child_requests", c.retained_child_requests),
        ("retained_context_limits", c.retained_context_limits),
        ("retained_set_node_visits", c.retained_set_node_visits),
        ("retained_set_nodes", c.retained_set_nodes),
        ("retained_set_unions", c.retained_set_unions),
        ("retained_set_lookups", c.retained_set_lookups),
        ("retained_set_iterations", c.retained_set_iterations),
        ("retained_set_conversions", c.retained_set_conversions),
        ("retained_max_depth", c.retained_max_depth),
        ("retained_supports", c.retained_supports),
        ("support_formation_slots", c.support_formation_slots),
        ("support_rebase_slots", c.support_rebase_slots),
        ("support_structural_atoms", c.support_structural_atoms),
        ("composition_deferred", c.composition_deferred),
        ("retained_member_calls", c.retained_member_calls),
        ("retained_member_roots", c.retained_member_roots),
        ("retained_formal_member_reads", c.retained_formal_member_reads),
        ("retained_deferred_selections", c.retained_deferred_selections),
        ("retained_slot_nodes", c.retained_slot_nodes),
        ("retained_signature_nodes", c.retained_signature_nodes),
        ("composition_root_visits", c.composition_root_visits),
        ("composition_materializations", c.composition_materializations),
        ("composition_materialized_atoms", c.composition_materialized_atoms),
        ("support_interface_visits", c.support_interface_visits),
        ("retained_publication_rows", c.retained_publication_rows),
        ("retained_polls", c.retained_polls),
        ("retained_requests", c.retained_requests),
        ("retained_join_slots", c.retained_join_slots),
        ("retained_notifications", c.retained_notifications),
        ("retained_stall_passes", c.retained_stall_passes),
        ("retained_stall_graph_visits", c.retained_stall_graph_visits),
        ("retained_peak_live_tasks", c.retained_peak_live_tasks),
        ("retained_defaults", c.retained_defaults),
        ("retained_admissions", c.retained_admissions),
        ("retained_replays", c.retained_replays),
        ("retained_guards", c.retained_guards),
        ("retained_entry_requirements", c.retained_entry_requirements),
        ("retained_fallback_requirements", c.retained_fallback_requirements),
        ("retained_markers", c.retained_markers),
        ("retained_bindings", c.retained_bindings),
        ("recipe_abstractions", c.recipe_abstractions),
        ("recipe_instantiations", c.recipe_instantiations),
        ("ordering_pairs", c.ordering_pairs),
        ("normalization_steps", c.normalization_steps),
        ("frames", c.frames),
    ]
}

fn work(source: &str, alias: &str, expected: &str, observed: &str) -> Vec<(&'static str, u64)> {
    let mut work = Vec::new();
    program(source, |s, scope| {
        let want = resolve(s, scope, expected).unwrap();
        let observed = family(s, scope, observed);
        let before = counters(s);
        assert_eq!(resolve(s, scope, alias).unwrap(), want, "{alias}");
        assert!(s.route_selections(observed).0 > 0, "{alias}: retained route");
        work = before
            .into_iter()
            .zip(counters(s))
            .map(|((name, a), (_, b))| (name, b - a))
            .collect();
    });
    work
}

fn assert_bounded(label: &str, small: Vec<(&'static str, u64)>, large: Vec<(&'static str, u64)>) {
    let mut failures = Vec::new();
    for ((name, a), (_, b)) in small.into_iter().zip(large) {
        if a != 0 || b != 0 {
            eprintln!("{label} small/large: {name} = {a}/{b}");
        }
        if b * 10 > a.max(1) * 45 {
            failures.push(format!("{name}: {a} -> {b}"));
        }
    }
    assert!(failures.is_empty(), "{label} exceeds 4.5x: {failures:?}");
}

fn numbers(size: usize) -> String {
    (1..=size).map(|i| i.to_string()).collect::<Vec<_>>().join(", ")
}

/// A pack-length guard at every level of a shared-tail recursion.
fn guarded_tail(size: usize) -> Vec<(&'static str, u64)> {
    work(
        &format!("module Count[...Xs];
        specialize module Count[] {{ public alias Result = 0 }}
        specialize[value H:Integer, ...T] module Count[H, T...] requires evaluate(pack_length[T...] >= 0) {{ public alias Result = Count[T...].Result + 1 }}
        module Test {{ public alias A = Count[{}].Result; public alias N = {size} }}", numbers(size)),
        "A",
        "N",
        "Count",
    )
}

/// One last-element guard over a large captured pack.
fn last_element(size: usize) -> Vec<(&'static str, u64)> {
    work(
        &format!("module Last[...Xs] {{ public alias Result = Text }}
        specialize[value H:Integer, ...T] module Last[H, T...] requires evaluate(pack_element[pack_length[T...] - 1, T...] == {size}) {{ public alias Result = Integer }}
        module Test {{ public alias A = Last[{}].Result; public alias I = Integer }}", numbers(size)),
        "A",
        "I",
        "Last",
    )
}

/// A support guard expanding a large captured pack.
fn expansion_support(size: usize) -> Vec<(&'static str, u64)> {
    work(
        &format!("{SUM}
        module Use[...Xs] {{ public alias Result = Text }}
        specialize[...Xs] module Use[Xs...] requires supports(Sum[Xs...]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[{}].Result; public alias I = Integer }}", numbers(size)),
        "A",
        "I",
        "Use",
    )
}

/// The D-28 non-deduced generator: n non-deduced pattern elements K + i beside
/// a pack capture, replayed and rechecked once.
fn non_deduced(size: usize) -> Vec<(&'static str, u64)> {
    let pattern = (1..size).map(|i| format!("K + {i}")).collect::<Vec<_>>().join(", ");
    work(
        &format!("module Off[...Xs] {{ public alias Result = Text }}
        specialize[value K:Integer, ...Rest] module Off[K, {pattern}, Rest...] {{ public alias Result = Integer }}
        module Test {{ public alias A = Off[{}, Text].Result; public alias I = Integer }}", numbers(size)),
        "A",
        "I",
        "Off",
    )
}

#[test]
fn guarded_shared_tail_grows_linearly() {
    assert_bounded("guarded tail", guarded_tail(256), guarded_tail(1024));
}

#[test]
fn last_element_guard_grows_linearly() {
    assert_bounded("last element", last_element(256), last_element(1024));
}

#[test]
fn expansion_support_grows_linearly() {
    assert_bounded("expansion support", expansion_support(256), expansion_support(1024));
}

#[test]
fn non_deduced_patterns_beside_a_pack_grow_linearly() {
    assert_bounded("non-deduced", non_deduced(256), non_deduced(1024));
}

/// Repeated certification of one bound pack: k guard uses of the enclosing
/// module's `Ys` over n bound elements, with k = n. Preflight certifies the
/// bound array once; without the array certificate each use rescans it (n * k).
fn repeated_certification(size: usize) -> Vec<(&'static str, u64)> {
    let uses = (0..size)
        .map(|i| format!("pack_element[{i}, Ys...] > 0"))
        .collect::<Vec<_>>()
        .join(" and ");
    work(
        &format!("module Holder[...Ys] {{
            public module P[...Xs] {{ public alias Result = Text }}
            specialize[type H, ...Xs] module P[H, Xs...] requires evaluate({uses}) {{ public alias Result = Integer }}
            public alias Result = P[Integer].Result
        }}
        module Test {{ public alias A = Holder[{}].Result; public alias I = Integer }}", numbers(size)),
        "A",
        "I",
        "Holder.P",
    )
}

#[test]
fn repeated_certification_of_one_pack_grows_linearly() {
    assert_bounded("repeated certification", repeated_certification(64), repeated_certification(256));
}
