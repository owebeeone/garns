//! Growth generators and the growth bound (plan §3.7).
//!
//! A generator is a growth test's program ported as a function of its size: at `n`
//! and at `4n` it builds one case (one document, `/p/main.garns`, and a script of
//! alias queries in `module Test`) whose stated outcomes are the source test's
//! assertions. The data file `cases/growth-generators.txt` names each generator's
//! source test and the two captured sessions it reproduces, and lists the growth
//! tests that are dropped, with the reason.
//!
//! The bound reads only the metrics an engine reports through `Metered`, which the
//! new engine's adapter implements over `Db::metrics()`. Metric names are
//! `<group>.<field>`; two carry their source bounds: `pack.node_visits` (8x,
//! `packs.rs:950-953`) and `work.ordering_pairs` (quadratic by definition,
//! `templates.rs:597`, so the square of the linear bound).

mod g6au;
mod members;
mod scheduler;
mod sources;

use crate::Engine;
use crate::authoring::site;
use garns_cases::compare::{Mismatch, Mode, compare};
use garns_cases::order::{Order, Passes, check as check_run};
use garns_cases::{Case, CaseStatus, Observed, OrderClass, Provenance, Rendered, SessionParams, Step};
use std::collections::{BTreeMap, BTreeSet};

/// One program and its queries, `(alias, stated outcome)`, in script order.
pub struct Program {
    pub text: String,
    pub queries: Vec<(String, String)>,
}

impl Program {
    fn new(text: impl Into<String>) -> Program {
        Program { text: text.into(), queries: Vec::new() }
    }

    fn q(mut self, alias: &str, stated: impl ToString) -> Program {
        self.queries.push((alias.to_owned(), stated.to_string()));
        self
    }

    fn all(mut self, aliases: impl IntoIterator<Item = String>, stated: &str) -> Program {
        self.queries.extend(aliases.into_iter().map(|alias| (alias, stated.to_owned())));
        self
    }
}

/// `item(i)` for every `i` of `range`, joined by `sep`.
fn seq(range: impl Iterator<Item = usize>, item: impl Fn(usize) -> String, sep: &str) -> String {
    range.map(item).collect::<Vec<_>>().join(sep)
}

/// `prefix0` to `prefix{n-1}`, or the reverse.
fn names(prefix: &str, n: usize, reverse: bool) -> Vec<String> {
    let mut out: Vec<String> = (0..n).map(|i| format!("{prefix}{i}")).collect();
    if reverse {
        out.reverse();
    }
    out
}

pub struct Generator {
    pub name: String,
    /// The small size; the large size is `4n`.
    pub n: usize,
    pub max_depth: u64,
    build: Box<dyn Fn(usize) -> Program + Send + Sync>,
}

fn add(out: &mut Vec<Generator>, name: &str, n: usize, max_depth: u64, build: impl Fn(usize) -> Program + Send + Sync + 'static) {
    out.push(Generator { name: name.to_owned(), n, max_depth, build: Box::new(build) });
}

/// Every generator, in the order of the data file.
pub fn generators() -> Vec<Generator> {
    let mut out = Vec::new();
    scheduler::add_all(&mut out);
    g6au::add_all(&mut out);
    members::add_all(&mut out);
    sources::add_all(&mut out);
    out
}

/// A generator's source test and the captured sessions of its two sizes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub file: String,
    pub test: String,
    pub sessions: [u32; 2],
}

/// The data file: generator lines `<name> <file> <test> <session at n> <session at 4n>`
/// and drop lines `drop <file> <test> <reason>`; `#` starts a comment line.
pub fn parse_sources(text: &str) -> Result<(BTreeMap<String, Source>, Vec<(String, String, String)>), String> {
    let (mut sources, mut dropped) = (BTreeMap::new(), Vec::new());
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let words: Vec<&str> = line.split_whitespace().collect();
        let bad = || format!("bad line: {line}");
        if words[0] == "drop" && words.len() > 3 {
            dropped.push((words[1].to_owned(), words[2].to_owned(), words[3..].join(" ")));
            continue;
        }
        let [name, file, test, a, b] = words[..] else { return Err(bad()) };
        let sessions = [a.parse().map_err(|_| bad())?, b.parse().map_err(|_| bad())?];
        let source = Source { file: file.to_owned(), test: test.to_owned(), sessions };
        if sources.insert(name.to_owned(), source).is_some() {
            return Err(format!("generator `{name}` listed twice"));
        }
    }
    Ok((sources, dropped))
}

impl Generator {
    /// The case at `n` (`large` false) or `4n`, with provenance from `source`.
    pub fn case(&self, source: &Source, large: bool) -> Result<Case, String> {
        let program = (self.build)(if large { 4 * self.n } else { self.n });
        let mut script = Vec::new();
        for (alias, stated) in &program.queries {
            let expected = Observed { result: Rendered::Stated(stated.clone()), class: 0, equivalent_to: Vec::new(), dependent: false };
            script.push(Step::Query { query: site(&program.text, alias)?, environment: None, expected });
        }
        let session = source.sessions[usize::from(large)];
        Ok(Case {
            documents: vec![("/p/main.garns".to_owned(), program.text)],
            session: SessionParams { max_depth: self.max_depth, verify_deferred_composition: false },
            script,
            order: OrderClass::Unclassified,
            provenance: Provenance::Test { file: source.file.clone(), name: source.test.clone(), session },
            rule: None,
            status: CaseStatus::Captured,
            complete: true,
        })
    }
}

/// A generated case's mismatches in recorded order, cold: the order its metrics are
/// defined by.
pub fn outcome(engine: &mut dyn Engine, case: &Case) -> Result<Vec<Mismatch>, String> {
    let cold = Passes::default().with(Order::Recorded, false);
    Ok(check_run(&case.expected(), Order::Recorded, &engine.run(case, Order::Recorded)?, cold))
}

pub type Metrics = BTreeMap<String, u64>;

/// An engine that reports its work: `measure` runs the script once, in recorded order,
/// in one session, and returns the observations and the session's metrics.
pub trait Metered {
    fn measure(&mut self, case: &Case) -> Result<(Vec<Observed>, Metrics), String>;
}

/// The allowed growth from `n` to `4n`, as a fraction of `max(a, 1)`.
pub fn limit(metric: &str) -> (u64, u64) {
    match metric {
        "pack.node_visits" => (8, 1),
        "work.ordering_pairs" => (81, 4),
        _ => (9, 2),
    }
}

/// Every metric over its limit, as `name: a -> b`. A metric absent at one size is 0.
pub fn excess(small: &Metrics, large: &Metrics) -> Vec<String> {
    let names: BTreeSet<&String> = small.keys().chain(large.keys()).collect();
    let mut out = Vec::new();
    for name in names {
        let (a, b) = (small.get(name).copied().unwrap_or(0), large.get(name).copied().unwrap_or(0));
        let (num, den) = limit(name);
        if b * den > a.max(1) * num {
            out.push(format!("{name}: {a} -> {b}"));
        }
    }
    out
}

/// The growth row of one generator: both sizes must give their stated outcomes, and
/// only then is the bound applied.
pub fn check(engine: &mut dyn Metered, cases: &[Case; 2]) -> Vec<String> {
    let mut metrics = Vec::new();
    let mut out = Vec::new();
    for (case, size) in cases.iter().zip(["n", "4n"]) {
        match engine.measure(case) {
            Err(error) => out.push(format!("{size}: {error}")),
            Ok((observed, m)) => {
                let wrong = compare(&case.expected(), &observed, Mode::Full);
                out.extend(wrong.iter().map(|w| format!("{size}: outcome {w:?}")));
                metrics.push(m);
            }
        }
    }
    if out.is_empty() {
        out.extend(excess(&metrics[0], &metrics[1]));
    }
    out
}
