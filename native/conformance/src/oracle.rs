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
