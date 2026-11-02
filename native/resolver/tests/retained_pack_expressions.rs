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

fn family(
    session: &Session<'_>,
    scope: garns_resolver::declarations::model::ScopeId,
    path: &str,
) -> garns_resolver::declarations::model::SymbolId {
    let mut names = path.split('.');
    let mut symbol = session.core.lookup(names.next().unwrap(), scope).unwrap();
    for name in names {
        symbol = session
            .core
            .lookup(name, session.core.symbol(symbol).members().unwrap())
            .unwrap();
    }
    symbol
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
                    check(s, scope, item, label);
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
                    check(s, scope, item, label);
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
        (
            "retained_scalar_source_visits",
            c.retained_scalar_source_visits,
        ),
        ("retained_boolean_operands", c.retained_boolean_operands),
        ("retained_operator_nodes", c.retained_operator_nodes),
        ("retained_operator_lookups", c.retained_operator_lookups),
        ("retained_plan_entries", c.retained_plan_entries),
        ("retained_plan_lookups", c.retained_plan_lookups),
        ("retained_preflight_requests", c.retained_preflight_requests),
        ("retained_preflight_headers", c.retained_preflight_headers),
        ("retained_preflight_edges", c.retained_preflight_edges),
        (
            "retained_preflight_propagations",
            c.retained_preflight_propagations,
        ),
        (
            "retained_failure_recipe_visits",
            c.retained_failure_recipe_visits,
        ),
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
        (
            "retained_formal_member_reads",
            c.retained_formal_member_reads,
        ),
        (
            "retained_deferred_selections",
            c.retained_deferred_selections,
        ),
        ("retained_slot_nodes", c.retained_slot_nodes),
        ("retained_signature_nodes", c.retained_signature_nodes),
        ("composition_root_visits", c.composition_root_visits),
        (
            "composition_materializations",
            c.composition_materializations,
        ),
        (
            "composition_materialized_atoms",
            c.composition_materialized_atoms,
        ),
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
        (
            "retained_fallback_requirements",
            c.retained_fallback_requirements,
        ),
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
        assert!(
            s.route_selections(observed).0 > 0,
            "{alias}: retained route"
        );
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
    (1..=size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ")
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
    let pattern = (1..size)
        .map(|i| format!("K + {i}"))
        .collect::<Vec<_>>()
        .join(", ");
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
    assert_bounded(
        "expansion support",
        expansion_support(256),
        expansion_support(1024),
    );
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
    assert_bounded(
        "repeated certification",
        repeated_certification(64),
        repeated_certification(256),
    );
}
