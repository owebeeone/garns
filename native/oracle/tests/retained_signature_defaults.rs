//! Signature defaults are deferred until omitted, using production scheduler bindings.
mod support;

use garns_resolver::declarations::model::ScopeId;
use garns_resolver::templates::Session;
use support::{program, resolve};

type Outcome = Result<bool, (String, usize, usize, String)>;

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
                    Ok(expected.is_empty() || resolve(s, scope, expected).ok() == Some(term))
                }
                Err(e) => Err((e.code.to_string(), e.line, e.column, e.message.clone())),
            };
            result.push((format!("{alias}#{pass}"), outcome));
        }
    }
    result
}

fn run(source: &str, queries: &[(&str, &str)]) -> Vec<(String, Outcome)> {
    let mut result = None;
    program(source, |s, scope| {
        result = Some(outcomes(s, scope, queries));
        support::assert_scheduler_roots(s);
    });
    result.unwrap()
}

/// Production results and diagnostics are independent of query order.
fn compare(label: &str, source: &str, queries: &[(&str, &str)]) -> Vec<(String, Outcome)> {
    let forward = run(source, queries);
    let mut order = queries.to_vec();
    order.reverse();
    let backward = run(source, &order);
    let normalize = |mut rows: Vec<(String, Outcome)>| {
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    };
    assert_eq!(
        normalize(forward.clone()),
        normalize(backward),
        "{label}: query order"
    );
    forward
}

const SOURCE: &str = "module Div[value N:Integer = 1 / 0] { public alias R = N }
    module Bad[value N:Integer = 1 + \"x\"] { public alias R = N }
    module Good[value N:Integer = 2 + 3] { public alias R = N }
    module Wrap[value V:Integer] { public alias S = Div[V].R; public alias O = Div[].R; public alias B = Bad[V].R; public alias G = Good[].R }
    module Test {
        public alias DivSupplied = Div[3].R; public alias DivOmitted = Div[].R;
        public alias BadSupplied = Bad[3].R; public alias BadOmitted = Bad[].R;
        public alias GoodOmitted = Good[].R; public alias GoodSupplied = Good[7].R;
        public alias WrapSupplied = Wrap[4].S; public alias WrapOmitted = Wrap[4].O;
        public alias WrapBad = Wrap[4].B; public alias WrapGood = Wrap[4].G;
        public alias Three = 3; public alias Four = 4; public alias Five = 5; public alias Seven = 7 }";

const QUERIES: &[(&str, &str)] = &[
    ("DivSupplied", "Three"),
    ("DivOmitted", ""),
    ("BadSupplied", "Three"),
    ("BadOmitted", ""),
    ("GoodOmitted", "Five"),
    ("GoodSupplied", "Seven"),
    ("WrapSupplied", "Four"),
    ("WrapOmitted", ""),
    ("WrapBad", "Four"),
    ("WrapGood", "Five"),
];

/// Before M4b every route failed the supplied cases at signature time with the
/// default's error. Omitted formals keep exactly that code, position and message.
#[test]
fn supplied_formals_never_evaluate_their_defaults() {
    let outcomes = compare("signature defaults", SOURCE, QUERIES);
    let div = Err((
        "E_CONSTANT_UNSUPPORTED".to_owned(),
        1,
        30,
        "unsupported constant operator /".to_owned(),
    ));
    let bad = Err((
        "E_CONSTANT_OPERAND_TYPE".to_owned(),
        2,
        34,
        "expected IntegerValue".to_owned(),
    ));
    for (alias, outcome) in &outcomes {
        let name = alias.split('#').next().unwrap();
        let want = match name {
            "DivOmitted" | "WrapOmitted" => div.clone(),
            "BadOmitted" => bad.clone(),
            _ => Ok(true),
        };
        assert_eq!(outcome, &want, "{alias}");
    }
}

/// A default that reads an earlier formal, and a chained one, still evaluate in
/// the binding so far; a dependent failing default fails only when omitted.
#[test]
fn dependent_defaults_evaluate_in_the_binding_so_far() {
    let source = "module Pair[value N:Integer, value M:Integer = N * 2, value P:Integer = M + N] { public alias R = P }
        module Late[value N:Integer, value M:Integer = N + \"x\"] { public alias R = N }
        module Test { public alias A = Pair[1].R; public alias B = Pair[1, 5].R; public alias C = Late[1, 2].R;
            public alias D = Late[1].R; public alias Three = 3; public alias Six = 6; public alias One = 1 }";
    let outcomes = compare(
        "dependent defaults",
        source,
        &[("A", "Three"), ("B", "Six"), ("C", "One"), ("D", "")],
    );
    for (alias, outcome) in &outcomes {
        if alias.starts_with("D#") {
            assert!(
                matches!(outcome, Err((code, 2, _, _)) if code == "E_CONSTANT_OPERAND_TYPE"),
                "{alias}: {outcome:?}"
            );
        } else {
            assert_eq!(outcome, &Ok(true), "{alias}");
        }
    }
}
