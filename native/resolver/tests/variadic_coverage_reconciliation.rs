//! M4b: reconciliation of the handoff's remaining variadic coverage list
//! against the current resolver. Each row pins the outcome and the route of the
//! observed family's uncached root selection: `R` (retained scheduler), `E`
//! (existing recursive route) or `N` (no selection). The table separates
//! scheduler coverage from older-route behaviour; it introduces no language
//! rule. Typed, constrained and defaulted pack formals have no syntax (the
//! grammar admits only `[public] ...Name`; D-10 dropped pack defaults), so they
//! are pinned as parse errors rather than as a route gap.
mod support;

use garns_resolver::templates::Session;
use garns_syntax::Parser;
use support::{program, resolve};

type Route = (u64, u64);
const R: Route = (1, 0);
const E: Route = (0, 1);

/// (alias; expected alias, "" for an error, or "PENDING"; error code; observed
/// family; its uncached root selections as (retained, existing))
type Check = (&'static str, &'static str, &'static str, &'static str, Route);

fn observe(session: &mut Session<'_>, scope: garns_resolver::declarations::model::ScopeId, item: Check, label: &str) {
    let (alias, expected, code, family, want) = item;
    let mut names = family.split('.');
    let mut symbol = session.core.lookup(names.next().unwrap(), scope).unwrap();
    for name in names {
        let members = session.core.symbol(symbol).members().unwrap();
        symbol = session.core.lookup(name, members).unwrap();
    }
    let before = session.route_selections(symbol);
    let actual = resolve(session, scope, alias);
    let after = session.route_selections(symbol);
    let ok = match (&actual, expected) {
        (Err(error), "") => error.code == code,
        (Ok(term), "PENDING") => session.store.contains_dependent(*term),
        (Ok(term), want) if !want.is_empty() && want != "PENDING" => {
            resolve(session, scope, want).ok() == Some(*term)
        }
        _ => false,
    };
    let route = (after.0 - before.0, after.1 - before.1);
    assert!(ok, "{label}: {alias}: {:?}", actual.map_err(|e| (e.code, e.message)));
    assert_eq!(route, want, "{label}: {alias} route (retained, existing)");
}

const TUPLE: &str = "module Tuple[...Items] {}";
const BOX: &str = "module Box[type T] {}";

fn programs() -> Vec<(&'static str, String, Vec<Check>)> {
    vec![
        (
            // Nested packs in expansion positions: an elementwise pattern and a
            // nested expansion inside an outer one (D3) in support arguments.
            "nested packs in expansion positions of a support guard",
            format!("{TUPLE}{BOX}
            module Any[...Xs] {{ public alias Result = 0 }}
            module Modules[...Xs];
            specialize module Modules[] {{ public alias Result = 0 }}
            specialize[module H, ...T] module Modules[H, T...] {{ public alias Result = Modules[T...].Result + 1 }}
            module Each[...Xs] {{ public alias Result = Text }}
            specialize[type H, ...T] module Each[H, T...] requires supports(Any[Box[T]...]) {{ public alias Result = Integer }}
            module Typed[...Xs] {{ public alias Result = Text }}
            specialize[type H, ...T] module Typed[H, T...] requires supports(Modules[Box[T]...]) {{ public alias Result = Integer }}
            module Nest[...Xs] {{ public alias Result = Text }}
            specialize[type H, ...T] module Nest[H, T...] requires supports(Any[Tuple[T...], T...]) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Elementwise = Each[Integer, Text].Result;
                public alias ElementwiseConsumed = Typed[Integer, Text, Boolean].Result;
                public alias Nested = Nest[Integer, Text].Result }}"),
            vec![
                // Elementwise expansion in a guard argument keeps the existing
                // route; a bare expansion and a nested one inside it are retained.
                ("Elementwise", "I", "", "Each", E),
                ("ElementwiseConsumed", "I", "", "Typed", E),
                ("Nested", "I", "", "Nest", R),
            ],
        ),
        (
            // Pack-dependent specialization patterns: one pack in two sequences
            // (D4 repeated pack equality) and per-sequence packs.
            "pack-dependent specialization patterns",
            format!("{TUPLE}
            module Same[module X, module Y] {{ public alias Result = Text }}
            specialize[...A] module Same[Tuple[A...], Tuple[A...]] {{ public alias Result = Integer }}
            module Split[module X, module Y] {{ public alias Result = Text }}
            specialize[...A, ...B] module Split[Tuple[A...], Tuple[Integer, B...]] {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Equal = Same[Tuple[Integer, Text], Tuple[Integer, Text]].Result;
                public alias Unequal = Same[Tuple[Integer], Tuple[Text]].Result;
                public alias Prefix = Split[Tuple[Text], Tuple[Integer, Text]].Result;
                public alias NoPrefix = Split[Tuple[Text], Tuple[Text]].Result }}"),
            vec![
                ("Equal", "I", "", "Same", R),
                ("Unequal", "T", "", "Same", R),
                ("Prefix", "I", "", "Split", R),
                ("NoPrefix", "T", "", "Split", R),
            ],
        ),
        (
            // Non-deduced pattern elements read through the member route: a
            // value expression of a deduced formal beside a pack capture.
            "non-deduced member-route checks",
            "module Holder[value V:Integer] {
                public module P[value K:Integer, ...Xs] { public alias Result = Text }
                specialize[...Xs] module P[V + 1, Xs...] { public alias Result = Integer }
                public alias Hit = P[V + 1, Text].Result;
                public alias Miss = P[V, Text].Result
            }
            module Test { public alias I = Integer; public alias T = Text;
                public alias Hit = Holder[1].Hit; public alias Miss = Holder[1].Miss }"
                .to_owned(),
            vec![("Hit", "I", "", "Holder.P", R), ("Miss", "T", "", "Holder.P", R)],
        ),
    ]
}

#[test]
fn coverage_rows_pin_outcome_and_route() {
    for (label, source, checks) in programs() {
        program(&source, |s, scope| {
            for &item in &checks {
                observe(s, scope, item, label);
            }
        });
    }
}

#[test]
fn typed_constrained_and_defaulted_pack_formals_have_no_syntax() {
    let parser = Parser::embedded().unwrap();
    for source in [
        "module F[...Xs: Integer] {}",
        "module F[...Xs = Integer] {}",
        "module F[value ...Xs] {}",
    ] {
        assert!(parser.parse(source).is_err(), "{source} parsed");
    }
    assert!(parser.parse("module F[public ...Xs] {}").is_ok());
}
