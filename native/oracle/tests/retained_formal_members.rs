//! Formal member requests use the production scheduler in both query orders.
mod support;

use garns_resolver::templates::Session;
use support::{counters, program, program_with_depth, resolve};

const OPTIONS: &str =
    include_str!("../../../dev-docs/examples/target-metadata/TargetOptions.garns");

type Outcome = Result<bool, (String, usize, usize, String)>;

/// Resolve each (alias, expected alias or "") in order; repeat warm.
fn outcomes(
    s: &mut Session<'_>,
    scope: garns_resolver::declarations::model::ScopeId,
    queries: &[(&str, &str)],
) -> Vec<(String, Outcome)> {
    let mut result = Vec::new();
    for pass in 0..2 {
        for &(alias, expected) in queries {
            let actual = resolve(s, scope, alias);
            let outcome = match actual {
                Ok(term) => {
                    assert!(!expected.is_empty(), "{alias} unexpectedly succeeded");
                    Ok(resolve(s, scope, expected).ok() == Some(term))
                }
                Err(e) => {
                    assert!(expected.is_empty(), "{alias}: {e:?}");
                    Err((e.code.to_string(), e.line, e.column, e.message.clone()))
                }
            };
            result.push((format!("{alias}#{pass}"), outcome));
        }
    }
    result
}

/// Check values, diagnostics and shared scheduler ownership in both orders.
fn compare(label: &str, source: &str, queries: &[(&str, &str)]) -> Vec<(&'static str, u64)> {
    let mut work = Vec::new();
    let mut runs = Vec::new();
    for reverse in [false, true] {
        let mut order = queries.to_vec();
        if reverse {
            order.reverse();
        }
        program(source, |s, scope| {
            let before = counters(s);
            let mut result = outcomes(s, scope, &order);
            support::assert_scheduler_roots(s);
            for (alias, outcome) in &result {
                if let Ok(matched) = outcome {
                    assert!(*matched, "{label}: {alias}");
                }
            }
            result.sort_by(|a, b| a.0.cmp(&b.0));
            runs.push(result);
            if !reverse {
                work = before
                    .into_iter()
                    .zip(counters(s))
                    .map(|((n, a), (_, b))| (n, b - a))
                    .collect();
            }
        });
    }
    assert_eq!(runs[0], runs[1], "{label}: query order");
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
    let work = compare(
        "TargetOptions",
        &source,
        &[
            ("Data", "DataE"),
            ("Reordered", "Ordered"),
            ("Defaults", "DefaultsE"),
            ("Duplicate", ""),
            ("DuplicateMigration", ""),
            ("Unrecognized", ""),
            ("Payload", ""),
            ("Read", "ReadE"),
            ("Default", "DefaultE"),
            ("Count", "Two"),
        ],
    );
    // ReadOption reads (guards read Head.Key, bodies read Head.Value) run as
    // member graphs whose root selection is deferred into the graph.
    assert!(get(&work, "source_alias_projections") > 0);

    assert!(get(&work, "source_alias_bodies") > 0);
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
    compare(
        "formal reads",
        &source,
        &[
            ("Missing", ""),
            ("BadBody", ""),
            ("SharedSchema", "S"),
            ("SharedPrefix", "P"),
            ("HolderSchema", "S"),
            ("HolderOther", "D"),
        ],
    );
}

/// Reviewer cases (M1b review): a nested formal read after an earlier root
/// of the same member (planning context), soft rejection through a nested
/// supports consumer (receiver member evidence), and per-requester origins of
/// a shared root failure.
#[test]
fn review_cases_preserve_values_and_failure_origins() {
    compare("nested formal reads after a root read", "module Name[value V:Text] { public alias Key = \"name\"; public alias Value = V }
        module U[module H] requires evaluate(true) { public alias R = H.Value
            public alias K = H.Key }
        module V2[module H] requires evaluate(true) { public alias R = U[H].R
            public alias K = U[H].K }
        module Test { public alias C = U[Name[\"p\"]].K; public alias K = V2[Name[\"p\"]].K; public alias CR = U[Name[\"p\"]].R;
            public alias R = V2[Name[\"p\"]].R; public alias N = \"name\"; public alias P = \"p\" }",
        &[("C", "N"), ("K", "N"), ("CR", "P"), ("R", "P")]);
    compare("formal read cause reaches a nested supports consumer", "module Name[value V:Text] { public alias Key = \"name\"; public alias Value = V }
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
/// admission failures and distinct binding contexts keep their outcomes without
/// a synchronous evaluator escape.
#[test]
fn signature_and_slot_requests_stay_on_the_scheduler() {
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
    let work = compare(
        "signatures and slots",
        source,
        &[
            ("A", "Four"),
            ("B", ""),
            ("C", ""),
            ("D", "Three"),
            ("E", "Five"),
        ],
    );
    assert!(
        get(&work, "retained_signature_nodes") > 0,
        "signatures are graph nodes"
    );
    assert!(
        get(&work, "retained_slot_nodes") > 0,
        "slots are graph nodes"
    );
    program(source, |s, scope| {
        for alias in ["A", "B", "D", "E"] {
            let _ = resolve(s, scope, alias);
        }
        support::assert_scheduler_roots(s);
    });
}

/// M3 checks requested at the handoff:
/// - signature failures are reported at each call site, including two callers
///   (two parents, and two guards of one candidate) sharing one failing
///   callee default;
/// - a signature first requested deep inside a graph keeps the effective
///   resolution-depth limit: across a sweep of limits, every outcome and
///   resource failure keeps E_ALIAS_LIMIT and does not start another driver.
#[test]
fn signature_sites_and_depth_limits_follow_the_contract() {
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
        program_with_depth(&source, limit, |s, scope| {
            let mut failures = 0;
            for alias in ["A", "B"] {
                if let Err(e) = resolve(s, scope, alias) {
                    failures += 1;
                    assert_eq!(e.code, "E_ALIAS_LIMIT", "depth {limit}: {e:?}");
                }
            }
            if limit == 16 {
                assert!(failures > 0, "the over-limit chain must fail");
            }
            support::assert_scheduler_roots(s);
        });
    }
}

/// A key absent from n distinct options: one member graph walks the chain,
/// evaluating each level's `Head.Key` guard through a formal member read.
fn chain(size: usize) -> Vec<(&'static str, u64)> {
    let options = (0..size)
        .map(|i| format!("Prefix[\"p{i}\"]"))
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!(
        "{READER}\nmodule Test {{ public alias A = ReadOption[\"schema\", \"none\", {options}].Value; public alias E = \"none\" }}"
    );
    let mut work = Vec::new();
    program(&source, |s, scope| {
        let want = resolve(s, scope, "E").unwrap();
        let before = counters(s);
        assert_eq!(resolve(s, scope, "A").unwrap(), want);
        work = before
            .into_iter()
            .zip(counters(s))
            .map(|((n, a), (_, b))| (n, b - a))
            .collect();
        assert!(!s.route_audit.in_task.contains_key("nested-run"));
    });
    assert_eq!(get(&work, "retained_runs"), 1);
    assert!(get(&work, "source_alias_bodies") > 0);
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
