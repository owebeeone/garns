//! Turns the oracle's capture output into classified case files (plan §3.2, §3.4).
//!
//! `classify_captured <staging dir> <case dir> <exclusion list>`, with
//! `GARNS_ORACLE_REPLAY` naming the oracle's replay binary and `GARNS_JOBS` (optional)
//! the number of worker threads.
//! - Every `.json` file in the staging directory is one captured session. An
//!   incomplete session is an error.
//! - A session of a test named in the exclusion list (lines `<file> <test>`, `#` starts
//!   a comment) is dropped: growth tests are ported as generators instead (§3.7).
//! - Every other case is replayed in the three orders, cold and warm; `classify` sets
//!   its order class, and it is written to `<case dir>/<file stem>/<test>__<n>.json`.
//!
//! Prints the orders that disagree for each order-dependent case, then one row per
//! source test file: tests with cases, cases written, tests and sessions excluded.

use garns_cases::order::{ORDERS, Order, check, classify};
use garns_cases::{OrderClass, Provenance, json};
use garns_conformance::Engine;
use garns_conformance::oracle::Replay;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Outcome {
    file: String,
    name: String,
    /// `None` when excluded.
    class: Option<OrderClass>,
    disagree: Vec<String>,
    path: PathBuf,
}

fn classify_one(path: &Path, out: &Path, excluded: &BTreeSet<(String, String)>) -> Result<Outcome, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut case = json::parse_case(&text)?;
    let Provenance::Test { file, name, session } = case.provenance.clone() else {
        return Err("not a captured case".to_owned());
    };
    if !case.complete {
        return Err("incomplete session".to_owned());
    }
    let mut outcome = Outcome { file, name, class: None, disagree: Vec::new(), path: path.to_owned() };
    if excluded.contains(&(outcome.file.clone(), outcome.name.clone())) {
        return Ok(outcome);
    }
    let mut oracle = Replay::oracle().ok_or("GARNS_ORACLE_REPLAY is not set")?;
    let runs: Vec<_> = ORDERS.iter().map(|&order| oracle.run(&case, order)).collect::<Result<_, _>>()?;
    let runs: [_; 3] = runs.try_into().map_err(|_| "three runs")?;
    let expected = case.expected();
    case.order = classify(&expected, &runs);
    for (&order, run) in ORDERS.iter().zip(&runs) {
        let cold = check(&expected, order, run, false).is_empty();
        let warm = check(&expected, order, run, true).is_empty();
        let label = |pass: &str| format!("{}:{pass}", name_of(order));
        if !cold {
            outcome.disagree.push(label("cold"));
        } else if !warm {
            outcome.disagree.push(label("warm"));
        }
    }
    let stem = Path::new(&outcome.file).file_stem().ok_or("no file stem")?;
    let dir = out.join(stem);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join(format!("{}__{session}.json", outcome.name));
    std::fs::write(&target, json::case_to_json(&case).to_string()).map_err(|e| e.to_string())?;
    outcome.class = Some(case.order);
    Ok(outcome)
}

fn name_of(order: Order) -> &'static str {
    match order {
        Order::Recorded => "recorded",
        Order::Reverse => "reverse",
        Order::OneSessionPerQuery => "one_session_per_query",
    }
}

fn exclusions(path: &Path) -> Result<BTreeSet<(String, String)>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let lines = text.lines().map(|l| l.split('#').next().unwrap_or("").trim()).filter(|l| !l.is_empty());
    lines
        .map(|l| match l.split_whitespace().collect::<Vec<_>>()[..] {
            [file, test] => Ok((file.to_owned(), test.to_owned())),
            _ => Err(format!("bad exclusion line: {l}")),
        })
        .collect()
}

fn main() -> Result<(), String> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let [staging, out, list] = &args[..] else {
        return Err("usage: classify_captured <staging dir> <case dir> <exclusion list>".to_owned());
    };
    let excluded = exclusions(list)?;
    let mut paths: Vec<PathBuf> = std::fs::read_dir(staging)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort();
    let jobs = std::env::var("GARNS_JOBS").ok().and_then(|j| j.parse().ok());
    let jobs = jobs.unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()));
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            scope.spawn(|| {
                while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let outcome = classify_one(path, out, &excluded).map_err(|e| format!("{}: {e}", path.display()));
                    results.lock().unwrap_or_else(|e| e.into_inner()).push(outcome);
                }
            });
        }
    });
    report(results.into_inner().unwrap_or_else(|e| e.into_inner()))
}

fn report(results: Vec<Result<Outcome, String>>) -> Result<(), String> {
    let (outcomes, errors): (Vec<_>, Vec<_>) = results.into_iter().partition(Result::is_ok);
    let mut outcomes: Vec<Outcome> = outcomes.into_iter().flatten().collect();
    outcomes.sort_by(|a, b| a.path.cmp(&b.path));
    // file -> (tests with cases, cases, excluded tests, excluded sessions)
    let mut files: BTreeMap<&str, (BTreeSet<&str>, usize, BTreeSet<&str>, usize)> = BTreeMap::new();
    for o in &outcomes {
        let row = files.entry(&o.file).or_default();
        if o.class.is_some() {
            row.0.insert(&o.name);
            row.1 += 1;
        } else {
            row.2.insert(&o.name);
            row.3 += 1;
        }
        if o.class == Some(OrderClass::OracleOrderDependent) {
            println!("order-dependent\t{}\t{}", o.path.display(), o.disagree.join(","));
        }
    }
    for (file, (tests, cases, xtests, xcases)) in &files {
        println!("file\t{file}\t{}\t{cases}\t{}\t{xcases}", tests.len(), xtests.len());
    }
    let count = |class| outcomes.iter().filter(|o| o.class == Some(class)).count();
    let (independent, dependent) = (count(OrderClass::Independent), count(OrderClass::OracleOrderDependent));
    let excluded = outcomes.iter().filter(|o| o.class.is_none()).count();
    println!("total\tindependent {independent}\torder-dependent {dependent}\texcluded {excluded}\terrors {}", errors.len());
    for error in errors.iter().filter_map(|e| e.as_ref().err()) {
        eprintln!("error: {error}");
    }
    if errors.is_empty() { Ok(()) } else { Err(format!("{} errors", errors.len())) }
}
