//! Execution orders and the order-class rule (plan §3.2).
//!
//! A script splits into units: each `Query` starts one, each `Apply` joins its
//! receiver's unit, and each `SetParam` is a unit of its own.
//! - `Recorded`: one session, every step in script order.
//! - `Reverse`: one session; the `SetParam` steps before the first query stay first,
//!   then the other units run in reverse order, each unit's steps in script order.
//! - `OneSessionPerQuery`: one session per query unit, preceded by every `SetParam`
//!   recorded before the unit's first step.
//!
//! Every session runs its steps twice: the first pass is cold, the second warm.

use crate::compare::{Mismatch, Mode, compare};
use crate::{Case, Observed, OrderClass, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Recorded,
    Reverse,
    OneSessionPerQuery,
}

pub const ORDERS: [Order; 3] = [Order::Recorded, Order::Reverse, Order::OneSessionPerQuery];

/// Observations of one replay, one per `Query` or `Apply` step, in script order
/// whatever order they ran in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub cold: Vec<Observed>,
    pub warm: Vec<Observed>,
}

fn units(script: &[Step]) -> Vec<Vec<usize>> {
    let mut unit_of = vec![0; script.len()];
    let mut units: Vec<Vec<usize>> = Vec::new();
    for (i, step) in script.iter().enumerate() {
        let unit = match step {
            Step::Apply { receiver, .. } if *receiver < i => unit_of[*receiver],
            _ => {
                units.push(Vec::new());
                units.len() - 1
            }
        };
        unit_of[i] = unit;
        units[unit].push(i);
    }
    units
}

fn is_param(script: &[Step], unit: &[usize]) -> bool {
    matches!(script[unit[0]], Step::SetParam(_))
}

/// The sessions to run, each a list of script positions in execution order.
pub fn schedule(script: &[Step], order: Order) -> Vec<Vec<usize>> {
    let units = units(script);
    match order {
        Order::Recorded => vec![(0..script.len()).collect()],
        Order::Reverse => {
            let prefix = units.iter().take_while(|u| is_param(script, u)).count();
            let rest = units[prefix..].iter().rev();
            vec![units[..prefix].iter().chain(rest).flatten().copied().collect()]
        }
        Order::OneSessionPerQuery => {
            let params: Vec<usize> = units.iter().filter(|u| is_param(script, u)).map(|u| u[0]).collect();
            let queries = units.iter().filter(|u| !is_param(script, u));
            queries
                .map(|u| params.iter().filter(|&&p| p < u[0]).chain(u).copied().collect())
                .collect()
        }
    }
}

/// Runs `case` in `order` through an engine given as `open` (a fresh session) and
/// `step` (run one script position, returning its observation for `Query`/`Apply`).
pub fn replay<S, E>(
    case: &Case,
    order: Order,
    mut open: impl FnMut() -> Result<S, E>,
    mut step: impl FnMut(&mut S, usize) -> Result<Option<Observed>, E>,
) -> Result<Run, E> {
    let mut index = vec![usize::MAX; case.script.len()];
    let mut count = 0;
    for (position, step) in case.script.iter().enumerate() {
        if step.expected().is_some() {
            index[position] = count;
            count += 1;
        }
    }
    let mut passes = [vec![None; count], vec![None; count]];
    for session in schedule(&case.script, order) {
        let mut s = open()?;
        for pass in &mut passes {
            for &position in &session {
                if let Some(observed) = step(&mut s, position)? {
                    pass[index[position]] = Some(observed);
                }
            }
        }
    }
    let [cold, warm] = passes.map(|pass| pass.into_iter().flatten().collect());
    Ok(Run { cold, warm })
}

/// Mismatches of `run` against the recorded observations: cold always, warm when
/// `warm` is set. One-session-per-query runs compare `result` and `dependent` only.
pub fn check(expected: &[Observed], order: Order, run: &Run, warm: bool) -> Vec<Mismatch> {
    let mode = if order == Order::OneSessionPerQuery { Mode::ResultOnly } else { Mode::Full };
    let mut out = compare(expected, &run.cold, mode);
    if warm {
        out.extend(compare(expected, &run.warm, mode));
    }
    out
}

/// `Independent` iff the runs in all three orders, cold and warm, agree with the
/// recorded observations. `runs` holds one run per order, in `ORDERS` order.
pub fn classify(expected: &[Observed], runs: &[Run; 3]) -> OrderClass {
    let agree = ORDERS.iter().zip(runs).all(|(&order, run)| check(expected, order, run, true).is_empty());
    if agree { OrderClass::Independent } else { OrderClass::OracleOrderDependent }
}
