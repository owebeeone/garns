//! The fake engine behind the replay protocol, so tests can exercise the subprocess
//! adapter that serves the oracle.

use garns_cases::json;
use garns_conformance::Engine;
use garns_conformance::fake::Fake;
use std::io::Read;

fn main() {
    let mut input = String::new();
    let response = std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())
        .and_then(|_| serde_json::from_str(&input).map_err(|e| e.to_string()))
        .and_then(|request| json::request_from_json(&request))
        .and_then(|(case, order)| Fake.run(&case, order));
    println!("{}", json::response_to_json(&response));
}
