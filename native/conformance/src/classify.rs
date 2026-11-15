//! Classification of one captured session (plan §3.2, §3.4), used by `classify_captured`.
//!
//! A replay fault (`garns_cases::compare::replay_fault`) means the replay could not run
//! a step in some order, which says nothing about the oracle. Each one is listed, and a
//! case with replay faults is classified only when a disposition names the case and the
//! fault's code, with a reason. Dispositions are lines `<file> <test> <session> <code>
//! <reason>`; `#` starts a comment.

use crate::Engine;
use garns_cases::compare::{replay_fault, undisposed};
use garns_cases::order::{ORDERS, Order, Run, agreement, classify};
use garns_cases::{Case, OrderClass, Provenance};
use std::collections::BTreeMap;

/// `(file, test, session)` to `(code, reason)`.
pub type Dispositions = BTreeMap<(String, String, u32), (String, String)>;

pub fn dispositions(text: &str) -> Result<Dispositions, String> {
    let mut out = Dispositions::new();
    for line in text.lines().map(|l| l.split('#').next().unwrap_or("").trim()).filter(|l| !l.is_empty()) {
        let bad = || format!("bad disposition line: {line}");
        let mut words = line.splitn(5, char::is_whitespace);
        let (Some(file), Some(test), Some(session), Some(code), Some(reason)) =
            (words.next(), words.next(), words.next(), words.next(), words.next().map(str::trim))
        else {
            return Err(bad());
        };
        let session = session.parse().map_err(|_| bad())?;
        if reason.is_empty() || out.insert((file.to_owned(), test.to_owned(), session), (code.to_owned(), reason.to_owned())).is_some() {
            return Err(bad());
        }
    }
    Ok(out)
}

/// A replay fault: order, pass (`true` warm), observation position and code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub order: Order,
    pub warm: bool,
    pub position: usize,
    pub code: String,
}

pub fn faults(runs: &[Run; 3]) -> Vec<Fault> {
    let mut out = Vec::new();
    for (&order, run) in ORDERS.iter().zip(runs) {
        for (warm, pass) in [(false, &run.cold), (true, &run.warm)] {
            for (position, observed) in pass.iter().enumerate() {
                if let Some(code) = replay_fault(observed) {
                    out.push(Fault { order, warm, position, code: code.to_owned() });
                }
            }
        }
    }
    out
}

/// Replays `case` in the three orders and returns its order class and replay faults.
/// Fails when recorded order, cold, does not reproduce the recorded outcome, or when a
/// replay fault has no disposition naming the case and its code.
pub fn classify_case(engine: &mut dyn Engine, case: &Case, dispositions: &Dispositions) -> Result<(OrderClass, Vec<Fault>), String> {
    let runs: Vec<Run> = ORDERS.iter().map(|&order| engine.run(case, order)).collect::<Result<_, _>>()?;
    let runs: [Run; 3] = runs.try_into().map_err(|_| "three runs")?;
    let expected = case.expected();
    if !agreement(&expected, &runs).contains(Order::Recorded, false) {
        return Err("recorded order, cold, does not reproduce the capture".to_owned());
    }
    let faults = faults(&runs);
    let Provenance::Test { file, name, session } = &case.provenance else {
        return Err("not a captured case".to_owned());
    };
    let disposed = dispositions.get(&(file.clone(), name.clone(), *session)).map(|(code, _)| code.as_str());
    if let Some(code) = undisposed(faults.iter().map(|f| f.code.as_str()), disposed) {
        return Err(format!("replay fault {code} has no disposition for this case ({} faults)", faults.len()));
    }
    Ok((classify(&expected, &runs), faults))
}
