//! M4b: a written constructor argument of a `supports` guard
//! (`supports(Len[Tuple[K, 2]])`) runs on the retained route, and is bound
//! through the one resumable binder: its signature is a graph signature node
//! and its value inputs (including pack elements) are graph values. Only the
//! application completion after binding (`complete_application_use`: the
//! in-graph `application`, `selection` and `use-application` transitions) stays
//! on the existing route, visible until M5b.
//!
//! Every query set runs in three modes, both orders, with a warm repeat: the
//! graph route; the pre-M4 binder (`retained_argument_route = false`, which
//! forms the constructor with `form_actual_use`); and the legacy member route.
mod support;

use std::collections::BTreeMap;

use garns_resolver::declarations::model::ScopeId;
use garns_resolver::templates::Session;
use support::{counters, program, resolve};

type Outcome = Result<bool, (String, usize, usize, String)>;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Graph,
    Binder,
    Legacy,
    /// The M4b oracle: constructor admission off (`retained_constructor_route`),
    /// so a guard with a written constructor keeps the existing route.
    Off,
}

fn outcomes(s: &mut Session<'_>, scope: ScopeId, queries: &[(&str, &str)]) -> Vec<(String, Outcome)> {
    let mut result = Vec::new();
    for pass in 0..2 {
        for &(alias, expected) in queries {
            let outcome = match resolve(s, scope, alias) {
                Ok(term) => Ok(expected.is_empty() || resolve(s, scope, expected).ok() == Some(term)),
                Err(e) => Err((e.code.to_string(), e.line, e.column, e.message.clone())),
            };
            result.push((format!("{alias}#{pass}"), outcome));
        }
    }
    result
}

struct Run {
    outcomes: Vec<(String, Outcome)>,
    in_task: BTreeMap<String, u64>,
    constructors: u64,
    warm_formations: u64,
}

fn run(source: &str, queries: &[(&str, &str)], mode: Mode) -> Run {
    let mut result = None;
    program(source, |s, scope| {
        s.retained_argument_route = mode != Mode::Binder;
        s.retained_member_route = mode != Mode::Legacy;
        s.retained_constructor_route = mode != Mode::Off;
        let mut outcomes = outcomes(s, scope, queries);
        let formed = |s: &Session<'_>| {
            let c = &s.store.counters;
            c.retained_argument_values + c.retained_default_values + c.retained_constructor_values
        };
        let before = formed(s);
        let warm = self::outcomes(s, scope, queries);
        outcomes.extend(warm.into_iter().map(|(alias, outcome)| (format!("{alias}+warm"), outcome)));
        assert!(!s.route_audit.in_task.contains_key("nested-run"), "{mode:?}: nested retained run");
        result = Some(Run {
            outcomes,
            in_task: s.route_audit.in_task.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            constructors: s.store.counters.retained_constructor_values,
            warm_formations: formed(s) - before,
        });
    });
    result.unwrap()
}

/// Every mode and order agree; returns the forward-order runs.
fn compare(label: &str, source: &str, queries: &[(&str, &str)]) -> Vec<(Mode, Run)> {
    let mut forward = Vec::new();
    for reverse in [false, true] {
        let mut order = queries.to_vec();
        if reverse {
            order.reverse();
        }
        let runs = [Mode::Graph, Mode::Binder, Mode::Legacy, Mode::Off].map(|mode| (mode, run(source, &order, mode)));
        assert_eq!(runs[0].1.outcomes, runs[1].1.outcomes, "{label}: graph vs binder (reverse={reverse})");
        assert_eq!(runs[0].1.outcomes, runs[2].1.outcomes, "{label}: graph vs legacy (reverse={reverse})");
        // Against the pre-M4b route: every outcome and diagnostic is unchanged.
        assert_eq!(runs[0].1.outcomes, runs[3].1.outcomes, "{label}: graph vs pre-M4b (reverse={reverse})");
        if !reverse {
            forward = runs.into_iter().collect();
        }
    }
    forward
}

fn mode(runs: &[(Mode, Run)], mode: Mode) -> &Run {
    &runs.iter().find(|(m, _)| *m == mode).unwrap().1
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
    ("TypeElement", "T"),
    ("Operators", "I"),
    ("OperatorWrong", ""),
    ("Failing", ""),
];

/// Outcomes and diagnostics (code, line, column, message) equal the binder's
/// own formation and the legacy route in both orders, warm included; a warm
/// repeat forms nothing again on the graph route.
#[test]
fn written_constructor_arguments_agree_with_the_binder_and_legacy_routes() {
    let runs = compare("written constructors", &format!("{LIBRARY}{SOURCE}"), QUERIES);
    let graph = mode(&runs, Mode::Graph);
    assert!(graph.constructors > 0, "constructors are bound by graph requests");
    assert_eq!(mode(&runs, Mode::Binder).constructors, 0);
    assert_eq!(graph.warm_formations, 0, "a warm repeat formed values again");
    eprintln!("graph {:?}\nbinder {:?}", graph.in_task, mode(&runs, Mode::Binder).in_task);
}

/// Exact in-graph transitions for the plain constructor case: no binder
/// formation (`use-argument`) remains; the scalar leaf `K` (E4) and the
/// application completion (M5b) do.
#[test]
fn only_application_completion_and_scalar_leaves_remain_in_the_graph() {
    let runs = compare("plain constructor", &format!("{LIBRARY}{SOURCE}"), &[("Good", "I"), ("Wrong", "T")]);
    let graph: BTreeMap<&str, u64> = mode(&runs, Mode::Graph).in_task.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let expected: BTreeMap<&str, u64> =
        [("application", 2), ("selection", 2), ("use-application", 2), ("use-reference", 2)].into_iter().collect();
    assert_eq!(graph, expected);
    let binder = &mode(&runs, Mode::Binder).in_task;
    assert_eq!(binder.get("use-argument"), Some(&6), "{binder:?}");
}

fn work(size: usize) -> Vec<(&'static str, u64)> {
    let items = (1..size).map(|i| i.to_string()).collect::<Vec<_>>().join(", ");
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
        assert!(s.store.counters.retained_constructor_values > constructors, "graph constructor");
        work = before.into_iter().zip(counters(s)).map(|((name, a), (_, b))| (name, b - a)).collect();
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
///   admitted, so the guard keeps its pre-M4b route and diagnostic;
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
    let runs = compare("review regressions", &source, &[("V0", ""), ("X1", ""), ("U3x", "T"), ("U3one", "I")]);
    let v0 = &mode(&runs, Mode::Graph).outcomes[0].1;
    assert!(matches!(v0, Err((code, ..)) if code == "E_ARGUMENT_KIND"), "{v0:?}");
    let rejection = compare("soft rejection", &source, &[("U3x", "T")]);
    let graph = &mode(&rejection, Mode::Graph).in_task;
    assert!(!graph.contains_key("use-argument"), "graph-formed inputs formed again: {graph:?}");
}

/// A constructor family with a value formal (`VN[value A]`): its application
/// completion (M5b) computes one signature outside a graph node, on the graph
/// and binder routes alike, so the in-graph `signature` transition belongs to
/// that completion, not to graph formation. No binder formation remains.
#[test]
fn value_formal_constructor_completion_is_the_only_signature_escape() {
    let source = format!("{LIBRARY}
        module Probe[module X] {{}}
        module VN[value A] {{}}
        module U[value K] {{ public alias R = Text }}
        specialize[value K] module U[K] requires supports(Probe[VN[K]]) {{ public alias R = Integer }}
        module Test {{ public alias I = Integer; public alias Good = U[1].R }}");
    let runs = compare("value-formal constructor", &source, &[("Good", "I")]);
    let graph = &mode(&runs, Mode::Graph).in_task;
    let binder = &mode(&runs, Mode::Binder).in_task;
    assert_eq!(graph.get("signature"), Some(&1), "{graph:?}");
    assert_eq!(binder.get("signature"), Some(&1), "{binder:?}");
    assert!(!graph.contains_key("use-argument"), "{graph:?}");
}
