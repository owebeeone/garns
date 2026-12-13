//! Written constructors use the production scheduler in both query orders.
mod support;
use garns_resolver::declarations::model::ScopeId;
use garns_resolver::templates::Session;
use std::collections::BTreeMap;
use support::{counters, program, resolve};

type Outcome = Result<bool, (String, usize, usize, String)>;
struct Run {
    outcomes: Vec<(String, Outcome)>,
    in_task: BTreeMap<String, u64>,
    warm_formations: u64,
    constructors: u64,
}
fn outcomes(
    s: &mut Session<'_>,
    scope: ScopeId,
    queries: &[(&str, &str)],
) -> Vec<(String, Outcome)> {
    let mut result = Vec::new();
    for pass in 0..2 {
        for &(alias, expected) in queries {
            let outcome = match resolve(s, scope, alias) {
                Ok(term) => {
                    assert!(!expected.is_empty(), "{alias} unexpectedly succeeded");
                    assert_eq!(term, resolve(s, scope, expected).unwrap(), "{alias}");
                    Ok(true)
                }
                Err(e) => {
                    assert!(expected.is_empty(), "{alias}: {e:?}");
                    Err((e.code.to_owned(), e.line, e.column, e.message))
                }
            };
            result.push((format!("{alias}#{pass}"), outcome));
        }
    }
    result
}
fn run(source: &str, queries: &[(&str, &str)]) -> Run {
    let mut result = None;
    program(source, |s, scope| {
        let outcomes = outcomes(s, scope, queries);
        let formed = |s: &Session<'_>| {
            s.store.counters.retained_argument_values + s.store.counters.retained_default_values
        };
        let before = formed(s);
        let _ = self::outcomes(s, scope, queries);
        support::assert_scheduler_roots(s);
        result = Some(Run {
            outcomes,
            in_task: s
                .route_audit
                .in_task
                .iter()
                .map(|(k, v)| (k.to_string(), *v))
                .collect(),
            warm_formations: formed(s) - before,
            constructors: s.store.counters.retained_constructor_values,
        });
    });
    result.unwrap()
}
fn compare(label: &str, source: &str, queries: &[(&str, &str)]) -> Run {
    let forward = run(source, queries);
    let mut reversed = queries.to_vec();
    reversed.reverse();
    let backward = run(source, &reversed);
    let normalized = |mut rows: Vec<(String, Outcome)>| {
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    };
    assert_eq!(
        normalized(forward.outcomes.clone()),
        normalized(backward.outcomes),
        "{label}: query order"
    );
    assert_eq!(forward.warm_formations, 0);
    assert_eq!(backward.warm_formations, 0);
    assert!(forward.in_task.is_empty());
    forward
}

const LIBRARY: &str = "module Tuple[...Items] {}
    module Len[module X];
    specialize module Len[Tuple[]] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 }
    module Box[type T] {}";

const SOURCE: &str = "
    module Use[value K] { public alias Result = Text }
    specialize[value K] module Use[K] requires supports(Len[Tuple[K, 2]]) { public alias Result = Integer }
    module Typed[type T] { public alias Result = Text }
    specialize[type T] module Typed[T] requires supports(Len[Tuple[1, T]]) { public alias Result = Integer }
    module Sum[value K] { public alias Result = Text }
    specialize[value K] module Sum[K] requires supports(Len[Tuple[K + 1, K * 2]]) { public alias Result = Integer }
    module Bad[value K] { public alias Result = Text }
    specialize[value K] module Bad[K] requires supports(Len[Tuple[1 / K]]) { public alias Result = Integer }
    module Test { public alias I = Integer; public alias T = Text;
        public alias Good = Use[1].Result; public alias Wrong = Use[\"x\"].Result;
        public alias TypeElement = Typed[Integer].Result;
        public alias Operators = Sum[3].Result; public alias OperatorWrong = Sum[\"x\"].Result;
        public alias Failing = Bad[1].Result }";

const QUERIES: &[(&str, &str)] = &[
    ("Good", "I"),
    ("Wrong", "T"),
    // supports checks this selected interface, not the recursive Result body.
    ("TypeElement", "I"),
    ("Operators", "I"),
    ("OperatorWrong", ""),
    ("Failing", ""),
];

#[test]
fn written_constructor_arguments_are_stable_across_query_orders() {
    let result = compare(
        "written constructors",
        &format!("{LIBRARY}{SOURCE}"),
        QUERIES,
    );
    assert!(result.constructors > 0);
}

#[test]
fn constructor_completion_and_scalar_arguments_have_no_legacy_escapes() {
    compare(
        "plain constructor",
        &format!("{LIBRARY}{SOURCE}"),
        &[("Good", "I"), ("Wrong", "T")],
    );
}

fn work(size: usize) -> Vec<(&'static str, u64)> {
    let items = (1..size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    let source = format!(
        "{LIBRARY}
        module Use[value K] {{ public alias Result = Text }}
        specialize[value K] module Use[K] requires supports(Len[Tuple[K, {items}]]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[0].Result; public alias I = Integer }}"
    );
    let mut work = Vec::new();
    program(&source, |s, scope| {
        let want = resolve(s, scope, "I").unwrap();
        let before = counters(s);
        let constructors = s.store.counters.retained_constructor_values;
        assert_eq!(resolve(s, scope, "A").unwrap(), want);
        assert!(
            s.store.counters.retained_constructor_values > constructors,
            "graph constructor"
        );
        work = before
            .into_iter()
            .zip(counters(s))
            .map(|((name, a), (_, b))| (name, b - a))
            .collect();
    });
    work
}

/// A written constructor of 64/256 elements in one guard: argument formation,
/// pack capture, child selection, structural composition and projection grow
/// within 4.5x for a fourfold input on every counter.
#[test]
fn written_constructor_work_grows_linearly() {
    let (small, large) = (work(64), work(256));
    let mut failures = Vec::new();
    for ((name, a), (_, b)) in small.into_iter().zip(large) {
        if b * 10 > a.max(1) * 45 {
            failures.push(format!("{name}: {a} -> {b}"));
        }
    }
    assert!(failures.is_empty(), "exceeds 4.5x: {failures:?}");
}

/// Review regressions (early check):
/// - `V0`: a graph-formed pack element (`1 / K`) must not fail before an
///   earlier element the binder forms (`Box[K]`, a kind error at its own site);
/// - `X1`: a constructor whose receiving formal is a value (`PV[value V]`) is not
///   a valid value input, so its argument-kind error remains hard;
/// - `U3`: a soft rejection re-checks graph-formed inputs as formed and never
///   forms them again through the binder's former.
#[test]
fn review_regressions_keep_pre_m4b_outcomes() {
    let source = format!("{LIBRARY}
        module Probe[module X] {{}}
        module VI[value A:Integer] {{}}
        module PV[value V] {{}}
        module V[value K] {{ public alias R = Text }}
        specialize[value K] module V[K] requires supports(Len[Tuple[Box[K], 1 / K]]) {{ public alias R = Integer }}
        module X[value K] {{ public alias R = Text }}
        specialize[value K] module X[K] requires supports(PV[Tuple[K]]) {{ public alias R = Integer }}
        module U3[value K] {{ public alias R = Text }}
        specialize[value K] module U3[K] requires supports(Probe[VI[K]]) {{ public alias R = Integer }}
        module Test {{ public alias I = Integer; public alias T = Text;
            public alias V0 = V[0].R; public alias X1 = X[1].R;
            public alias U3x = U3[\"x\"].R; public alias U3one = U3[1].R }}");
    let runs = compare(
        "review regressions",
        &source,
        &[("V0", ""), ("X1", ""), ("U3x", "T"), ("U3one", "I")],
    );
    let v0 = &runs.outcomes[0].1;
    assert!(
        matches!(v0, Err((code, ..)) if code == "E_ARGUMENT_KIND"),
        "{v0:?}"
    );
    let rejection = compare("soft rejection", &source, &[("U3x", "T")]);
    let graph = &rejection.in_task;
    assert!(
        !graph.contains_key("use-argument"),
        "graph-formed inputs formed again: {graph:?}"
    );
}

/// A constructor family with a value formal keeps signature, binding and
/// completion requests inside the scheduler.
#[test]
fn value_formal_constructor_completion_is_the_only_signature_escape() {
    let source = format!("{LIBRARY}
        module Probe[module X] {{}}
        module VN[value A] {{}}
        module U[value K] {{ public alias R = Text }}
        specialize[value K] module U[K] requires supports(Probe[VN[K]]) {{ public alias R = Integer }}
        module Test {{ public alias I = Integer; public alias Good = U[1].R }}");
    let runs = compare("value-formal constructor", &source, &[("Good", "I")]);
    assert!(runs.in_task.is_empty());
}
