//! Parsing stays linear in the length of flat lists (Rust resolver plan R1, R2).
//!
//! Reductions used to rescan a node's whole child vector to find its depth, so a flat
//! comma list of n elements cost O(n^2). Wall-clock backstop: 4x the length may take at
//! most 8x the time (quadratic growth would be about 16x).

use std::time::Instant;

use garns_syntax::Parser;

fn source(length: usize) -> String {
    format!("module U {{ alias A = F[{}]; }}", vec!["Integer"; length].join(", "))
}

fn best_of_three(parser: &Parser, text: &str) -> f64 {
    (0..3)
        .map(|_| {
            let start = Instant::now();
            assert!(parser.parse(text).is_ok());
            start.elapsed().as_secs_f64()
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn flat_argument_lists_parse_in_linear_time() {
    let parser = Parser::embedded().expect("embedded parser table");
    let small = best_of_three(&parser, &source(8_192));
    let large = best_of_three(&parser, &source(32_768));
    let ratio = large / small;
    assert!(ratio < 8.0, "4x the length took {ratio:.1}x the time ({small:.4}s -> {large:.4}s)");
}
