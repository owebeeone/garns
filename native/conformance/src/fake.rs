//! An in-process engine for testing the runner. It ignores the documents. A query
//! renders its alias name, with a class numbered by first appearance in its session,
//! except that `Deep` is an error until `Shallow` has run in the same session (the
//! shape of the order-dependent depth-limit tests). `fake_replay` serves it over the
//! replay protocol.

use crate::Engine;
use garns_cases::order::{Order, Run, replay};
use garns_cases::{Case, DiagnosticView, Observed, Rendered, Step};

pub struct Fake;

fn observe(seen: &mut Vec<String>, step: &Step) -> Option<Observed> {
    let (Step::Query { query, .. } | Step::Apply { query, .. }) = step else {
        return None;
    };
    let alias = query.alias.clone().unwrap_or_default();
    if alias == "Deep" && !seen.iter().any(|s| s == "Shallow") {
        let error = DiagnosticView {
            code: "E_FAKE_LIMIT".to_owned(),
            file: query.file.clone(),
            line: query.line,
            column: query.column,
            related: Vec::new(),
            message: "limit".to_owned(),
        };
        return Some(Observed { result: Rendered::Error(error), class: 0, equivalent_to: Vec::new(), dependent: false });
    }
    let class = seen.iter().position(|s| *s == alias).unwrap_or(seen.len());
    if class == seen.len() {
        seen.push(alias.clone());
    }
    Some(Observed { result: Rendered::Term(alias), class: class as u32, equivalent_to: Vec::new(), dependent: false })
}

impl Engine for Fake {
    fn run(&mut self, case: &Case, order: Order) -> Result<Run, String> {
        replay(case, order, || Ok(Vec::new()), |seen, position| Ok(observe(seen, &case.script[position])))
    }
}
