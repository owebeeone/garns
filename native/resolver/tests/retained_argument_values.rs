//! M4: value arguments and required value defaults are formed by graph value
//! requests before the binder step that consumes them (the resumable binder;
//! no replay). Type and module arguments keep the binder's synchronous route
//! (`use-argument`, E5) and stay visible.
//!
//! Every query set runs in fresh sessions in three modes: M4 enabled; M4
//! disabled (`retained_argument_route`, the binder forms every argument as
//! before M4); and the legacy member route (`retained_member_route`). Both
//! query orders, each with a warm repeat. Results and diagnostics (code, line,
//! column, message) must agree in every mode.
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
}

/// Resolve each (alias, expected alias or "") in order; repeat warm.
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
    /// Argument and default values formed by the warm repeat.
    warm_formations: u64,
}

fn run(source: &str, queries: &[(&str, &str)], mode: Mode) -> Run {
    let mut result = None;
    program(source, |s, scope| {
        s.retained_argument_route = mode != Mode::Binder;
        s.retained_member_route = mode != Mode::Legacy;
        let mut outcomes = outcomes(s, scope, queries);
        let formed = |s: &Session<'_>| s.store.counters.retained_argument_values + s.store.counters.retained_default_values;
        let before = formed(s);
        let warm = self::outcomes(s, scope, queries);
        outcomes.extend(warm.into_iter().map(|(alias, outcome)| (format!("{alias}+warm"), outcome)));
        assert!(!s.route_audit.in_task.contains_key("nested-run"), "{mode:?}: nested retained run");
        result = Some(Run {
            outcomes,
            in_task: s.route_audit.in_task.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            warm_formations: formed(s) - before,
        });
    });
    result.unwrap()
}

/// Runs every mode in both orders; returns the forward-order runs by mode.
fn compare(label: &str, source: &str, queries: &[(&str, &str)]) -> Vec<(Mode, Run)> {
    let mut forward = Vec::new();
    for reverse in [false, true] {
        let mut order = queries.to_vec();
        if reverse {
            order.reverse();
        }
        let runs = [Mode::Graph, Mode::Binder, Mode::Legacy].map(|mode| (mode, run(source, &order, mode)));
        // M4 changes nothing against the pre-M4 binder route, message included.
        assert_eq!(runs[0].1.outcomes, runs[1].1.outcomes, "{label}: graph vs binder (reverse={reverse})");
        // Against the legacy member route, one pinned pre-M4 difference (M5d):
        // a failing `N + "x"` default is read by the value-mode `constant`
        // evaluator on one route and the use-mode evaluator on the other (the
        // root shell and graph bodies differ in which they reach). Same code
        // and position; only these two message texts are identified.
        let pinned = |outcomes: &[(String, Outcome)]| -> Vec<(String, Outcome)> {
            outcomes
                .iter()
                .map(|(alias, outcome)| {
                    let mut outcome = outcome.clone();
                    if let Err((code, _, _, message)) = &mut outcome
                        && M5D_ALIASES.iter().any(|known| alias.starts_with(&format!("{known}#")))
                        && code == "E_CONSTANT_OPERAND_TYPE"
                        && (message == "expected IntegerValue" || message == "matching operand types required for +")
                    {
                        *message = "M5d twin".to_owned();
                    }
                    (alias.clone(), outcome)
                })
                .collect()
        };
        assert_eq!(pinned(&runs[0].1.outcomes), pinned(&runs[2].1.outcomes), "{label}: graph vs legacy (reverse={reverse})");
        if !reverse {
            forward = runs.into_iter().collect();
        }
    }
    forward
}

fn escapes(runs: &[(Mode, Run)], mode: Mode) -> &BTreeMap<String, u64> {
    &runs.iter().find(|(m, _)| *m == mode).unwrap().1.in_task
}

/// Queries whose failure is the `N + "x"` default of `Only`/`Late` (M5d twin).
const M5D_ALIASES: &[&str] = &["E", "F", "WE"];

const SOURCE: &str = "module Pair[value N:Integer, value M:Integer = N * 2, value P:Integer = M + N] requires evaluate(P > N) { public alias R = P }
    module Only[value N:Integer, value M:Integer = N + \"x\"] { public alias R = N }
    module Late[value N:Integer, value M:Integer = N + \"x\"] { public alias R = M }
    module Box[type T] { public alias R = T }
    module Use[value K:Integer] requires evaluate(true) { public alias R = 0 }
    specialize[value K:Integer] module Use[K] requires supports(Pair[K + 1]) { public alias R = Pair[K + 1].R }
    module Gate[value K:Integer] requires evaluate(true) { public alias R = 0 }
    specialize[value K:Integer] module Gate[K] requires supports(Late[K]) { public alias R = 1 }
    module Holder[value V:Integer] { public alias R = Pair[V].R + Use[V].R }
    module Test {
        public alias A = Pair[1].R; public alias A2 = Pair[1].R;
        public alias B = Pair[1, 5].R; public alias C = Pair[1, 5, 7].R;
        public alias D = Only[1, 2].R; public alias E = Only[1].R; public alias F = Late[1].R;
        public alias G = Use[2].R; public alias H = Holder[1].R; public alias I = Holder[2].R;
        public alias J = Gate[1].R; public alias K = Box[Integer].R; public alias L = Pair[1 / 0].R;
        public alias Three = 3; public alias Six = 6; public alias Seven = 7; public alias One = 1;
        public alias Nine = 9; public alias Fifteen = 15; public alias Int = Integer }";

const QUERIES: &[(&str, &str)] = &[
    ("A", "Three"),
    ("A2", "Three"),
    ("B", "Six"),
    ("C", "Seven"),
    ("D", "One"),
    ("E", ""),
    ("F", ""),
    ("G", "Nine"),
    ("H", "Nine"),
    ("I", "Fifteen"),
    ("J", ""),
    ("K", "Int"),
    ("L", ""),
];

/// Dependent, chained and failing defaults; supplied formals that leave a
/// failing default unevaluated; a dependent written argument in a supports
/// probe; shared requests (`A`/`A2`, `Pair[2]` from two callers); distinct
/// contexts (`Holder[1]`, `Holder[2]`); a failing written argument; and a type
/// argument that stays on the binder route.
#[test]
fn argument_and_default_values_agree_with_the_binder_and_legacy_routes() {
    let runs = compare("arguments and defaults", SOURCE, QUERIES);
    let graph = escapes(&runs, Mode::Graph);
    let binder = escapes(&runs, Mode::Binder);
    // Migration, not reclassification: the graph route removes `use-argument`
    // transitions and adds no class; every other class is unchanged.
    for (class, count) in graph {
        if class == "use-argument" {
            assert!(*count < binder[class], "{class}: {count} vs {}", binder[class]);
        } else {
            assert_eq!(Some(count), binder.get(class), "{class} changed");
        }
    }
    for class in binder.keys() {
        assert!(graph.contains_key(class) || class == "use-argument", "{class} vanished");
    }
    eprintln!("graph {graph:?}\nbinder {binder:?}\nlegacy {:?}", escapes(&runs, Mode::Legacy));
    for (mode, run) in &runs {
        if *mode != Mode::Binder {
            assert_eq!(run.warm_formations, 0, "{mode:?}: a warm repeat formed values again");
        }
    }
}

/// Exact in-graph transitions: only the type argument `Box[Integer]` keeps
/// binder formation; value arguments and defaults leave none.
#[test]
fn only_type_arguments_keep_binder_formation() {
    let value_only: Vec<_> = QUERIES.iter().copied().filter(|(alias, _)| *alias != "K").collect();
    let runs = compare("value arguments only", SOURCE, &value_only);
    assert!(!escapes(&runs, Mode::Graph).contains_key("use-argument"), "{:?}", escapes(&runs, Mode::Graph));
    assert!(escapes(&runs, Mode::Binder).contains_key("use-argument"));
    let runs = compare("type argument", SOURCE, &[("K", "Int")]);
    assert_eq!(escapes(&runs, Mode::Graph).get("use-argument"), escapes(&runs, Mode::Binder).get("use-argument"));
}

/// Defaults are evaluated only when required: supplied formals leave a failing
/// default unevaluated and form no default value. The applications are member
/// calls inside a graph body; a top-level application binds in the root shell
/// (the visible root `application` escape), outside M4.
#[test]
fn defaults_form_only_when_required() {
    let source = format!(
        "{}\n module Wrap[value V:Integer] {{ public alias A = Pair[V].R; public alias B = Pair[V, 5].R;
            public alias C = Pair[V, 5, 7].R; public alias D = Only[V, 2].R; public alias E = Only[V].R }}",
        SOURCE.replace("module Test {", "module Test { public alias WA = Wrap[1].A; public alias WB = Wrap[1].B;
            public alias WC = Wrap[1].C; public alias WD = Wrap[1].D; public alias WE = Wrap[1].E;")
    );
    compare("wrapped defaults", &source, &[("WA", "Three"), ("WB", "Six"), ("WC", "Seven"), ("WD", "One"), ("WE", "")]);
    for (alias, defaults) in [("WC", 0), ("WD", 0), ("WB", 1), ("WA", 2), ("WE", 1)] {
        program(&source, |s, scope| {
            let before = s.store.counters.retained_default_values;
            let _ = resolve(s, scope, alias);
            assert_eq!(s.store.counters.retained_default_values - before, defaults, "{alias}");
            assert!(!s.route_audit.in_task.contains_key("use-argument"), "{alias}: {:?}", s.route_audit.in_task);
        });
    }
}

/// N callers, each with a dependent two-step default chain and a written
/// expression argument: O(N) input. Every counter grows at most 4.5x for 4x.
fn work(count: usize) -> Vec<(&'static str, u64)> {
    let mut source = String::from(
        "module Pair[value N:Integer, value M:Integer = N * 2, value P:Integer = M + N] requires evaluate(P > N) { public alias R = P }
        module Use[value K:Integer] requires evaluate(true) { public alias R = 0 }
        specialize[value K:Integer] module Use[K] requires supports(Pair[K + 1]) { public alias R = Pair[K + 1].R }
        module Test {\n",
    );
    for index in 0..count {
        source.push_str(&format!("public alias A{index} = Use[{index}].R\n"));
    }
    source.push('}');
    let mut work = Vec::new();
    program(&source, |s, scope| {
        let before = counters(s);
        for index in 0..count {
            resolve(s, scope, &format!("A{index}")).unwrap();
        }
        work = before.into_iter().zip(counters(s)).map(|((n, a), (_, b))| (n, b - a)).collect();
    });
    work
}

#[test]
fn argument_and_default_work_grows_linearly() {
    let (small, large) = (work(64), work(256));
    let mut failures = Vec::new();
    for ((name, a), (_, b)) in small.into_iter().zip(large) {
        if a != 0 || b != 0 {
            eprintln!("64/256: {name} = {a}/{b}");
        }
        if b * 10 > a.max(1) * 45 {
            failures.push(format!("{name}: {a} -> {b}"));
        }
    }
    assert!(failures.is_empty(), "exceeds 4.5x: {failures:?}");
}

/// Review P1 (M4): in a supports probe, a default that reads an earlier
/// parameter carries the probe's permission. `Callee[K]` (a primary without an
/// implementation) has no implementation
/// for K = 1 through its default, so the candidate rejects softly (R = 0),
/// as on the binder route; chains, unconstrained and module-plus-value
/// signatures likewise. A legacy outer consumer reads the same results.
#[test]
fn probe_defaults_keep_the_probe_permission() {
    for callee in [
        "module Callee[value A:Integer, value B:Integer = A + 1];
         specialize[value A:Integer, value B:Integer] module Callee[A, B] requires evaluate(B > 5) {}",
        "module Callee[value A:Integer, value B:Integer = A * 2, value C:Integer = B + A];
         specialize[value A:Integer, value B:Integer, value C:Integer] module Callee[A, B, C] requires evaluate(C > 5) {}",
        "module Callee[value A, value B = A];
         specialize[value A, value B] module Callee[A, B] requires evaluate(B > 5) {}",
    ] {
        let source = format!(
            "{callee}
            module P[value K:Integer] {{ public alias R = 0 }}
            specialize[value K:Integer] module P[K] requires supports(Callee[K]) {{ public alias R = 1 }}
            module Outer[value V:Integer] {{ public alias R = P[V].R }}
            module Test {{ public alias A = P[1].R; public alias B = P[9].R; public alias C = Outer[1].R;
                public alias D = Outer[9].R; public alias Zero = 0; public alias One = 1 }}"
        );
        compare("probe defaults", &source, &[("A", "Zero"), ("B", "One"), ("C", "Zero"), ("D", "One")]);
    }
    let source = "module Name[value V:Text] { public alias Value = V }
        module Callee[module M, value A:Integer, value B:Integer = A + 1];
        specialize[module M, value A:Integer, value B:Integer] module Callee[M, A, B] requires evaluate(B > 5) {}
        module P[value K:Integer] { public alias R = 0 }
        specialize[value K:Integer] module P[K] requires supports(Callee[Name[\"n\"], K]) { public alias R = 1 }
        module Test { public alias A = P[1].R; public alias B = P[9].R; public alias Zero = 0; public alias One = 1 }";
    compare("module and value probe defaults", source, &[("A", ""), ("B", "")]);
}
