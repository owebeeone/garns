//! Run the reviewed Phase 3 inputs without rewriting a case, class or ledger entry.
use garns_cases::{
    Case, json,
    order::{ORDERS, Passes, check},
};
use garns_conformance::{
    Engine,
    growth::{self, Metered, Metrics},
    slice::Slice,
};
use std::{collections::BTreeSet, path::Path};
const IDS: &str = include_str!("../../phase3/slice.txt");
const GENERATORS: [&str; 8] = [
    "scheduler/work:peel",
    "scheduler/work:forward",
    "scheduler/causal_work:x14_projected",
    "selection_records/rejection_work",
    "nested/chain:closed_success",
    "nested/chain:closed_failure",
    "nested/chain:carried_success",
    "nested/chain:carried_failure",
];
fn orders(name: &str, case: &Case) -> usize {
    let mut failed = 0;
    for order in ORDERS {
        match Slice.run(case, order) {
            Err(e) => {
                eprintln!("{name} {order:?} {e}");
                failed += 2;
            }
            Ok(run) => {
                for warm in [false, true] {
                    let errors = check(&case.expected(), order, &run, Passes::default().with(order, warm));
                    if !errors.is_empty() {
                        eprintln!("{name} {order:?} warm={warm} {errors:?}");
                        failed += 1;
                    }
                }
            }
        }
    }
    println!("{name} positions={} failed={failed}/6", case.script.len());
    failed
}
fn corpus(root: &Path) -> Result<usize, String> {
    let mut failed = 0;
    let mut seen = BTreeSet::new();
    for id in IDS.lines() {
        if !seen.insert(id) {
            return Err(format!("duplicate {id}"));
        }
        let text = std::fs::read_to_string(root.join(id)).map_err(|e| format!("{id} {e}"))?;
        let case = json::parse_case(&text)?;
        if !case.complete {
            return Err(format!("incomplete input {id}"));
        }
        failed += orders(id, &case);
    }
    if seen.len() != 140 {
        return Err("incomplete inventory".into());
    }
    Ok(failed)
}
struct Recorder(Vec<Metrics>);
impl Metered for Recorder {
    fn measure(&mut self, case: &Case) -> Result<(Vec<garns_cases::Observed>, Metrics), String> {
        let result = Slice.measure(case)?;
        self.0.push(result.1.clone());
        Ok(result)
    }
}
fn generators(check_work: bool, check_orders: bool) -> Result<usize, String> {
    let (sources, _) = growth::parse_sources(include_str!("../../cases/growth-generators.txt"))?;
    let generators = growth::generators();
    let mut failed = 0;
    for name in GENERATORS {
        let source = sources.get(name).ok_or(name)?;
        let g = generators.iter().find(|g| g.name == name).ok_or(name)?;
        let pair = [g.case(source, false)?, g.case(source, true)?];
        if check_work {
            let mut rec = Recorder(vec![]);
            let mut errors = growth::check(&mut rec, &pair);
            if rec.0.len() != 2 || rec.0[0].len() != 60 || !rec.0[0].keys().eq(rec.0[1].keys()) {
                errors.push("missing or inconsistent metrics".into());
            }
            println!("{}", serde_json::json!({"name":name,"n":g.n,"metrics":rec.0,"failures":errors}));
            if !errors.is_empty() {
                failed += 1;
            }
        }
        if check_orders {
            for (n, case) in [g.n, g.n * 4].into_iter().zip(pair) {
                failed += orders(&format!("{name}/{n}"), &case);
            }
        }
    }
    Ok(failed)
}
fn main() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases");
    let failed = match std::env::args().nth(1).as_deref() {
        Some("corpus") => corpus(&root)?,
        Some("work") => generators(true, false)?,
        Some("orders") => generators(false, true)?,
        None => corpus(&root)? + generators(true, true)?,
        _ => return Err("expected corpus, work or orders".into()),
    };
    if failed != 0 {
        return Err(format!("{failed} failed checks"));
    }
    Ok(())
}
