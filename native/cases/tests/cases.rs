//! Round trips of the JSON form, the comparison of §3.3 and the execution orders.

use garns_cases::compare::{Mismatch, Mode, compare};
use garns_cases::json::*;
use garns_cases::order::{Order, Passes, Run, replay, schedule};
use garns_cases::*;

fn term(text: &str, class: u32, equivalent_to: &[u32]) -> Observed {
    let result = Rendered::Term(text.to_owned());
    Observed { result, class, equivalent_to: equivalent_to.to_vec(), dependent: false }
}

fn error(code: &str, message: &str, related: &[(&str, u32, u32)]) -> Observed {
    let related = related.iter().map(|(f, l, c)| (f.to_string(), *l, *c)).collect();
    let view = DiagnosticView { code: code.to_owned(), file: "/p/main.garns".to_owned(), line: 2, column: 7, related, message: message.to_owned() };
    Observed { result: Rendered::Error(view), class: 9, equivalent_to: Vec::new(), dependent: true }
}

fn site(alias: &str) -> QueryRef {
    QueryRef { file: "/p/main.garns".to_owned(), line: 3, column: 1, alias: Some(alias.to_owned()) }
}

fn query(alias: &str, expected: Observed) -> Step {
    Step::Query { query: site(alias), environment: None, expected }
}

fn case(script: Vec<Step>) -> Case {
    Case {
        documents: vec![("/p/main.garns".to_owned(), "alias A = Integer\n".to_owned())],
        session: SessionParams { max_depth: 4096, verify_deferred_composition: false },
        script,
        order: OrderClass::Unclassified,
        provenance: Provenance::Test { file: "tests/example.rs".to_owned(), name: "example".to_owned(), session: 1 },
        rule: None,
        status: CaseStatus::Captured,
        complete: true,
    }
}

fn mixed_script() -> Vec<Step> {
    let apply = Step::Apply { receiver: 1, query: site("B"), environment: Some("Env(bindings={})".to_owned()), expected: term("B", 1, &[0]) };
    vec![
        Step::SetParam(SessionParam::MaxDepth(16)),
        query("A", term("A", 0, &[])),
        apply,
        query("C", error("E_X", "no C", &[("/p/lib.garns", 1, 1)])),
        Step::SetParam(SessionParam::VerifyDeferredComposition(true)),
        query("D", term("D", 3, &[])),
    ]
}

#[test]
fn cases_round_trip_through_json() {
    let mut reviewed = case(mixed_script());
    (reviewed.order, reviewed.status, reviewed.rule) = (OrderClass::Independent, CaseStatus::Reviewed, Some(RuleId("R7".to_owned())));
    let mut authored = case(vec![query("A", term("A", 0, &[]))]);
    let agreeing = Passes::default().with(Order::Recorded, false).with(Order::Recorded, true).with(Order::Reverse, true);
    (authored.provenance, authored.complete, authored.order) = (Provenance::Authored, false, OrderClass::OracleOrderDependent { agreeing });
    for original in [reviewed, authored] {
        let text = case_to_json(&original).to_string();
        assert_eq!(parse_case(&text).unwrap(), original);
    }
    assert_eq!(passes_to_json(agreeing), serde_json::json!(["recorded:cold", "recorded:warm", "reverse:warm"]));
}

/// The agreeing passes of an order-dependent case: present, well formed, and holding
/// recorded order, cold.
#[test]
fn order_dependent_cases_keep_their_agreeing_passes() {
    let mut dependent = case(Vec::new());
    dependent.order = OrderClass::OracleOrderDependent { agreeing: Passes::default().with(Order::Recorded, false) };
    let good = case_to_json(&dependent);
    assert_eq!(case_from_json(&good).unwrap(), dependent);
    let mut missing = good.clone();
    missing.as_object_mut().unwrap().remove("agreeing");
    assert!(case_from_json(&missing).is_err());
    for bad in [serde_json::json!(["reverse:cold"]), serde_json::json!(["recorded:hot"]), serde_json::json!(["sideways:cold"])] {
        let mut wrong = good.clone();
        wrong["agreeing"] = bad;
        assert!(case_from_json(&wrong).is_err());
    }
}

#[test]
fn requests_and_responses_round_trip() {
    let original = case(mixed_script());
    let (decoded, order) = request_from_json(&request_to_json(&original, Order::Reverse)).unwrap();
    assert_eq!((decoded, order), (original.clone(), Order::Reverse));
    let run = Run { cold: original.expected(), warm: original.expected() };
    assert_eq!(response_from_json(&response_to_json(&Ok(run.clone()))).unwrap(), run);
    assert_eq!(response_from_json(&response_to_json(&Err("boom".to_owned()))), Err("boom".to_owned()));
}

#[test]
fn decoding_rejects_inconsistent_cases() {
    let mut unruled = case(Vec::new());
    unruled.status = CaseStatus::Authoritative;
    assert!(case_from_json(&case_to_json(&unruled)).is_err());
    let forward = Step::Apply { receiver: 0, query: site("B"), environment: None, expected: term("B", 0, &[]) };
    assert!(case_from_json(&case_to_json(&case(vec![forward]))).is_err());
}

#[test]
fn diagnostics_compare_on_position_and_code_not_message() {
    let recorded = [error("E_X", "first wording", &[("/p/lib.garns", 1, 1)])];
    assert!(compare(&recorded, &[error("E_X", "second wording", &[("/p/lib.garns", 1, 1)])], Mode::Full).is_empty());
    for other in [error("E_Y", "first wording", &[("/p/lib.garns", 1, 1)]), error("E_X", "first wording", &[])] {
        assert_eq!(compare(&recorded, &[other], Mode::Full), vec![Mismatch::Result(0)]);
    }
    let mut pending = recorded[0].clone();
    pending.dependent = false;
    assert_eq!(compare(&recorded, &[pending], Mode::Full), vec![Mismatch::Dependent(0)]);
    assert_eq!(compare(&recorded, &[], Mode::Full), vec![Mismatch::Length { expected: 1, observed: 0 }]);
}

#[test]
fn identity_compares_partitions_and_induced_equivalence() {
    let recorded = [term("X", 0, &[1]), term("Y", 1, &[2]), term("Z", 2, &[]), term("X", 0, &[])];
    let relabelled = [term("X", 7, &[]), term("Y", 5, &[7]), term("Z", 6, &[5]), term("X", 7, &[])];
    assert!(compare(&recorded, &relabelled, Mode::Full).is_empty());
    let split = [term("X", 0, &[1]), term("Y", 1, &[2]), term("Z", 2, &[]), term("X", 3, &[0])];
    assert_eq!(compare(&recorded, &split, Mode::Full), vec![Mismatch::SameClass(0, 3)]);
    let unrelated = [term("X", 0, &[]), term("Y", 1, &[2]), term("Z", 2, &[]), term("X", 0, &[])];
    let lost = vec![Mismatch::Equivalent(0, 1), Mismatch::Equivalent(0, 2), Mismatch::Equivalent(1, 3), Mismatch::Equivalent(2, 3)];
    assert_eq!(compare(&recorded, &unrelated, Mode::Full), lost);
    assert!(compare(&recorded, &split, Mode::ResultOnly).is_empty());
}

#[test]
fn orders_keep_units_and_leading_parameters() {
    let script = mixed_script();
    assert_eq!(schedule(&script, Order::Recorded), vec![vec![0, 1, 2, 3, 4, 5]]);
    assert_eq!(schedule(&script, Order::Reverse), vec![vec![0, 5, 4, 3, 1, 2]]);
    assert_eq!(schedule(&script, Order::OneSessionPerQuery), vec![vec![0, 1, 2], vec![0, 3], vec![0, 4, 5]]);
}

#[test]
fn replay_returns_observations_in_script_order() {
    let script = mixed_script();
    let c = case(script.clone());
    let mut sessions = 0;
    let run = replay::<u32, ()>(&c, Order::Reverse, || { sessions += 1; Ok(0) }, |count, position| {
        *count += 1;
        Ok(script[position].expected().map(|_| term(&position.to_string(), *count, &[])))
    })
    .unwrap();
    let texts = |pass: &[Observed]| pass.iter().map(|o| o.result.clone()).collect::<Vec<_>>();
    let positions: Vec<Rendered> = ["1", "2", "3", "5"].map(|p| Rendered::Term(p.to_owned())).to_vec();
    assert_eq!((texts(&run.cold), texts(&run.warm), sessions), (positions.clone(), positions, 1));
    assert_eq!(run.warm[0].class, 11, "the warm pass reruns the session's six steps");
}

#[test]
fn stated_expectations_match_the_summary_view_and_diagnostic_fields() {
    let sym = |path: &str| format!("Sym(path=\"{path}\",kind=module,at=builtin)");
    let nominal = |path: &str| format!("Nominal(symbol={},category=type)", sym(path));
    let family = format!("Family(symbol={},environment=Env(bindings={{}}),signature=Signature(formals=[]))", sym("Lib.Pair"));
    let pack = format!("Pack(elements=[{},Constant(value=[\"a\\\"b\",-3],type={})])", nominal("Text"), nominal("Integer"));
    let application = format!("Application(family={family},arguments=[{},{pack}],category=module,selected=none)", nominal("Integer"));
    let aliased = format!("Alias(reference={},target={application})", nominal("Names.I"));
    assert_eq!(summary::summary(&aliased).as_deref(), Some("Pair[Integer, Text, [\"a\\\"b\", -3]]"));
    assert_eq!(summary::summary("Nominal(symbol=Sym(path=\"A\""), None);
    let stated = |text: &str| Observed { result: Rendered::Stated(text.to_owned()), class: 0, equivalent_to: Vec::new(), dependent: false };
    let mut dependent = term(&aliased, 4, &[]);
    dependent.dependent = true;
    let observed = [dependent, error("E_X", "m", &[])];
    let hold = |a: &str, b: &str| compare(&[stated(a), stated(b)], &observed, Mode::Full);
    for (a, b) in [("Pair[Integer, Text, [\"a\\\"b\", -3]]", "error E_X"), ("ok", "error E_X line 2"), ("dependent", "error E_X line 2 column 7")] {
        assert!(hold(a, b).is_empty(), "{a} / {b}");
    }
    for (a, b) in [("Pair", "error E_Y"), ("error E_X", "error E_X line 3"), ("Integer", "error E_X column")] {
        assert_eq!(hold(a, b), vec![Mismatch::Result(0), Mismatch::Result(1)], "{a} / {b}");
    }
    let original = case(vec![query("A", stated("ok"))]);
    assert_eq!(parse_case(&case_to_json(&original).to_string()).unwrap(), original);
}
