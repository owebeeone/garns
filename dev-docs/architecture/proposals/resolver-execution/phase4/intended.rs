//! Exact evidence for the nine owner dispositions. Both engines execute the
//! frozen input. Only the comparison expectation varies by order and pass.
use garns_cases::{
    Case, OrderClass,
    compare::{Mismatch, Mode, compare},
    json,
    order::{ORDERS, Order, Passes},
};
use garns_conformance::{
    Engine,
    ledger::{self, Class},
    load_dir,
    oracle::Replay,
    slice::Slice,
};
use std::{collections::BTreeMap, fs, path::Path};

fn inventory(root: &Path) -> Vec<(String, Case)> {
    let cases = root.join("cases");
    load_dir(&cases)
        .unwrap()
        .into_iter()
        .map(|(path, case)| (path.strip_prefix(&cases).unwrap().to_str().unwrap().replace('\\', "/"), case))
        .collect()
}

fn tags(passes: &str) -> Vec<&str> {
    if passes == "all" {
        return vec![
            "recorded:cold",
            "recorded:warm",
            "reverse:cold",
            "reverse:warm",
            "one_session_per_query:cold",
            "one_session_per_query:warm",
        ];
    }
    passes.split_whitespace().collect()
}

fn main() {
    let arg = std::env::args_os().nth(1).expect("pass the native/conformance directory");
    let base = Path::new(&arg);
    let prior = base.join("phase4/dr12");
    let supplement = base.join("phase4/intended");
    let parse = |root: &Path| ledger::parse(&fs::read_to_string(root.join("ledger.json")).unwrap()).unwrap();
    let mut entries = parse(base);
    entries.extend(parse(&prior));
    let changes = parse(&supplement);
    entries.extend(changes.clone());
    let mut cases = inventory(base);
    cases.extend(inventory(&prior));
    assert_eq!((entries.len(), cases.len(), changes.len()), (46, 1170, 9));
    assert_eq!(ledger::check(&entries, &cases), Vec::<String>::new());
    assert!(ledger::blocking(&entries, |_| true).is_empty());
    let expectations: BTreeMap<String, serde_json::Value> =
        serde_json::from_slice(&fs::read(supplement.join("expectations.json")).unwrap()).unwrap();
    let links = fs::read_to_string(supplement.join("links.tsv")).unwrap();
    assert_eq!((expectations.len(), links.lines().count()), (9, 10));
    let mut oracle = Replay::oracle().expect("set GARNS_ORACLE_REPLAY");
    for (entry, line) in changes.iter().zip(links.lines().skip(1)) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 7);
        assert_eq!(entry.id, fields[0]);
        assert_eq!(entry.case, fields[1]);
        assert_eq!(entry.class, Class::IntendedChange);
        let original = &cases.iter().find(|(name, _)| *name == entry.case).unwrap().1;
        assert!(original.complete);
        let asserted = match original.order {
            OrderClass::Independent => Passes::ALL,
            OrderClass::OracleOrderDependent { agreeing } => agreeing.with(Order::Recorded, false),
            OrderClass::Unclassified => panic!("unclassified case"),
        };
        let mut amended = json::case_to_json(original);
        let mut differences = Vec::new();
        for i in fields[3].split(',').map(|n| n.parse::<usize>().unwrap()) {
            amended["script"][i]["expected"] = expectations[&entry.id].clone();
            differences.push(Mismatch::Result(i));
        }
        let captured = original.expected();
        let intended = json::case_from_json(&amended).unwrap().expected();
        let mut seen = Vec::new();
        let mut changed = Vec::new();
        for (order, name) in ORDERS.into_iter().zip(["recorded", "reverse", "one_session_per_query"]) {
            if !asserted.contains(order, false) && !asserted.contains(order, true) {
                continue;
            }
            let old = oracle.run(original, order).unwrap();
            let new = Slice.run(original, order).unwrap();
            let mode = if order == Order::OneSessionPerQuery { Mode::ResultOnly } else { Mode::Full };
            for (warm, a, b) in [(false, &old.cold, &new.cold), (true, &old.warm, &new.warm)] {
                if !asserted.contains(order, warm) {
                    continue;
                }
                let tag = format!("{name}:{}", if warm { "warm" } else { "cold" });
                let applies = tags(fields[5]).contains(&tag.as_str());
                let (expected, delta): (_, &[Mismatch]) = if applies {
                    changed.push(tag.clone());
                    (&intended, &differences)
                } else {
                    (&captured, &[])
                };
                let at = format!("{} {tag}", entry.id);
                assert!(compare(&captured, a, mode).is_empty(), "oracle vs capture {at}");
                assert_eq!(compare(&captured, b, mode), delta, "engine vs capture {at}");
                assert_eq!(compare(expected, a, mode), delta, "oracle vs decision {at}");
                assert!(compare(expected, b, mode).is_empty(), "engine vs decision {at}");
                seen.push(tag);
            }
        }
        assert_eq!(seen, tags(fields[4]));
        assert_eq!(changed, tags(fields[5]));
        println!(
            "{} {} passes={} observations={} changes={}",
            entry.id,
            entry.case,
            seen.len(),
            seen.len() * captured.len(),
            changed.len() * differences.len()
        );
    }
}
