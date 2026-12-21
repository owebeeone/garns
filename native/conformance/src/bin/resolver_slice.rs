//! Run the reviewed slice or the full inventory without rewriting a case, class or ledger entry.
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
// Respect the captured session's order class. Print a row for every file
// so a runner can independently check the exact inventory and exceptions.
fn full(root: &Path) -> Result<usize, String> {
    use garns_conformance::{check_parallel, load_dir};
    let cases = load_dir(root)?;
    if cases.is_empty() {
        return Err("empty inventory".into());
    }
    let results = check_parallel(&cases, || Slice);
    let mut failed = 0;
    for ((file, case), errors) in cases.iter().zip(results) {
        let name = file.strip_prefix(root).map_err(|e| e.to_string())?.display();
        println!("{} positions={} orders={:?} failed={}", name, case.script.len(), case.order, errors.len());
        if !errors.is_empty() {
            eprintln!("{name} {errors:?}");
            failed += 1;
        }
    }
    Ok(failed)
}

// Companion scripts keep the original query order and all unchanged results.
// Verify both engines against both expectations on the original inputs.
fn supplement(root: &Path) -> Result<(), String> {
    use garns_cases::compare::{Mismatch, Mode, compare};
    use garns_cases::order::Order;
    use garns_conformance::{ledger, load_dir, oracle::Replay};
    let base = root.parent().ok_or("no case directory")?;
    let extra = base.join("phase4/dr12");
    let read = |file: &Path| std::fs::read_to_string(file).map_err(|e| e.to_string());
    let mut entries = ledger::parse(&read(&base.join("ledger.json"))?)?;
    let additions = ledger::parse(&read(&extra.join("ledger.json"))?)?;
    let mut all = Vec::new();
    for dir in [root, &extra.join("cases")] {
        for (path, case) in load_dir(dir)? {
            let name = path.strip_prefix(dir).map_err(|e| e.to_string())?.to_string_lossy();
            all.push((name.replace('\\', "/"), case));
        }
    }
    entries.extend(additions.clone());
    let problems = ledger::check(&entries, &all);
    if !problems.is_empty() || !ledger::blocking(&entries, |_| true).is_empty() {
        return Err(format!("unresolved or invalid ledger {problems:?}"));
    }
    let get = |name: &str| all.iter().find(|(path, _)| path == name).map(|(_, c)| c).ok_or("missing case");
    let mut oracle = Replay::oracle().ok_or("set GARNS_ORACLE_REPLAY")?;
    let links = read(&extra.join("links.tsv"))?;
    if additions.len() != 18 || links.lines().count() != 19 || all.len() != 1170 {
        return Err("incomplete inventory".into());
    }
    for (entry, line) in additions.iter().zip(links.lines().skip(1)) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 10 || entry.id != fields[0] || entry.case != fields[2] {
            return Err(format!("unexpected link {}", entry.id));
        }
        let before = get(fields[1])?;
        let after = get(fields[2])?;
        let changes = fields[3]
            .split(',')
            .map(|n| n.parse().map(Mismatch::Result))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        for order in ORDERS {
            let old = oracle.run(before, order)?;
            let new = Slice.run(before, order)?;
            let mode = if order == Order::OneSessionPerQuery { Mode::ResultOnly } else { Mode::Full };
            for (a, b) in [(&old.cold, &new.cold), (&old.warm, &new.warm)] {
                if !compare(&before.expected(), a, mode).is_empty()
                    || !compare(&after.expected(), b, mode).is_empty()
                    || compare(&before.expected(), b, mode) != changes
                    || compare(&after.expected(), a, mode) != changes
                {
                    return Err(format!("{} {order:?} unexpected difference", entry.id));
                }
            }
        }
        println!("{} {} six passes confirmed", entry.id, fields[1]);
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases");
    let failed = match std::env::args().nth(1).as_deref() {
        Some("supplement") => return supplement(&root),
        Some("full") => full(&root)?,
        Some("directory") => {
            let path = std::env::args_os().nth(2).ok_or("missing case directory")?;
            full(Path::new(&path))?
        }
        Some("corpus") => corpus(&root)?,
        Some("work") => generators(true, false)?,
        Some("orders") => generators(false, true)?,
        None => corpus(&root)? + generators(true, true)?,
        _ => return Err("expected full, directory, supplement, corpus, work or orders".into()),
    };
    if failed != 0 {
        return Err(format!("{failed} failed checks"));
    }
    Ok(())
}
