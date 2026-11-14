//! I6b: structural input paths in retained support composition and nested
//! constructor patterns (Stage 3 closure case 4).
//!
//! Admitted: support guards and concept bodies whose callee declares a pack
//! formal, with written or captured scalar arguments (no `...` expansion in the
//! guard); candidate patterns with nested module-family constructors such as
//! `Pair[Tuple[A...], Tuple[T, B...]]`; and already formed constructor
//! arguments. Child atoms over `Element`, `Slice`, `Argument` and `Family` paths
//! are rebased through the caller projection. Pack expansions in guards,
//! typed/defaulted packs and family formals remain on the existing route.
//!
//! M4b: a written constructor argument of a support guard (`supports(Len[Tuple[K,
//! 2]])`) is also retained; its formation is pinned in
//! retained_written_constructors.rs. In member-call positions it stays excluded.
//!
//! Set `G6AU_LEGACY_ORACLE=1` to skip route and path assertions. With the
//! pre-I6b eligibility (every form here then on the existing route), the same
//! outcome table passes, so the expected values equal the legacy route's.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

/// (alias; expected alias, or "" for an error, or "PENDING"; error code;
/// the family whose root selection is observed; its uncached root selections
/// as (retained, existing route); structural composition on the first cold query)
type Check = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Route,
    bool,
);
type Route = (u64, u64);
/// Retained route, existing route, and no selection (rejected while forming).
const R: Route = (1, 0);
const E: Route = (0, 1);
const N: Route = (0, 0);

const SUM: &str = "module Sum[...Xs];
    specialize module Sum[] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Sum[H, T...] { public alias Result = H + Sum[T...].Result }";
const COUNT: &str = "module Count[...Xs];
    specialize module Count[] { public alias Result = 0 }
    specialize[type H, ...Tail] module Count[H, Tail...] { public alias Result = Count[Tail...].Result + 1 }";
const TUPLE: &str = "module Tuple[...Items] {}";
const LEN: &str = "
    module Len[module X];
    specialize module Len[Tuple[]] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 }";

/// The only disagreements with the pre-I6b route, as (alias, legacy error code):
/// - `Bad` (both nested-constructor support programs): a captured failing
///   element in a pack child of a support guard now rejects the parent (Text)
///   instead of a hard E_NO_SPECIALIZATION. This is D-29 option (a), applied to
///   `Argument`/`Element` paths under a module formal (I6b amendment).
/// - `Open`: the existing route raised E_INTERNAL "selected application changed
///   its primary" for a pending pack child under an owned family; the retained
///   route completes it as a semantic pending outcome (finding X-10).
const LEGACY_DIFFERENCES: &[(&str, &str, &str)] = &[
    (
        "nested constructor callee of a support guard with a captured module",
        "Bad",
        "E_NO_SPECIALIZATION",
    ),
    (
        "written constructor argument of a support guard is retained",
        "Bad",
        "E_NO_SPECIALIZATION",
    ),
    (
        "pending captured element in a pack support child",
        "Open",
        "E_INTERNAL",
    ),
    // D-29(a) as extended by the operator to constructor paths.
    (
        "captured constructor module beside a scalar guard",
        "Other",
        "E_NO_SPECIALIZATION",
    ),
];

fn oracle() -> bool {
    std::env::var_os("G6AU_LEGACY_ORACLE").is_some()
}

fn programs() -> Vec<(&'static str, String, Vec<Check>)> {
    vec![
        (
            "captured and written elements in a pack support child",
            format!("{SUM}
            module One[value K] {{ public alias Result = Text }}
            specialize[value K] module One[K] requires supports(Sum[K]) {{ public alias Result = Integer }}
            module Many[value K] {{ public alias Result = Text }}
            specialize[value K] module Many[K] requires supports(Sum[K, 2, 3]) {{ public alias Result = Integer }}
            module Written[value K] {{ public alias Result = Text }}
            specialize[value K] module Written[K] requires supports(Sum[\"w\", K]) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias OneGood = One[2].Result; public alias OneBad = One[\"x\"].Result;
                public alias ManyGood = Many[2].Result; public alias ManyBad = Many[true].Result;
                public alias WrittenBad = Written[1].Result }}"),
            vec![
                ("OneGood", "I", "", "One", R, true),
                ("OneBad", "T", "", "One", R, true),
                ("ManyGood", "I", "", "Many", R, true),
                ("ManyBad", "T", "", "Many", R, true),
                ("WrittenBad", "", "E_NO_SPECIALIZATION", "Written", R, true),
            ],
        ),
        (
            "empty, one and many type elements in a support child",
            format!("{COUNT}
            module Zero[type X] {{ public alias Result = Text }}
            specialize[type X] module Zero[X] requires supports(Count[]) {{ public alias Result = Count[].Result }}
            module Mixed[type X] {{ public alias Result = Text }}
            specialize[type X] module Mixed[X] requires supports(Count[X, Integer, X]) {{ public alias Result = Count[X, Integer, X].Result }}
            module Test {{ public alias Z = Zero[Text].Result; public alias E0 = 0;
                public alias M = Mixed[Boolean].Result; public alias E3 = 3 }}"),
            vec![("Z", "E0", "", "Zero", R, false), ("M", "E3", "", "Mixed", R, true)],
        ),
        (
            "pending captured element in a pack support child",
            format!("{SUM}
            module Holder[value V] {{
                public module P[value K] {{ public alias Result = Text }}
                specialize[value K] module P[K] requires supports(Sum[V, K]) {{ public alias Result = Integer }}
                public alias Result = P[1].Result
            }}
            module Test {{ public alias Open = Holder.Result; public alias Yes = Holder[2].Result;
                public alias No = Holder[\"x\"].Result; public alias I = Integer; public alias T = Text }}"),
            vec![
                ("Open", "PENDING", "", "Holder.P", R, false),
                ("Yes", "I", "", "Holder.P", R, true),
                ("No", "T", "", "Holder.P", R, true),
            ],
        ),
        (
            "concept body over a pack support child",
            format!("{SUM}
            concept SumOk[value N] = supports(Sum[N, 1])
            module Test {{ public alias Good = SumOk[2]; public alias Bad = SumOk[\"x\"];
                public alias Yes = true; public alias No = false }}"),
            vec![("Good", "Yes", "", "SumOk", R, true), ("Bad", "No", "", "SumOk", R, true)],
        ),
        (
            "nested constructor captures",
            format!("{TUPLE}
            module Pair[module X, module Y] {{ public alias Result = Text }}
            specialize[...A, type T, ...B] module Pair[Tuple[A...], Tuple[T, B...]] {{ public alias Result = T }}
            module Test {{ public alias T = Text; public alias I = Integer; public alias B = Boolean;
                public alias EmptyBoth = Pair[Tuple[], Tuple[Boolean]].Result;
                public alias Many = Pair[Tuple[Integer, Text], Tuple[Integer, Text, Boolean]].Result;
                public alias NoT = Pair[Tuple[Integer], Tuple[]].Result }}"),
            vec![
                ("EmptyBoth", "B", "", "Pair", R, false),
                ("Many", "I", "", "Pair", R, false),
                ("NoT", "T", "", "Pair", R, false),
            ],
        ),
        (
            "written versus captured nested elements, admission and ambiguity",
            format!("{TUPLE}
            module Box[module X] {{ public alias Result = Text }}
            specialize[...R] module Box[Tuple[Integer, R...]] {{ public alias Result = Integer }}
            specialize[value N:Integer] module Box[Tuple[N]] {{ public alias Result = N }}
            module Amb[module X] {{ public alias Result = Text }}
            specialize[type A] module Amb[Tuple[A, Integer]] {{ public alias Result = A }}
            specialize[type B] module Amb[Tuple[Integer, B]] {{ public alias Result = B }}
            module Test {{ public alias T = Text; public alias I = Integer; public alias Seven = 7;
                public alias Written = Box[Tuple[Integer, Text]].Result;
                public alias Captured = Box[Tuple[7]].Result;
                public alias CapturedBad = Box[Tuple[\"x\"]].Result;
                public alias Neither = Box[Tuple[Text]].Result;
                public alias Ambiguous = Amb[Tuple[Integer, Integer]].Result;
                public alias Left = Amb[Tuple[Text, Integer]].Result }}"),
            vec![
                ("Written", "I", "", "Box", R, false),
                ("Captured", "Seven", "", "Box", R, false),
                ("CapturedBad", "T", "", "Box", R, false),
                ("Neither", "T", "", "Box", R, false),
                ("Ambiguous", "", "E_SPECIALIZATION_AMBIGUOUS", "Amb", R, false),
                ("Left", "T", "", "Amb", R, false),
            ],
        ),
        (
            "nested constructor callee of a support guard with a captured module",
            format!("{TUPLE}{LEN}
            module Use[module M] {{ public alias Result = Text }}
            specialize[module M] module Use[M] requires supports(Len[M]) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Good = Use[Tuple[1, 2]].Result; public alias Empty = Use[Tuple[]].Result;
                public alias Bad = Use[Tuple[\"x\"]].Result; public alias Tail = Use[Tuple[1, \"x\"]].Result;
                public alias Other = Use[Integer].Result }}"),
            vec![
                ("Good", "I", "", "Use", R, true),
                ("Empty", "I", "", "Use", R, true),
                ("Bad", "T", "", "Use", R, true),
                ("Tail", "I", "", "Use", R, true),
                ("Other", "", "E_ARGUMENT_KIND", "Use", N, false),
            ],
        ),
        (
            "captured constructor module beside a scalar guard",
            format!("{TUPLE}
            module Chk[module X];
            specialize module Chk[Tuple[1, 2]] {{ public alias Result = Integer }}
            module Use[module M, value K] {{ public alias Result = Text }}
            specialize[module M, value K] module Use[M, K] requires supports(Chk[M]) and evaluate(K > 0) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Both = Use[Tuple[1, 2], 1].Result; public alias Zero = Use[Tuple[1, 2], 0].Result;
                public alias Other = Use[Tuple[3], 1].Result }}"),
            vec![
                ("Both", "I", "", "Use", R, true),
                ("Zero", "T", "", "Use", R, true),
                ("Other", "T", "", "Use", R, true),
            ],
        ),
        (
            "written constructor argument of a support guard is retained",
            format!("{TUPLE}{LEN}
            module Use[value K] {{ public alias Result = Text }}
            specialize[value K] module Use[K] requires supports(Len[Tuple[K, 2]]) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Good = Use[1].Result; public alias Bad = Use[\"x\"].Result }}"),
            vec![("Good", "I", "", "Use", R, true), ("Bad", "T", "", "Use", R, true)],
        ),
    ]
}

fn check(
    session: &mut Session<'_>,
    scope: garns_resolver::declarations::model::ScopeId,
    item: Check,
    cold: bool,
    label: &str,
) {
    let (alias, expected, code, family, route_want, structural) = item;
    let mut names = family.split('.');
    let mut symbol = session.core.lookup(names.next().unwrap(), scope).unwrap();
    for name in names {
        let members = session.core.symbol(symbol).members().unwrap();
        symbol = session.core.lookup(name, members).unwrap();
    }
    let family = symbol;
    let route = session.route_selections(family);
    let atoms = session.store.counters.support_structural_atoms;
    let actual = resolve(session, scope, alias);
    let after = session.route_selections(family);
    let composed = session.store.counters.support_structural_atoms > atoms;
    let outcome = match (&actual, expected) {
        (Err(error), "") => error.code == code,
        (Ok(term), "PENDING") => session.store.contains_dependent(*term),
        (Ok(term), want) if !want.is_empty() && want != "PENDING" => {
            resolve(session, scope, want).ok() == Some(*term)
        }
        _ => false,
    };
    if oracle() {
        // Differential mode: report every disagreement with the table.
        if !outcome {
            let got: Option<&str> = actual.as_ref().err().map(|e| &*e.code);
            assert!(
                LEGACY_DIFFERENCES
                    .iter()
                    .any(|&(l, a, c)| l == label && a == alias && Some(c) == got),
                "{label}: {alias}: unlisted legacy difference {got:?}"
            );
        }
        return;
    }
    assert!(
        outcome,
        "{label}: {alias}: {:?}",
        actual.map_err(|e| e.code)
    );
    if cold && !oracle() {
        // Exactly one uncached root selection of the family, on the stated route.
        let delta = (after.0 - route.0, after.1 - route.1);
        assert_eq!(
            delta, route_want,
            "{label}: {alias} route (retained, existing)"
        );
        assert_eq!(
            composed, structural,
            "{label}: {alias} structural composition"
        );
    }
}

/// Closure case 4 (I6b forms): outcomes equal the existing route's, now produced
/// by retained selection, with structural composition where a pack child is used.
#[test]
fn structural_forms_are_retained_with_the_existing_outcomes() {
    for (label, source, checks) in programs() {
        program(&source, |s, scope| {
            for &item in &checks {
                check(s, scope, item, true, label);
            }
        });
    }
}

/// Both cold orders agree; a warm pass adds no retained runs, tasks, records,
/// admissions or composition work.
#[test]
fn caller_order_and_warm_repeats_reuse_completed_structural_work() {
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
                let snapshot = |s: &Session<'_>| {
                    let c = &s.store.counters;
                    (
                        c.retained_runs,
                        c.retained_tasks,
                        c.selection_records,
                        c.retained_admissions,
                        c.support_rebase_slots,
                        c.support_structural_atoms,
                    )
                };
                let cold = snapshot(s);
                if oracle() {
                    return;
                }
                for &item in &order {
                    check(s, scope, item, false, label);
                }
                assert_eq!(cold, snapshot(s), "{label}: warm");
            });
        }
    }
}

/// Every work counter, so growth checks cannot omit scheduler, composition,
/// projection or consumer work.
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

/// Work done by one cold query of `alias`, which must resolve to `expected`.
fn work(source: &str, alias: &str, expected: &str, family: &str) -> Vec<(&'static str, u64)> {
    let mut work = Vec::new();
    program(source, |s, scope| {
        let want = resolve(s, scope, expected).unwrap();
        let family = s.core.lookup(family, scope).unwrap();
        let before = counters(s);
        assert_eq!(resolve(s, scope, alias).unwrap(), want, "{alias}");
        assert!(s.route_selections(family).0 > 0, "{alias}: retained route");
        work = before
            .into_iter()
            .zip(counters(s))
            .map(|((name, a), (_, b))| (name, b - a))
            .collect();
    });
    work
}

/// The existing 4.5x bound for a fourfold input, over every counter.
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

fn written_support(size: usize) -> Vec<(&'static str, u64)> {
    let items = vec!["Integer"; size - 1].join(", ");
    work(
        &format!("{COUNT}
        module Use[type K] {{ public alias Result = Text }}
        specialize[type K] module Use[K] requires supports(Count[K, {items}]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[Text].Result; public alias I = Integer }}"),
        "A",
        "I",
        "Use",
    )
}

fn nested_tail(size: usize) -> Vec<(&'static str, u64)> {
    let items = (1..=size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    work(
        &format!(
            "{TUPLE}{LEN}
        module Test {{ public alias A = Len[Tuple[{items}]].Result; public alias N = {size} }}"
        ),
        "A",
        "N",
        "Len",
    )
}

fn captured_module_support(size: usize) -> Vec<(&'static str, u64)> {
    let items = (1..=size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    work(
        &format!("{TUPLE}{LEN}
        module Use[module M] {{ public alias Result = Text }}
        specialize[module M] module Use[M] requires supports(Len[M]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[Tuple[{items}]].Result; public alias I = Integer }}"),
        "A",
        "I",
        "Use",
    )
}

/// A support child with 256/1,024 written pack elements beside one captured
/// element: formation, child selection and structural composition.
#[test]
fn written_pack_support_child_grows_linearly() {
    assert_bounded(
        "written support",
        written_support(256),
        written_support(1024),
    );
}

/// A captured module argument whose nested constructor holds 256/1,024
/// elements, composed through Argument/Family/Element paths.
#[test]
fn captured_constructor_support_child_grows_linearly() {
    assert_bounded(
        "captured constructor support",
        captured_module_support(256),
        captured_module_support(1024),
    );
}

/// Shared tails through a nested constructor pattern: Len[Tuple[H, T...]]
/// recursing on Len[Tuple[T...]] over 256/1,024 elements.
#[test]
fn nested_constructor_shared_tail_grows_linearly() {
    assert_bounded("nested tail", nested_tail(256), nested_tail(1024));
}

fn numbers(size: usize) -> String {
    (1..=size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// X-12 fan-out: m = n parents share one constructor child whose pattern
/// writes n decisive elements, all applied to one alias. Composition is
/// deferred (one shared node per parent), so work grows with n + m.
fn fanout_source(size: usize) -> String {
    fanout_source_with(size, false)
}

/// With `reject`, the shared alias differs from the child pattern in its last
/// element, so every parent's support guard fails and its candidate rejects.
fn fanout_source_with(size: usize, reject: bool) -> String {
    let mut source = format!(
        "{TUPLE}
        module Chk[module X];
        specialize module Chk[Tuple[{}]] {{ public alias Result = Integer }}\n",
        numbers(size)
    );
    let mut aliases = String::new();
    for j in 0..size {
        source += &format!("module F{j}[module M] {{ public alias Result = Text }}
            specialize[module M] module F{j}[M] requires supports(Chk[M]) {{ public alias Result = Integer }}\n");
        aliases += &format!("public alias A{j} = F{j}[TT].Result; ");
    }
    let actual = if reject {
        format!("{}, 0", numbers(size - 1))
    } else {
        numbers(size)
    };
    source += &format!(
        "module Test {{ public alias TT = Tuple[{actual}]; public alias I = Integer; public alias T = Text; {aliases} }}"
    );
    source
}

fn fanout(size: usize) -> Vec<(&'static str, u64)> {
    fanout_with(size, false)
}

fn fanout_with(size: usize, reject: bool) -> Vec<(&'static str, u64)> {
    let source = fanout_source_with(size, reject);
    let mut work = Vec::new();
    program(&source, |s, scope| {
        let want = resolve(s, scope, if reject { "T" } else { "I" }).unwrap();
        let before = counters(s);
        for j in 0..size {
            assert_eq!(resolve(s, scope, &format!("A{j}")).unwrap(), want);
        }
        work = before
            .into_iter()
            .zip(counters(s))
            .map(|((name, a), (_, b))| (name, b - a))
            .collect();
    });
    work
}

/// A depth-n chain of support guards over one captured module bound to an
/// n-element constructor: each level wraps its child's deferred cause.
fn chain_source(size: usize) -> String {
    let mut source = format!(
        "{TUPLE}
        module C0[module X];
        specialize module C0[Tuple[{}]] {{ public alias Result = Integer }}\n",
        numbers(size)
    );
    for k in 1..=size {
        source += &format!("module C{k}[module M] {{ public alias Result = Text }}
            specialize[module M] module C{k}[M] requires supports(C{}[M]) {{ public alias Result = Integer }}\n", k - 1);
    }
    source += &format!(
        "module Test {{ public alias A = C{size}[Tuple[{}]].Result; public alias I = Integer }}",
        numbers(size)
    );
    source
}

fn chain(size: usize) -> Vec<(&'static str, u64)> {
    work(&chain_source(size), "A", "I", &format!("C{size}"))
}

/// Support recursion over expansions: each level's guard composes the tail's
/// cause, and each level adds a distinct head-element witness.
fn walk_source(size: usize) -> String {
    format!("module Walk[...Xs];
        specialize module Walk[] {{ public alias Result = Integer }}
        specialize[value H:Integer, ...T] module Walk[H, T...] requires supports(Walk[T...]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Walk[{}].Result; public alias I = Integer }}", numbers(size))
}

fn walk(size: usize) -> Vec<(&'static str, u64)> {
    work(&walk_source(size), "A", "I", "Walk")
}

/// Differential evidence on the X-12 generators: every deferred composition is
/// also composed eagerly; materialized causes, permission dependence and the
/// recorded summary must agree, or resolution fails with E_INTERNAL.
#[test]
fn deferred_compositions_equal_eager_on_the_generators() {
    for (label, source, aliases) in [
        (
            "fan-out",
            fanout_source(12),
            (0..12).map(|j| format!("A{j}")).collect::<Vec<_>>(),
        ),
        ("chain", chain_source(12), vec!["A".to_owned()]),
        ("walk", walk_source(12), vec!["A".to_owned()]),
    ] {
        program(&source, |s, scope| {
            s.verify_deferred_composition = true;
            let want = resolve(s, scope, "I").unwrap();
            for alias in &aliases {
                assert_eq!(resolve(s, scope, alias).unwrap(), want, "{label}: {alias}");
            }
            assert!(
                s.store.counters.composition_deferred > 0,
                "{label}: deferred"
            );
        });
    }
}

#[test]
fn shared_child_fanout_grows_linearly() {
    let (small, large) = (fanout(64), fanout(256));
    let deferred = large
        .iter()
        .find(|(name, _)| *name == "composition_deferred")
        .unwrap()
        .1;
    assert!(deferred >= 256, "fan-out composes through deferred nodes");
    assert_bounded("fan-out", small, large);
}

/// Every parent rejects: the shared child's failure cause is composed into each
/// parent's rejection without materializing it (no consumer asks for atoms).
#[test]
fn rejecting_shared_child_fanout_grows_linearly() {
    let (small, large) = (fanout_with(64, true), fanout_with(256, true));
    assert_eq!(
        large
            .iter()
            .find(|(n, _)| *n == "composition_materializations")
            .unwrap()
            .1,
        0,
        "rejecting consumers must not flatten the shared child cause"
    );
    // Each production root projects its own selection outcome. Include that
    // constant work per caller in the unchanged growth gate below.
    assert_bounded("rejecting fan-out", small, large);
}

#[test]
fn deep_support_chain_grows_linearly() {
    assert_bounded("chain", chain(64), chain(256));
}

#[test]
fn support_recursion_over_expansions_grows_linearly() {
    assert_bounded("walk", walk(64), walk(256));
}
