//! Parsing stays linear in the length of flat lists (Rust resolver plan R1, R2).
//!
//! Reductions used to rescan a node's whole child vector to find its depth, so a flat
//! comma list of n elements cost O(n^2). For 4x the length, R2 lets the work counter
//! `Stats::children_visited` grow at most 4.5x (the primary check, deterministic; the
//! rescan made it about 16x) and the wall clock at most 6x (a coarse backstop).

use std::time::Instant;

use garns_syntax::Parser;

/// Timed parses per length. The lengths alternate, so load on the machine slows both
/// alike, and each keeps its best time.
const ROUNDS: usize = 5;

fn source(length: usize) -> String {
    format!("module U {{ alias A = F[{}]; }}", vec!["Integer"; length].join(", "))
}

#[test]
fn flat_argument_lists_parse_in_linear_time() {
    let parser = Parser::embedded().expect("embedded parser table");
    let texts = [source(8_192), source(32_768)];
    let mut visited = [0usize; 2];
    let mut best = [f64::INFINITY; 2];
    for _ in 0..ROUNDS {
        for (index, text) in texts.iter().enumerate() {
            let start = Instant::now();
            let Ok((tree, stats)) = parser.parse(text) else {
                panic!("the flat list parses");
            };
            drop(tree);
            best[index] = best[index].min(start.elapsed().as_secs_f64());
            visited[index] = stats.children_visited;
        }
    }
    let [small_visits, large_visits] = visited;
    let [small_time, large_time] = best;
    let visits = large_visits as f64 / small_visits as f64;
    let time = large_time / small_time;
    println!(
        "children visited {small_visits} -> {large_visits} ({visits:.3}x); \
         best of {ROUNDS} {small_time:.4}s -> {large_time:.4}s ({time:.2}x)"
    );
    assert!(
        visits <= 4.5,
        "4x the length visited {visits:.2}x the children ({small_visits} -> {large_visits})"
    );
    assert!(
        time <= 6.0,
        "4x the length took {time:.1}x the time ({small_time:.4}s -> {large_time:.4}s)"
    );
}
