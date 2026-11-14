//! Member outcomes, shared producers and growth through the production scheduler.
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
                let runs = s.store.counters.retained_runs;
                for &item in &order {
                    check(s, scope, item, label);
                }
                if !label.contains("cycle") {
                    assert_eq!(s.store.counters.retained_runs, runs, "{label}: warm");
                }
            });
        }
    }
}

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
        ("source_cache_entries", c.source_cache_entries),
        ("source_alias_bodies", c.source_alias_bodies),
        ("source_alias_projections", c.source_alias_projections),
        (
            "source_alias_projection_nodes",
            c.source_alias_projection_nodes,
        ),
        ("source_syntax_entries", c.source_syntax_entries),
        ("source_peak_dependency_keys", c.source_peak_dependency_keys),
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

/// A depth-n member chain uses shared alias producers in one runtime. Every
/// measured scheduler, cause and storage counter stays within 4.5x per 4x.
fn chain(size: usize, sum: bool) -> Vec<(&'static str, u64)> {
    let (family, items) = if sum {
        (SUM, (1..=size).map(|_| "1").collect::<Vec<_>>().join(", "))
    } else {
        (COUNT, vec!["Integer"; size].join(", "))
    };
    let source = format!(
        "{family}\nmodule Test {{ public alias A = {}[{items}].Result; public alias N = {size} }}",
        if sum { "Sum" } else { "Count" }
    );
    let mut work = Vec::new();
    program(&source, |s, scope| {
        let want = resolve(s, scope, "N").unwrap();
        let before = counters(s);
        assert_eq!(resolve(s, scope, "A").unwrap(), want);
        work = before
            .into_iter()
            .zip(counters(s))
            .map(|((name, a), (_, b))| (name, b - a))
            .collect();
        let get = |name: &str| work.iter().find(|(n, _)| *n == name).unwrap().1;
        let bodies = get("source_alias_bodies");
        assert!(bodies >= size as u64 && bodies <= 3 * size as u64);
        assert_eq!(get("retained_runs"), 1);
        assert!(s.route_audit.root.is_empty());
        assert!(s.route_audit.in_task.is_empty());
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

#[test]
fn type_member_chain_grows_linearly() {
    assert_bounded("count chain", chain(256, false), chain(1024, false));
}

#[test]
fn value_member_chain_grows_linearly() {
    assert_bounded("sum chain", chain(256, true), chain(1024, true));
}
