//! The oracle adapter. Nothing in the main workspace depends on the oracle (§3.1), so
//! the oracle runs as a subprocess: its replay binary, built from `native/oracle`, is
//! named by `GARNS_ORACLE_REPLAY` and speaks the protocol of `garns_cases::json`.

use crate::Engine;
use garns_cases::order::{Order, Run};
use garns_cases::{Case, json};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub const ORACLE_REPLAY: &str = "GARNS_ORACLE_REPLAY";
/// Set to `1`, every check that needs the oracle fails instead of skipping.
pub const REQUIRE_ORACLE: &str = "GARNS_REQUIRE_ORACLE";

/// The values of `vars`, for a check that needs the oracle. When one is unset the check
/// is skipped with a printed notice, or fails under `GARNS_REQUIRE_ORACLE=1`.
pub fn oracle_inputs<const N: usize>(check: &str, vars: [&str; N]) -> Option<[std::ffi::OsString; N]> {
    let values = vars.map(std::env::var_os);
    let missing: Vec<&str> = vars.iter().zip(&values).filter(|(_, v)| v.is_none()).map(|(n, _)| *n).collect();
    if missing.is_empty() {
        return Some(values.map(Option::unwrap_or_default));
    }
    let required = std::env::var_os(REQUIRE_ORACLE).is_some_and(|v| v == "1");
    let verb = if missing.len() > 1 { "are" } else { "is" };
    assert!(!required, "{check}: {REQUIRE_ORACLE}=1, but {} {verb} not set", missing.join(" and "));
    println!("skipped {check}: set {} to run it", missing.join(" and "));
    None
}

/// An engine served by a replay process, one process per request.
pub struct Replay {
    pub binary: PathBuf,
}

impl Replay {
    /// The oracle's replay binary, when `GARNS_ORACLE_REPLAY` is set.
    pub fn oracle() -> Option<Replay> {
        std::env::var_os(ORACLE_REPLAY).map(|binary| Replay { binary: binary.into() })
    }
}

impl Engine for Replay {
    fn run(&mut self, case: &Case, order: Order) -> Result<Run, String> {
        let failed = |e: std::io::Error| format!("{}: {e}", self.binary.display());
        let mut child = Command::new(&self.binary)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(failed)?;
        let request = json::request_to_json(case, order).to_string();
        let mut stdin = child.stdin.take().ok_or("no stdin")?;
        stdin.write_all(request.as_bytes()).map_err(failed)?;
        drop(stdin);
        let output = child.wait_with_output().map_err(failed)?;
        if !output.status.success() {
            return Err(format!("replay exited with {}: {}", output.status, String::from_utf8_lossy(&output.stderr)));
        }
        let response = serde_json::from_slice(&output.stdout).map_err(|e| format!("replay response: {e}"))?;
        json::response_from_json(&response)
    }
}
