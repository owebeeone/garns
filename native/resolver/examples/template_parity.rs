//! Native phase-scoped query replay; no installed wheel is required.
use std::io::{self, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: template_parity BATCH.json")?;
    let batch = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    for row in garns_resolver::templates::replay_plain(&batch)? {
        serde_json::to_writer(&mut out, &row)?;
        writeln!(out)?;
    }
    out.flush()?;
    Ok(())
}
