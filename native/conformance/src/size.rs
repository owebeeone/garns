//! The size report (plan §3.9): physical `.rs` lines per crate against the §2.2
//! targets, and lines added per step against the §4 figures. A report, not a limit.

use std::path::Path;
use std::process::Command;

/// (crate directory under `native/`, §2.2 target). Absent crates print as absent.
const CRATES: [(&str, u64); 5] =
    [("decl", 3224), ("kernel", 7000), ("engine", 12000), ("cases", 800), ("conformance", 2000)];

/// (step id, §4 figure). Steps with no figure in the plan print as "none".
const STEPS: [(&str, u64); 6] = [("0.2", 450), ("0.2b", 300), ("0.3", 150), ("0.4", 300), ("0.5", 350), ("0.7", 450)];

/// Every `.rs` file under `dir`, skipping build output.
pub fn rust_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                found.extend(rust_files(&path));
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
    found.sort();
    found
}

fn line_count(path: &Path) -> u64 {
    std::fs::read_to_string(path).map(|t| t.lines().count() as u64).unwrap_or(0)
}

fn percent(lines: u64, target: u64) -> String {
    format!("{:+}%", (lines as i64 - target as i64) * 100 / target as i64)
}

/// Lines added to `.rs` files by each commit whose subject starts `Phase 0 step <id>`,
/// read from git; an empty list when git cannot answer.
fn step_lines(native: &Path) -> Vec<(String, u64)> {
    let out = Command::new("git")
        .args(["log", "--reverse", "--format=@%s", "--numstat", "--", "cases", "conformance", "oracle"])
        .current_dir(native)
        .output();
    let Ok(out) = out else {
        return Vec::new();
    };
    let mut steps: Vec<(String, u64)> = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if let Some(subject) = line.strip_prefix('@') {
            let id = subject.strip_prefix("Phase 0 step ").and_then(|s| s.split([':', ' ']).next());
            steps.push((id.unwrap_or("").to_owned(), 0));
        } else if let (Some((added, _)), Some(last)) = (line.split_once('\t'), steps.last_mut()) {
            if line.ends_with(".rs") {
                last.1 += added.parse::<u64>().unwrap_or(0);
            }
        }
    }
    steps
}

/// The report as text. `native` is the workspace directory (`garns/native`).
pub fn size_report(native: &Path) -> String {
    let mut text = String::from("crate        lines  target  over\n");
    for (name, target) in CRATES {
        let dir = native.join(name);
        if !dir.is_dir() {
            text.push_str(&format!("{name:<12} absent {target:>7}\n"));
            continue;
        }
        let lines: u64 = rust_files(&dir).iter().map(|p| line_count(p)).sum();
        text.push_str(&format!("{name:<12} {lines:>5} {target:>7}  {}\n", percent(lines, target)));
    }
    text.push_str("\nstep   lines  figure  over   (lines added to .rs files, from git)\n");
    let measured = step_lines(native);
    for (id, figure) in STEPS {
        let lines: u64 = measured.iter().filter(|(s, _)| s == id).map(|(_, n)| n).sum();
        let note = if measured.iter().any(|(s, _)| s == id) { percent(lines, figure) } else { "not committed".into() };
        text.push_str(&format!("{id:<6} {lines:>5} {figure:>7}  {note}\n"));
    }
    text
}
