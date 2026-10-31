//! Correctness of the Gate 0 prototype on its program shapes.

use garns_resolver::prototype::{resolve, Outcome};
use garns_syntax::Parser;

fn parser() -> Parser {
    Parser::embedded().expect("embedded parser table")
}

fn creation(outcome: &Outcome) -> String {
    let created = outcome.creations.first().expect("one creation");
    let term = outcome
        .terms
        .iter()
        .position(|t| *t == garns_resolver::prototype::Term::Instance(created.instance))
        .unwrap() as u32;
    outcome.render(term, 4)
}

fn codes(outcome: &Outcome) -> Vec<&'static str> {
    outcome.diagnostics.iter().map(|d| d.code).collect()
}

pub fn counted_chain(depth: usize) -> String {
    format!(
        "module C[value N:Integer] {{public alias T = C[N-1].T}} \
         specialize module C[0] {{public alias T = Integer}} \
         module Use[type V] {{}} create Use[C[{depth}].T] as k"
    )
}

pub fn peeling(length: usize) -> String {
    let elements = vec!["Integer"; length].join(", ");
    format!(
        "module Count[...Xs]; \
         specialize module Count[] {{public alias T = Text}} \
         specialize[type H, ...Rest] module Count[H, Rest...] {{public alias T = Count[Rest...].T}} \
         module Use[type V] {{}} create Use[Count[{elements}].T] as k"
    )
}

#[test]
fn counted_alias_chain_resolves_at_every_depth() {
    let parser = parser();
    for depth in [0, 1, 2, 3, 40, 1000] {
        let outcome = resolve(&parser, &counted_chain(depth), 65_536).unwrap();
        assert!(outcome.diagnostics.is_empty(), "depth {depth}: {:?}", outcome.diagnostics);
        assert_eq!(creation(&outcome), "Use[Integer]", "depth {depth}");
    }
}

#[test]
fn pack_peeling_resolves_to_the_empty_specialization() {
    let parser = parser();
    for length in [0, 1, 2, 40, 1000] {
        let outcome = resolve(&parser, &peeling(length), 65_536).unwrap();
        assert!(outcome.diagnostics.is_empty(), "length {length}: {:?}", outcome.diagnostics);
        assert_eq!(creation(&outcome), "Use[Text]", "length {length}");
    }
}

#[test]
fn peeling_shares_pack_storage_and_never_compares_elements() {
    let parser = parser();
    let outcome = resolve(&parser, &peeling(2000), 65_536).unwrap();
    assert!(outcome.diagnostics.is_empty());
    assert_eq!(outcome.counters.pack_comparisons, 0);
    // One element array for the written pack; every tail is a slice of it.
    assert_eq!(outcome.pack_arrays.len(), 1);
}

#[test]
fn depth_limit_reports_the_budget_diagnostic_instead_of_overflowing() {
    let parser = parser();
    let outcome = resolve(&parser, &counted_chain(500), 100).unwrap();
    assert_eq!(codes(&outcome), vec!["E_ALIAS_LIMIT"]);
    assert!(outcome.diagnostics[0].message.contains("--max-template-depth"));
    let fits = resolve(&parser, &counted_chain(99), 100).unwrap();
    assert!(fits.diagnostics.is_empty(), "{:?}", fits.diagnostics);
}

#[test]
fn cycles_and_missing_specializations_are_diagnosed() {
    let parser = parser();
    let cycle = resolve(&parser, "module C[value N:Integer] {public alias T = C[N].T} module Use[type V] {} create Use[C[1].T] as k", 100).unwrap();
    assert_eq!(codes(&cycle), vec!["E_ALIAS_CYCLE"]);
    let missing = resolve(&parser, "module Count[...Xs]; specialize[type H, ...Rest] module Count[H, Rest...] {public alias T = Count[Rest...].T} module Use[type V] {} create Use[Count[Integer].T] as k", 100).unwrap();
    assert_eq!(codes(&missing), vec!["E_NO_SPECIALIZATION"]);
}

#[test]
fn equal_instances_share_one_identity() {
    let parser = parser();
    let source = "module C[value N:Integer] {public alias T = C[N-1].T} specialize module C[0] {public alias T = Integer} \
                  module Use[type V] {} create Use[C[5].T] as a create Use[C[5].T] as b";
    let outcome = resolve(&parser, source, 100).unwrap();
    assert_eq!(outcome.creations.len(), 2);
    assert_eq!(outcome.creations[0].instance, outcome.creations[1].instance);
    // C[5]..C[0] plus Use[Integer]: seven instances, each member resolved once.
    assert_eq!(outcome.counters.instances, 7);
    assert_eq!(outcome.counters.member_resolutions, 6);
}
