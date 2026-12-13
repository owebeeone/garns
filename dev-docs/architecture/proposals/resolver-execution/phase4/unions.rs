//! T-L114. The public spelling of a union and its internal constructor are distinct.
use garns_cases::{
    Case, CaseStatus, Observed, OrderClass, Provenance, QueryRef, Rendered, SessionParams, Step,
    order::{ORDERS, Order},
};
use garns_conformance::{Engine, slice::Slice};

fn program(spellings: &[&str]) -> Case {
    let file = "/p/main.garns".to_owned();
    let mut text = "module Bag[...Xs] {} module Test {".to_owned();
    let mut script = Vec::new();
    for (n, spelling) in spellings.iter().enumerate() {
        let alias = format!("A{n}");
        text.push_str(&format!("alias {alias}="));
        script.push(Step::Query {
            query: QueryRef {
                file: file.clone(),
                line: 1,
                column: text.len() as u32 + 1,
                alias: Some(alias),
            },
            environment: None,
            expected: Observed {
                result: Rendered::Stated("observe".into()),
                class: 0,
                equivalent_to: vec![],
                dependent: false,
            },
        });
        text.push_str(&format!("Bag[{spelling}];"));
    }
    text.pop();
    text.push('}');
    Case {
        documents: vec![(file, text)],
        session: SessionParams { max_depth: 4096, verify_deferred_composition: false },
        script,
        order: OrderClass::Independent,
        provenance: Provenance::Authored,
        rule: None,
        status: CaseStatus::Captured,
        complete: true,
    }
}

fn main() {
    let alternatives =
        ["Integer|Text", "Text|Integer", "Integer|Boolean", "Integer|Text|Text", "Integer|Text"];
    for size in [1, alternatives.len()] {
        let case = program(&alternatives[..size]);
        let mut baseline = None;
        for order in ORDERS {
            let run = Slice.run(&case, order).unwrap();
            assert_eq!(run.cold, run.warm);
            assert_eq!(run.cold.len(), size);
            let mut rendered = Vec::new();
            for (answer, expected) in run.cold.iter().zip(alternatives) {
                assert!(!answer.dependent);
                let Rendered::Term(term) = &answer.result else { panic!("{:?}", answer.result) };
                let (_, payload) = term.split_once("path=\"<type_union>\"").unwrap();
                let (payload, _) = payload.split_once("])],category=type,selected=none").unwrap();
                let names = payload
                    .split("path=\"")
                    .skip(1)
                    .map(|p| p.split('"').next().unwrap())
                    .filter(|name| !name.starts_with('<'))
                    .collect::<Vec<_>>();
                assert_eq!(names, expected.split('|').collect::<Vec<_>>());
                rendered.push(term.clone());
            }
            for i in 0..size {
                for j in 0..i {
                    let equal = alternatives[i] == alternatives[j];
                    assert_eq!(rendered[i] == rendered[j], equal);
                    if order != Order::OneSessionPerQuery {
                        assert_eq!(run.cold[i].class == run.cold[j].class, equal);
                    }
                }
            }
            if let Some(previous) = &baseline {
                assert_eq!(previous, &rendered);
            }
            baseline = Some(rendered);
        }
    }
}
