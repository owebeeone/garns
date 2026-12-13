//! Replay `tools/core_parity.py capture` against this checkout's Rust library,
//! without installing a wheel or changing any shared executable.
use garns_resolver::declarations::core_dump;
use garns_syntax::Parser;
use serde_json::{Value, json};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: core_parity PROGRAMS.json")?;
    let programs: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let parser = Parser::embedded()?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    for (index, program) in programs["programs"]
        .as_array()
        .ok_or("missing programs")?
        .iter()
        .enumerate()
    {
        let mut files = Vec::new();
        for file in program["files"].as_array().ok_or("missing files")? {
            // The Python facade resolves document paths before constructing Core.
            let path = std::path::absolute(file["path"].as_str().ok_or("missing path")?)?;
            files.push((
                path.to_string_lossy().into_owned(),
                file["source"].as_str().ok_or("missing source")?.to_owned(),
            ));
        }
        let dump = core_dump(&parser, &files)?;
        serde_json::to_writer(&mut out, &json!({"index": index, "dump": dump}))?;
        writeln!(out)?;
    }
    out.flush()?;
    Ok(())
}
