//! Gate 0 measurements (Rust resolver plan, Phase 1): time and stack per level, and work
//! counters, for the prototype's two program shapes at increasing depth.
//!
//!     cargo run --release -p garns_resolver --example gate0

use std::time::Instant;

use garns_resolver::prototype::{resolve, Outcome};
use garns_syntax::Parser;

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
            let parse_start = Instant::now();
            assert!(parser.parse(&source).is_ok(), "parses");
            let parse_ms = parse_start.elapsed().as_secs_f64() * 1e3;
            let start = Instant::now();
            let outcome = resolve(&parser, &source, 65_536 + 8).expect("resolves");
            let total_ms = start.elapsed().as_secs_f64() * 1e3;
            let resolve_ms = (total_ms - parse_ms).max(0.0);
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
}
