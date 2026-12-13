//! The oracle's replay binary (redesign plan §3.1, permitted edit 6): one request of
//! the `garns_cases::json` protocol on stdin, its response on stdout.

use std::io::Read;

fn main() {
    let mut input = String::new();
    let response = match std::io::stdin().read_to_string(&mut input) {
        Ok(_) => garns_resolver::templates::capture::replay::serve(&input),
        Err(error) => garns_cases::json::response_to_json(&Err(error.to_string())).to_string(),
    };
    println!("{response}");
}
