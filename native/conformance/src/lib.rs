//! The conformance runner (plan §3.2, §3.5): the engine adapter, the order-mode
//! driver, the case-file loader, the oracle adapter (`oracle`), the classification of
//! captured sessions (`classify`), authoritative-case authoring (`authoring`), the
//! differential ledger and freeze records (`ledger`), the growth generators and bound
//! (`growth`) and the size report (`size`). `fake` is an in-process engine for testing
//! the runner itself.

pub mod authoring;
pub mod classify;
pub mod fake;
pub mod growth;
pub mod ledger;
pub mod oracle;
pub mod size;

use garns_cases::compare::Mismatch;
use garns_cases::order::{ORDERS, Order, Passes, Run, check};
use garns_cases::{Case, OrderClass, json};
use std::path::{Path, PathBuf};

/// An engine under test. `run` replays one case's script in `order`, each session
/// cold then warm, and returns the observations in script order
/// (`garns_cases::order::replay` implements this over a session-level engine).
pub trait Engine {
    fn run(&mut self, case: &Case, order: Order) -> Result<Run, String>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    Unclassified,
    Incomplete,
    Engine { order: Order, error: String },
    Mismatch { order: Order, mismatches: Vec<Mismatch> },
}

/// Checks a case against its recorded outcome: an `Independent` case in all three
/// orders, cold and warm; an `OracleOrderDependent` case on every (order, pass) pair
/// that agreed when it was classified, and always in recorded order, cold.
pub fn check_case(engine: &mut dyn Engine, case: &Case) -> Vec<Failure> {
    if !case.complete {
        return vec![Failure::Incomplete];
    }
    let passes = match case.order {
        OrderClass::Independent => Passes::ALL,
        OrderClass::OracleOrderDependent { agreeing } => agreeing.with(Order::Recorded, false),
        OrderClass::Unclassified => return vec![Failure::Unclassified],
    };
    let expected = case.expected();
    let mut failures = Vec::new();
    for order in ORDERS.into_iter().filter(|&order| passes.contains(order, false) || passes.contains(order, true)) {
        match engine.run(case, order) {
            Err(error) => failures.push(Failure::Engine { order, error }),
            Ok(run) => {
                let mismatches = check(&expected, order, &run, passes);
                if !mismatches.is_empty() {
                    failures.push(Failure::Mismatch { order, mismatches });
                }
            }
        }
    }
    failures
}

/// `check_case` over `cases` on one thread per core, each with its own engine from
/// `engine`; the failures in case order.
pub fn check_parallel<C, E: Engine + Send>(cases: &[(C, Case)], engine: impl Fn() -> E + Sync) -> Vec<Vec<Failure>>
where
    C: Sync,
{
    parallel(cases, engine, |engine, case| check_case(engine, case))
}

/// `f` over `cases` on one thread per core, each with its own engine from `engine`;
/// the results in case order.
pub fn parallel<C, E: Send, T: Send>(cases: &[(C, Case)], engine: impl Fn() -> E + Sync, f: impl Fn(&mut E, &Case) -> T + Sync) -> Vec<T>
where
    C: Sync,
{
    let jobs = std::thread::available_parallelism().map_or(4, |n| n.get());
    let f = &f;
    std::thread::scope(|scope| {
        let workers: Vec<_> = cases
            .chunks(cases.len().div_ceil(jobs).max(1))
            .map(|chunk| {
                let mut engine = engine();
                scope.spawn(move || chunk.iter().map(|(_, c)| f(&mut engine, c)).collect::<Vec<_>>())
            })
            .collect();
        workers.into_iter().flat_map(|w| w.join().unwrap()).collect()
    })
}

/// Every `.json` case file under `dir`, recursively, sorted by path.
pub fn load_dir(dir: &Path) -> Result<Vec<(PathBuf, Case)>, String> {
    let mut paths = Vec::new();
    collect(dir, &mut paths).map_err(|e| format!("{}: {e}", dir.display()))?;
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let case = json::parse_case(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok((path, case))
        })
        .collect()
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "json") {
            out.push(path);
        }
    }
    Ok(())
}
pub mod slice;
