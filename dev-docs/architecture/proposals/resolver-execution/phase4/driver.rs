//! Standalone evidence driver. Use the candidate adapter, registry, comparators and growth check.
use garns_cases::{
    Case, CaseStatus, Observed, OrderClass, Provenance, QueryRef, Rendered, SessionParams, Step,
    compare::{Mode, compare},
    order::{ORDERS, Passes, check},
};
use garns_conformance::{
    Engine,
    growth::{self, Metered, Metrics},
    slice::Slice,
};
use serde_json::{Value, json};

#[derive(Default)]
struct Recorder {
    metrics: Vec<Option<Metrics>>,
    correct: Vec<bool>,
}
impl Metered for Recorder {
    fn measure(&mut self, case: &Case) -> Result<(Vec<Observed>, Metrics), String> {
        let result = Slice.measure(case);
        self.metrics.push(result.as_ref().ok().map(|(_, m)| m.clone()));
        self.correct.push(
            result
                .as_ref()
                .is_ok_and(|(observed, _)| compare(&case.expected(), observed, Mode::Full).is_empty()),
        );
        result
    }
}

fn work(pair: &[Case; 2]) -> Value {
    let mut rec = Recorder::default();
    let failures = growth::check(&mut rec, pair);
    json!({"metrics":rec.metrics, "correct":rec.correct, "failures":failures})
}

fn orders(case: &Case) -> Vec<Value> {
    let expected = case.expected();
    let mut passes = Vec::new();
    for order in ORDERS {
        let result = Slice.run(case, order);
        for warm in [false, true] {
            let errors = match &result {
                Err(error) => vec![error.to_string()],
                Ok(run) => check(&expected, order, run, Passes::default().with(order, warm))
                    .iter()
                    .map(|m| format!("{m:?}"))
                    .collect(),
            };
            passes.push(json!({"order":format!("{order:?}"),"warm":warm,"failures":errors}));
        }
    }
    passes
}

fn control(n: usize, stated: &str) -> Case {
    let prefix = "module Test { public alias A = ";
    let more = (1..n).map(|i| format!("public alias B{i} = Integer;")).collect::<String>();
    let query = QueryRef {
        file: "/p/main.garns".into(),
        line: 1,
        column: prefix.len() as u32 + 1,
        alias: Some("A".into()),
    };
    let expected = Observed {
        result: Rendered::Stated(stated.into()),
        class: 0,
        equivalent_to: vec![],
        dependent: false,
    };
    Case {
        documents: vec![(query.file.clone(), format!("{prefix}Integer; {more} }}"))],
        session: SessionParams { max_depth: 4096, verify_deferred_composition: false },
        script: vec![Step::Query { query, environment: None, expected }],
        order: OrderClass::Unclassified,
        provenance: Provenance::Authored,
        rule: None,
        status: CaseStatus::Captured,
        complete: true,
    }
}

fn main() -> Result<(), String> {
    let mode = std::env::args().nth(1).ok_or("expected mode")?;
    let (sources, drops) = growth::parse_sources(include_str!(env!("GROWTH_DATA")))?;
    let generators = growth::generators();
    if mode == "plan" {
        let mut rows = Vec::new();
        for g in generators {
            let source = sources.get(&g.name).ok_or(&g.name)?;
            rows.push(json!({"name":g.name,"n":g.n,"max_depth":g.max_depth,
                "file":source.file,"test":source.test,"sessions":source.sessions}));
        }
        println!("{}", json!({"generators":rows,"drops":drops}));
        return Ok(());
    }
    let name = std::env::args().nth(2).ok_or("expected generator name")?;
    let (n, pair) = if name == "@control" || name == "@wrong" {
        let answer = if name == "@control" { "Integer" } else { "Boolean" };
        (1, [control(1, "Integer"), control(4, answer)])
    } else {
        let g = generators.iter().find(|g| g.name == name).ok_or("unknown generator")?;
        let source = sources.get(&name).ok_or("missing source")?;
        (g.n, [g.case(source, false)?, g.case(source, true)?])
    };
    let positions = pair.each_ref().map(|case| case.script.len());
    if positions.contains(&0) || !pair.iter().all(|case| case.complete) {
        return Err("empty or incomplete case".into());
    }
    let mut row = match mode.as_str() {
        "work" => work(&pair),
        "orders" => json!({"orders":pair.each_ref().map(orders)}),
        _ => return Err("expected plan, work or orders".into()),
    };
    row["name"] = json!(name);
    row["n"] = json!(n);
    row["positions"] = json!(positions);
    println!("{row}");
    Ok(())
}
