//! Gate 0 measurements (Rust resolver plan, Phase 1): time and stack per level, and work
//! counters, for the prototype's two program shapes at increasing depth; then the stack
//! per level of the chain with the deepest nesting between counted levels, at the
//! default limit and one level past it (Safety P2-5). Run it in both profiles:
//!
//!     cargo run --release -p garns_resolver --example gate0
//!     cargo run -p garns_resolver --example gate0
//!
//! `parse_ms` and `resolve_ms` are the two durations `prototype::resolve` reports, the
//! same pair the Python binding returns: parsing on the caller's thread, and resolution
//! (starting the sized thread, resolving and rendering on it, and joining it).

use garns_resolver::prototype::{resolve, Outcome};
use garns_resolver::stack::{reservation, STACK_BYTES_PER_LEVEL};
use garns_syntax::{Failure, Parser};

/// The default `--max-template-depth` (plan R4).
const DEFAULT_LIMIT: usize = 65_536;

fn counted_chain(depth: usize) -> String {
    format!(
        "module C[value N:Integer] {{public alias T = C[N-1].T}} \
         specialize module C[0] {{public alias T = Integer}} \
         module Use[type V] {{}} create Use[C[{depth}].T] as k"
    )
}

fn peeling(length: usize) -> String {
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
fn nested_chain(nesting: usize, depth: usize) -> String {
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
fn deepest_nesting(parser: &Parser) -> usize {
    let mut nesting = 0;
    while parser.parse(&nested_chain(nesting + 1, 1)).is_ok() {
        nesting += 1;
    }
    assert!(matches!(parser.parse(&nested_chain(nesting + 1, 1)), Err(Failure::Limit)), "nesting ends at the tree depth limit");
    nesting
}

fn work(outcome: &Outcome) -> u64 {
    let c = &outcome.counters;
    c.lookups + c.pattern_comparisons + c.pack_comparisons + c.terms + c.instances + c.selections + c.member_resolutions
}

fn main() {
    let parser = Parser::embedded().expect("embedded parser table");
    let depths = [1_024usize, 4_096, 16_384, 65_536];
    println!("shape     depth   parse_ms  resolve_ms  us/level  stack_B/level  work   work/level  diagnostics");
    for (shape, make) in [("chain", counted_chain as fn(usize) -> String), ("peeling", peeling)] {
        let mut previous: Option<(usize, u64)> = None;
        for &depth in &depths {
            let source = make(depth);
            let outcome = resolve(&parser, &source, 65_536 + 8).expect("resolves");
            let parse_ms = outcome.timings.parse.as_secs_f64() * 1e3;
            let resolve_ms = outcome.timings.resolution.as_secs_f64() * 1e3;
            let levels = outcome.deepest.max(1);
            let units = work(&outcome);
            println!(
                "{shape:8} {depth:6}  {parse_ms:8.1}  {resolve_ms:10.1}  {:8.2}  {:13}  {units:6}  {:10.2}  {}",
                resolve_ms * 1e3 / levels as f64,
                outcome.stack_bytes / levels,
                units as f64 / depth as f64,
                outcome.diagnostics.len()
            );
            if let Some((prior_depth, prior_units)) = previous {
                let ratio = units as f64 / prior_units as f64;
                let scale = depth as f64 / prior_depth as f64;
                println!("          work grew {ratio:.2}x for {scale:.0}x the depth");
            }
            previous = Some((depth, units));
        }
    }

    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    let nesting = deepest_nesting(&parser);
    println!();
    println!(
        "maximal nesting ({profile}): Box[...] nested {nesting} deep in the alias body, the parser's maximum; \
         limit {DEFAULT_LIMIT} (default); STACK_BYTES_PER_LEVEL {STACK_BYTES_PER_LEVEL}; reservation {} bytes",
        reservation(DEFAULT_LIMIT)
    );
    println!("case             depth  levels  resolve_ms     stack_B  stack_B/level  reserved/used  diagnostics");
    for (case, depth) in [("at the limit", DEFAULT_LIMIT - 1), ("one level past", DEFAULT_LIMIT)] {
        let outcome = resolve(&parser, &nested_chain(nesting, depth), DEFAULT_LIMIT).expect("resolves");
        let resolve_ms = outcome.timings.resolution.as_secs_f64() * 1e3;
        let levels = outcome.deepest.max(1);
        let per_level = outcome.stack_bytes / levels;
        let codes: Vec<&str> = outcome.diagnostics.iter().map(|d| d.code).collect();
        println!(
            "{case:15} {depth:6}  {levels:6}  {resolve_ms:10.1}  {:10}  {per_level:13}  {:12.2}x  {codes:?}",
            outcome.stack_bytes,
            STACK_BYTES_PER_LEVEL as f64 / per_level as f64
        );
    }
}
