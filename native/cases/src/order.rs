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

/// A set of (order, pass) pairs, a pass being cold (`false`) or warm (`true`): the
/// passes a case is checked on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passes(u8);

impl Passes {
    pub const ALL: Passes = Passes(0b11_1111);

    fn bit(order: Order, warm: bool) -> u8 {
        let index = ORDERS.iter().position(|&o| o == order).unwrap_or(0);
        1 << (2 * index + usize::from(warm))
    }

    pub fn with(self, order: Order, warm: bool) -> Passes {
        Passes(self.0 | Passes::bit(order, warm))
    }

    pub fn contains(self, order: Order, warm: bool) -> bool {
        self.0 & Passes::bit(order, warm) != 0
    }

    /// The pairs in `ORDERS` order, cold before warm.
    pub fn pairs(self) -> impl Iterator<Item = (Order, bool)> {
        ORDERS.into_iter().flat_map(|order| [(order, false), (order, true)]).filter(move |&(o, w)| self.contains(o, w))
    }
}

/// Mismatches of `run` against the recorded observations, on the passes of `order` in
/// `passes`. One-session-per-query runs compare `result` and `dependent` only.
pub fn check(expected: &[Observed], order: Order, run: &Run, passes: Passes) -> Vec<Mismatch> {
    let mode = if order == Order::OneSessionPerQuery { Mode::ResultOnly } else { Mode::Full };
    let mut out = Vec::new();
    for (warm, observed) in [(false, &run.cold), (true, &run.warm)] {
        if passes.contains(order, warm) {
            out.extend(compare(expected, observed, mode));
        }
    }
    out
}

/// The (order, pass) pairs whose observations agree with the recorded ones. `runs`
/// holds one run per order, in `ORDERS` order.
pub fn agreement(expected: &[Observed], runs: &[Run; 3]) -> Passes {
    let pairs = ORDERS.iter().zip(runs).flat_map(|(&order, run)| [(order, false, run), (order, true, run)]);
    pairs.fold(Passes::default(), |agreeing, (order, warm, run)| {
        let only = Passes::default().with(order, warm);
        if check(expected, order, run, only).is_empty() { agreeing.with(order, warm) } else { agreeing }
    })
}

/// `Independent` iff the runs in all three orders, cold and warm, agree with the
/// recorded observations; otherwise `OracleOrderDependent` with the pairs that agree.
pub fn classify(expected: &[Observed], runs: &[Run; 3]) -> OrderClass {
    match agreement(expected, runs) {
        Passes::ALL => OrderClass::Independent,
        agreeing => OrderClass::OracleOrderDependent { agreeing },
    }
}
