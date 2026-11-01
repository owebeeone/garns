//! M1b: root selection inside the member graph, and member reads on captured
//! module formals (`Head.Key`) as graph requests. The documented
//! target-metadata examples are the integration cases.
//!
//! Every query runs twice in fresh sessions, with the M1/M1b route enabled and
//! disabled (`retained_member_route`, the legacy oracle), in both query orders
//! with warm repeats. Results and diagnostics (code, line, column, message)
//! must agree; the enabled route must start no retained run inside another.
mod support;

use garns_resolver::templates::Session;
use support::{program, program_with_depth, resolve};

const OPTIONS: &str = include_str!("../../../dev-docs/examples/target-metadata/TargetOptions.garns");

type Outcome = Result<bool, (String, usize, usize, String)>;

/// (label, alias, legacy message, migrated message): code and position agree.
/// `V + 1` with Text `V` in a member body is read by the scalar leaf through
/// the use-mode constant evaluator (`constant_use`, E4), whose message comes
/// from type validity; the legacy route's value-mode `constant` reports the
/// value evaluator's. Two legacy twins of one operation (ARCH-2, backlog M5d).
const MESSAGE_DIFFERENCES: &[(&str, &str, &str, &str)] = &[(
    "formal reads",
    "BadBody",
    "expected StringValue",
    "matching operand types required for +",
)];

/// Resolve each (alias, expected alias or "") in order; repeat warm.
fn outcomes(s: &mut Session<'_>, scope: garns_resolver::declarations::model::ScopeId, queries: &[(&str, &str)]) -> Vec<(String, Outcome)> {
    let mut result = Vec::new();
    for pass in 0..2 {
        for &(alias, expected) in queries {
            let actual = resolve(s, scope, alias);
            let outcome = match actual {
                Ok(term) => Ok(expected.is_empty() || resolve(s, scope, expected).ok() == Some(term)),
                Err(e) => Err((e.code.to_string(), e.line, e.column, e.message.clone())),
            };
            result.push((format!("{alias}#{pass}"), outcome));
        }
    }
    result
}

/// Runs `queries` on both routes and both orders; returns the enabled route's
/// counters for the forward cold pass.
fn compare(label: &str, source: &str, queries: &[(&str, &str)]) -> Vec<(&'static str, u64)> {
    let mut work = Vec::new();
    for reverse in [false, true] {
        let mut order = queries.to_vec();
        if reverse {
            order.reverse();
        }
        let mut routes = Vec::new();
        for enabled in [true, false] {
            program(source, |s, scope| {
                s.retained_member_route = enabled;
                let before = counters(s);
                let result = outcomes(s, scope, &order);
                if enabled {
                    assert!(
                        !s.route_audit.in_task.contains_key("nested-run"),
                        "{label}: a retained run started inside another"
                    );
                    if !reverse {
                        work = before.into_iter().zip(counters(s)).map(|((n, a), (_, b))| (n, b - a)).collect();
                    }
                }
                routes.push(result);
            });
        }
        // Pinned message differences: same code and position, different text.
        let normalize = |outcomes: &[(String, Outcome)], retained: bool| -> Vec<(String, Outcome)> {
            outcomes
                .iter()
                .map(|(alias, outcome)| {
                    let mut outcome = outcome.clone();
                    if let Err((code, line, column, message)) = &mut outcome
                        && let Some(&(_, _, legacy, migrated)) = MESSAGE_DIFFERENCES
                            .iter()
                            .find(|(l, a, _, _)| *l == label && alias.starts_with(&format!("{a}#")))
                    {
                        assert_eq!(message, if retained { migrated } else { legacy }, "{label}: {alias} message");
                        *message = String::new();
                        let _ = (code, line, column);
                    }
                    (alias.clone(), outcome)
                })
                .collect()
        };
        assert_eq!(
            normalize(&routes[0], true),
            normalize(&routes[1], false),
            "{label}: retained and legacy routes differ (reverse={reverse})"
        );
        for (alias, outcome) in &routes[0] {
            if let Ok(matched) = outcome {
                assert!(*matched, "{label}: {alias} differs from its expected alias");
            }
        }
    }
    work
}

fn get(work: &[(&'static str, u64)], name: &str) -> u64 {
    work.iter().find(|(n, _)| *n == name).unwrap().1
}

#[test]
fn target_options_example_on_the_member_graph() {
    let source = format!("{OPTIONS}
        module Unknown[value V:Text] {{ public alias Key = \"zzz\"; public alias Value = V }}
        module Test {{
            public alias Data = Example.Data
            public alias DataE = TargetData[\"sales\", \"app_\", \"_v2\", \"orders\", \"old_orders\", true]
            public alias Reordered = TargetOptions[Name[\"orders\"], Schema[\"sales\"]].Result
            public alias Ordered = TargetOptions[Schema[\"sales\"], Name[\"orders\"]].Result
            public alias Defaults = TargetOptions[Schema[\"s\"]].Result
            public alias DefaultsE = TargetData[\"s\", \"\", \"\", \"\", \"\", false]
            public alias Duplicate = TargetOptions[Schema[\"a\"], Schema[\"b\"]].Result
            public alias DuplicateMigration = TargetOptions[Migration[], Migration[false]].Result
            public alias Unrecognized = TargetOptions[Unknown[\"x\"]].Result
            public alias Payload = TargetOptions[Schema[1]].Result
            public alias Read = ReadOption[\"schema\", \"\", Schema[\"sales\"], Prefix[\"p\"]].Value
            public alias ReadE = \"sales\"
            public alias Default = ReadOption[\"prefix\", \"x\", Schema[\"sales\"]].Value
            public alias DefaultE = \"x\"
            public alias Count = ReadOption[\"schema\", \"\", Schema[\"a\"], Prefix[\"p\"], Schema[\"b\"]].Count
            public alias Two = 2
        }}");
    let work = compare("TargetOptions", &source, &[
        ("Data", "DataE"), ("Reordered", "Ordered"), ("Defaults", "DefaultsE"),
        ("Duplicate", ""), ("DuplicateMigration", ""), ("Unrecognized", ""), ("Payload", ""),
        ("Read", "ReadE"), ("Default", "DefaultE"), ("Count", "Two"),
    ]);
    // ReadOption reads (guards read Head.Key, bodies read Head.Value) run as
    // member graphs whose root selection is deferred into the graph.
    assert!(get(&work, "retained_formal_member_reads") > 0);
    assert!(get(&work, "retained_deferred_selections") > 0);
    assert_eq!(get(&work, "retained_runs"), get(&work, "retained_member_roots"), "one run per member root");
}

const READER: &str = "module ReadOption[value Key:Text, value Default, ...Options];
    specialize[value Key:Text, value Default] module ReadOption[Key, Default] { public alias Count = 0; public alias Value = Default }
    specialize[value Key:Text, value Default, module Head, ...Tail]
    module ReadOption[Key, Default, Head, Tail...] requires evaluate(Head.Key == Key) {
        public alias Count = 1 + ReadOption[Key, Default, Tail...].Count
        public alias Value = Head.Value
    }
    specialize[value Key:Text, value Default, module Head, ...Tail]
    module ReadOption[Key, Default, Head, Tail...] requires evaluate(Head.Key != Key) {
        public alias Count = ReadOption[Key, Default, Tail...].Count
        public alias Value = ReadOption[Key, Default, Tail...].Value
    }
    module Schema[value V:Text] { public alias Key = \"schema\"; public alias Value = V }
    module Prefix[value V:Text] { public alias Key = \"prefix\"; public alias Value = V }";

#[test]
fn formal_member_reads_keep_failures_pending_and_contexts() {
    let source = format!("{READER}
        module Bare[value V:Text] {{ public alias Value = V }}
        module BadKey[value V:Text] {{ public alias Key = V + 1; public alias Value = V }}
        module Holder[value K:Text] {{ public alias R = ReadOption[K, \"d\", Schema[\"s\"], Prefix[\"p\"]].Value }}
        module Test {{
            public alias Missing = ReadOption[\"schema\", \"\", Bare[\"x\"]].Value
            public alias BadBody = ReadOption[\"schema\", \"\", BadKey[\"x\"]].Value
            public alias SharedSchema = ReadOption[\"schema\", \"\", Schema[\"s\"], Prefix[\"p\"]].Value
            public alias SharedPrefix = ReadOption[\"prefix\", \"\", Schema[\"s\"], Prefix[\"p\"]].Value
            public alias S = \"s\"
            public alias P = \"p\"
            public alias HolderSchema = Holder[\"schema\"].R
            public alias HolderOther = Holder[\"other\"].R
            public alias D = \"d\"
        }}");
    compare("formal reads", &source, &[
        ("Missing", ""), ("BadBody", ""), ("SharedSchema", "S"), ("SharedPrefix", "P"),
        ("HolderSchema", "S"), ("HolderOther", "D"),
    ]);
}

/// Reviewer cases (M1b review): a nested formal read after an earlier root
/// of the same member (planning context), soft rejection through a legacy
/// supports consumer (receiver member evidence), and per-requester origins of
/// a shared root failure.
#[test]
fn review_cases_agree_with_the_legacy_route() {
    compare("nested formal reads after a root read", "module Name[value V:Text] { public alias Key = \"name\"; public alias Value = V }
        module U[module H] requires evaluate(true) { public alias R = H.Value
            public alias K = H.Key }
        module V2[module H] requires evaluate(true) { public alias R = U[H].R
            public alias K = U[H].K }
        module Test { public alias C = U[Name[\"p\"]].K; public alias K = V2[Name[\"p\"]].K; public alias CR = U[Name[\"p\"]].R;
            public alias R = V2[Name[\"p\"]].R; public alias N = \"name\"; public alias P = \"p\" }",
        &[("C", "N"), ("K", "N"), ("CR", "P"), ("R", "P")]);
    compare("formal read cause reaches a legacy supports consumer", "module Name[value V:Text] { public alias Key = \"name\"; public alias Value = V }
        module Sel[module H] requires evaluate(true) { public alias R = 0 }
        specialize[module H] module Sel[H] requires evaluate(H.Key == \"name\") { public alias R = 1 }
        module Out[type X, module H] { public alias Result = Integer }
        specialize[type X, module H] module Out[list[X], H] requires supports(Sel[H].Nope) { public alias Result = Text }
        module Test { public alias A = Out[list[Integer], Name[\"a\"]].Result; public alias I = Integer }",
        &[("A", "I")]);
    compare("outer-bound module formal reads", "module TypeKey[value V:Text] { public alias Key = Integer; public alias Value = V }
        module Holder[module M] requires evaluate(true) {
            public module P[value K:Integer] requires evaluate(true) { public alias R = 0 }
            specialize[value K:Integer] module P[K] requires evaluate(M.Value == \"v\") { public alias R = K }
            public module Q[value K:Integer] requires evaluate(true) { public alias R = 0 }
            specialize[value K:Integer] module Q[K] requires evaluate(M.Key == \"x\") { public alias R = K }
            public alias R = P[1].R
            public alias S = Q[1].R
        }
        module Test { public alias A = Holder[TypeKey[\"v\"]].R; public alias B = Holder[TypeKey[\"w\"]].R;
            public alias C = Holder[TypeKey[\"v\"]].S; public alias One = 1; public alias Zero = 0 }",
        &[("A", "One"), ("B", "Zero"), ("C", "")]);
    compare("shared root failure origins", "module F[value K:Integer] requires evaluate(true);
        specialize[value K:Integer] module F[K] requires evaluate(K > 0) { public alias R = K }
        module H[value K:Integer] requires evaluate(true) { public alias R = F[K].R }
        module Test { public alias A = F[-1].R;
            public alias B1 = F[-1].R; public alias C = F[-1].R; public alias D = H[-1].R; public alias E = F[-1].R }",
        &[("A", ""), ("B1", ""), ("C", ""), ("D", ""), ("E", "")]);
}

/// M3: callee signatures (constraints and defaults) and candidate slots are
/// graph requests. Defaults that compute, defaults that fail, constrained
/// admission failures and distinct binding contexts agree with the legacy
/// route; the remaining in-graph escapes are pinned exactly below.
#[test]
fn signature_and_slot_requests_agree_with_the_legacy_route() {
    let source = "module Need[value N:Integer, value M:Integer = N + 1] requires evaluate(M > N) { public alias R = M }
        module Bad[value N:Integer, value M:Integer = N / 0] { public alias R = M }
        module Use[value K:Integer] requires evaluate(true) { public alias R = 0 }
        specialize[value K:Integer] module Use[K] requires supports(Need[K]) { public alias R = Need[K].R }
        module Fail[value K:Integer] requires evaluate(true) { public alias R = 0 }
        specialize[value K:Integer] module Fail[K] requires supports(Bad[K]) { public alias R = 1 }
        module Typed[value N:Integer] requires evaluate(true) { public alias R = N }
        module Holder[value V:Integer] { public alias R = Typed[V].R + Use[V].R }
        module Test { public alias A = Use[3].R; public alias Four = 4; public alias B = Fail[3].R;
            public alias C = Typed[\"x\"].R; public alias D = Holder[1].R; public alias Three = 3;
            public alias E = Holder[2].R; public alias Five = 5 }";
    let work = compare("signatures and slots", source, &[("A", "Four"), ("B", ""), ("C", ""), ("D", "Three"), ("E", "Five")]);
    assert!(get(&work, "retained_signature_nodes") > 0, "signatures are graph nodes");
    assert!(get(&work, "retained_slot_nodes") > 0, "slots are graph nodes");
    program(source, |s, scope| {
        for alias in ["A", "B", "D", "E"] {
            let _ = resolve(s, scope, alias);
        }
        // Exact remaining escapes inside the graphs: the callees' defaults
        // (`M = N + 1`, `M = N / 0`) are evaluated by the legacy constant
        // evaluator inside the signature algorithm (`constant` and the
        // `reference` to `N` it resolves: the signature-default escape),
        // argument formation by the legacy binder (E5) and scalar leaves
        // (E4). No `signature` or `admission` transition remains in a graph.
        let expected: std::collections::BTreeMap<&str, u64> =
            [("constant", 2), ("reference", 2), ("use-argument", 16), ("use-reference", 52)]
                .into_iter()
                .collect();
        assert_eq!(s.route_audit.in_task, expected);
    });
}

/// M3 checks requested at the handoff:
/// - signature failures are reported at each call site, including two callers
///   (two parents, and two guards of one candidate) sharing one failing
///   callee default;
/// - a signature first requested deep inside a graph keeps the effective
///   resolution-depth limit: across a sweep of limits, every outcome and
///   diagnostic equals the legacy route's.
#[test]
fn signature_sites_and_depth_limits_agree_with_the_legacy_route() {
    compare("shared failing callee default", "module Bad[value N:Integer, value M:Integer = N / 0] { public alias R = M }
        module P[value K:Integer] requires evaluate(true) { public alias R = 0 }
        specialize[value K:Integer] module P[K] requires supports(Bad[K]) { public alias R = 1 }
        module Q[value K:Integer] requires evaluate(true) { public alias R = 0 }
        specialize[value K:Integer] module Q[K] requires supports(Bad[K]) and supports(Bad[K]) { public alias R = 2 }
        module Test { public alias A = P[1].R; public alias B = Q[1].R; public alias C = Q[2].R }",
        &[("A", ""), ("B", ""), ("C", "")]);
    let mut chain = String::new();
    for i in 0..12 {
        chain += &format!("module D{i} {{ public alias V = D{}.V }}\n", i + 1);
    }
    chain += "module D12 { public alias V = 1 }\n";
    let source = format!("{chain}
        module Need[value N:Integer, value M:Integer = D0.V] requires evaluate(M > 0) {{ public alias R = M }}
        module Leaf[value N:Integer] requires evaluate(true) {{ public alias R = 0 }}
        specialize[value N:Integer] module Leaf[N] requires evaluate(N == 1) and supports(Need[N]) {{ public alias R = 1 }}
        module Walk[value N:Integer] requires evaluate(true) {{ public alias R = 0 }}
        specialize[value N:Integer] module Walk[N] requires evaluate(N > 0) {{ public alias R = Walk[N - 1].R + Leaf[N].R }}
        module Test {{ public alias A = Walk[8].R; public alias B = Walk[4].R }}");
    for limit in [16usize, 20, 24, 28, 32, 40] {
        let mut routes = Vec::new();
        for enabled in [true, false] {
            program_with_depth(&source, limit, |s, scope| {
                s.retained_member_route = enabled;
                routes.push(
                    ["A", "B"]
                        .map(|alias| resolve(s, scope, alias).map(|_| ()).map_err(|e| (e.code, e.line, e.column, e.message))),
                );
            });
        }
        assert_eq!(routes[0], routes[1], "depth limit {limit}");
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

/// A key absent from n distinct options: one member graph walks the chain,
/// evaluating each level's `Head.Key` guard through a formal member read.
fn chain(size: usize) -> Vec<(&'static str, u64)> {
    let options = (0..size).map(|i| format!("Prefix[\"p{i}\"]")).collect::<Vec<_>>().join(", ");
    let source = format!("{READER}\nmodule Test {{ public alias A = ReadOption[\"schema\", \"none\", {options}].Value; public alias E = \"none\" }}");
    let mut work = Vec::new();
    program(&source, |s, scope| {
        let want = resolve(s, scope, "E").unwrap();
        let before = counters(s);
        assert_eq!(resolve(s, scope, "A").unwrap(), want);
        work = before.into_iter().zip(counters(s)).map(|((n, a), (_, b))| (n, b - a)).collect();
        assert!(!s.route_audit.in_task.contains_key("nested-run"));
    });
    assert_eq!(get(&work, "retained_member_roots"), 1);
    assert_eq!(get(&work, "retained_runs"), 1);
    assert_eq!(get(&work, "retained_deferred_selections"), 1);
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
fn formal_member_chain_grows_linearly() {
    assert_bounded("formal chain", chain(64), chain(256));
}
