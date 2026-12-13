//! Argument/default formation uses production scheduler producers in either query order.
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
fn argument_and_default_values_agree_in_both_query_orders() {
    compare("arguments and defaults", SOURCE, QUERIES);
}

#[test]
fn value_and_type_arguments_have_no_synchronous_binder_escape() {
    let value_only: Vec<_> = QUERIES
        .iter()
        .copied()
        .filter(|(alias, _)| *alias != "K")
        .collect();
    compare("value arguments", SOURCE, &value_only);
    compare("type argument", SOURCE, &[("K", "Int")]);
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
    compare(
        "wrapped defaults",
        &source,
        &[
            ("WA", "Three"),
            ("WB", "Six"),
            ("WC", "Seven"),
            ("WD", "One"),
            ("WE", ""),
        ],
    );
    for (alias, defaults) in [("WC", 0), ("WD", 0), ("WB", 1), ("WA", 2), ("WE", 1)] {
        program(&source, |s, scope| {
            let before = s.store.counters.retained_default_values;
            let _ = resolve(s, scope, alias);
            assert_eq!(
                s.store.counters.retained_default_values - before,
                defaults,
                "{alias}"
            );
            assert!(
                !s.route_audit.in_task.contains_key("use-argument"),
                "{alias}: {:?}",
                s.route_audit.in_task
            );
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
        work = before
            .into_iter()
            .zip(counters(s))
            .map(|((n, a), (_, b))| (n, b - a))
            .collect();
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
    compare(
        "module and value probe defaults",
        source,
        &[("A", "Zero"), ("B", "One")],
    );
}
