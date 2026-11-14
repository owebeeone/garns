//! Correctness of the Gate 0 prototype on its program shapes.

use garns_resolver::prototype::{resolve, Outcome, SHOWN_PACK_ELEMENTS};
use garns_resolver::stack::STACK_BYTES_PER_LEVEL;
use garns_syntax::{Failure, Parser};

/// The default `--max-template-depth` (plan R4).
const DEFAULT_LIMIT: usize = 65_536;

fn parser() -> Parser {
    Parser::embedded().expect("embedded parser table")
}

/// The first creation, as rendered during resolution.
fn creation(outcome: &Outcome) -> String {
    let created = outcome.creations.first().expect("one creation");
    assert_eq!(outcome.terms[created.term as usize], garns_resolver::prototype::Term::Instance(created.instance));
    created.rendered.clone()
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

/// The counted chain with `nesting` applications of `Box` around each step's recursion,
/// so every counted level also carries that much uncounted recursion.
pub fn nested_chain(nesting: usize, depth: usize) -> String {
    let open = "Box[".repeat(nesting);
    let close = "]".repeat(nesting);
    format!(
        "module Box[type T] {{}} \
         module C[value N:Integer] {{public alias T = {open}C[N-1].T{close}}} \
         specialize module C[0] {{public alias T = Integer}} \
         module Use[type V] {{}} create Use[C[{depth}].T] as k"
    )
}

/// The deepest nesting the parser accepts in that alias body; one more exceeds the
/// syntax tree depth limit.
pub fn deepest_nesting(parser: &Parser) -> usize {
    let mut nesting = 0;
    while parser.parse(&nested_chain(nesting + 1, 1)).is_ok() {
        nesting += 1;
    }
    assert!(matches!(parser.parse(&nested_chain(nesting + 1, 1)), Err(Failure::Limit)), "nesting ends at the tree depth limit");
    nesting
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

/// Gate 0 Safety P2-6: a result nested 60,000 deep is rendered during resolution, on the
/// sized thread, so this default-sized test thread only reads the string. The renderer
/// does not recurse either, so rendering it again here needs no stack.
#[test]
fn deep_results_render_on_the_sized_thread() {
    let parser = parser();
    let outcome = resolve(&parser, &nested_chain(1, 60_000), DEFAULT_LIMIT).unwrap();
    assert!(outcome.diagnostics.is_empty(), "{:?}", outcome.diagnostics);
    assert_eq!(outcome.deepest, 60_001);
    let expected = format!("Use[{}Integer{}]", "Box[".repeat(60_000), "]".repeat(60_000));
    assert!(creation(&outcome) == expected, "the rendering differs");
    let created = &outcome.creations[0];
    assert!(outcome.render(created.term, SHOWN_PACK_ELEMENTS) == expected, "rendering again differs");
}

/// Gate 0 Safety P2-5: at the default limit, the chain whose alias body nests `Box[...]`
/// as deeply as the parser accepts completes, and one level more gives the budget
/// diagnostic; neither runs out of stack. Run in debug and in release: unoptimized
/// frames are about three times larger.
#[test]
fn maximal_nesting_chain_reaches_the_limit_without_overflow() {
    let parser = parser();
    let nesting = deepest_nesting(&parser);
    assert_eq!(nesting, 28, "the sizing evidence is for 28 nested applications: re-measure STACK_BYTES_PER_LEVEL");
    let fits = resolve(&parser, &nested_chain(nesting, DEFAULT_LIMIT - 1), DEFAULT_LIMIT).unwrap();
    assert!(fits.diagnostics.is_empty(), "{:?}", fits.diagnostics);
    assert_eq!(fits.deepest, DEFAULT_LIMIT);
    let per_level = fits.stack_bytes / fits.deepest;
    assert!(per_level < STACK_BYTES_PER_LEVEL, "{per_level} bytes of stack per level");
    let boxes = nesting * (DEFAULT_LIMIT - 1);
    let expected = format!("Use[{}Integer{}]", "Box[".repeat(boxes), "]".repeat(boxes));
    assert!(creation(&fits) == expected, "the rendering differs");
    let past = resolve(&parser, &nested_chain(nesting, DEFAULT_LIMIT), DEFAULT_LIMIT).unwrap();
    assert_eq!(codes(&past), vec!["E_ALIAS_LIMIT"]);
    assert!(past.diagnostics[0].message.contains("--max-template-depth"));
    assert_eq!(past.deepest, DEFAULT_LIMIT);
}
