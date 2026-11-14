//! I5 scalar concepts: Boolean values, application validity and caller context.
//! Member consumers stay on their established route; their concept inputs migrate.
mod support;

use garns_resolver::templates::Session;
use garns_values::Constant;
use support::{program, resolve};

fn work(s: &Session<'_>) -> [u64; 21] {
    let c = &s.store.counters;
    [
        c.retained_runs,
        c.retained_tasks,
        c.retained_plan_entries,
        c.retained_child_requests,
        c.retained_supports,
        c.retained_defaults,
        c.retained_admissions,
        c.retained_replays,
        c.retained_guards,
        c.retained_entry_requirements,
        c.retained_fallback_requirements,
        c.retained_polls,
        c.retained_requests,
        c.retained_concept_bodies,
        c.retained_concept_requests,
        c.retained_expression_tasks,
        c.retained_scalar_operators,
        c.retained_boolean_operands,
        c.retained_operator_nodes,
        c.retained_operator_lookups,
        c.retained_scalar_source_visits,
    ]
}

/// P4-002/P4-037: selected false never retries the true primary. Explicit and
/// implicit default application share the same result in either query order.
#[test]
fn nested_values_defaults_and_false_specialization_are_stable() {
    let source = "concept Leaf[value N:Integer] = evaluate(N>0)
        concept Mid[value N:Integer] = evaluate(Leaf[N])
        concept Choose[value N:Integer=1] = evaluate(Mid[N])
        specialize concept Choose[2] = evaluate(false)
        concept Bare[value N:Integer] = evaluate(Choose)
        concept Valid[value N:Integer] = supports(Choose[N])
        module Test {public alias Positive=Choose[1]; public alias Negative=Choose[0]; public alias SelectedFalse=Choose[2]; public alias Default=Choose[]; public alias Implicit=Bare[99]; public alias ValidFalse=Valid[2]}";
    for order in [
        [
            "Positive",
            "Negative",
            "SelectedFalse",
            "Default",
            "Implicit",
            "ValidFalse",
        ],
        [
            "ValidFalse",
            "Implicit",
            "Default",
            "SelectedFalse",
            "Negative",
            "Positive",
        ],
    ] {
        program(source, |s, scope| {
            let mut cold = None;
            for _ in 0..2 {
                for name in order {
                    let term = resolve(s, scope, name).unwrap();
                    let expected = !matches!(name, "Negative" | "SelectedFalse");
                    assert_eq!(
                        s.constant_value(term),
                        Some(&Constant::Boolean(expected)),
                        "{name}"
                    );
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert!(
                s.store.counters.retained_runs > 0,
                "concepts must enter the retained runtime"
            );
            assert_eq!(
                s.store.counters.retained_concept_bodies, 9,
                "each demanded concept body runs once"
            );
        });
    }
}

/// P3-001/P4-037: a false concept is still a valid application. Concept-to-module
/// support and module-to-concept evaluation must keep that distinction.
#[test]
fn false_concept_value_is_not_an_invalid_application() {
    let source = "module Need[value N:Integer] requires evaluate(N>0) {}
        concept Has[value N:Integer] = supports(Need[N])
        concept Value[value N:Integer] = evaluate(Has[N])
        concept Valid[value N:Integer] = supports(Has[N])
        module Evaluate[value N:Integer] {public alias Result=Integer}
        specialize[value K:Integer] module Evaluate[K] requires evaluate(Has[K]) {public alias Result=Text}
        module Probe[value N:Integer] {public alias Result=Integer}
        specialize[value K:Integer] module Probe[K] requires supports(Has[K]) {public alias Result=Text}
        module Test {public alias No=Value[0]; public alias Yes=Value[1]; public alias ValidFalse=Valid[0]; public alias Evaluated=Evaluate[0].Result; public alias Probed=Probe[0].Result; public alias IntegerType=Integer; public alias TextType=Text}";
    for order in [
        ["No", "Yes", "ValidFalse", "Evaluated", "Probed"],
        ["Probed", "Evaluated", "ValidFalse", "Yes", "No"],
    ] {
        program(source, |s, scope| {
            let integer = resolve(s, scope, "IntegerType").unwrap();
            let text = resolve(s, scope, "TextType").unwrap();
            let mut cold = None;
            for _ in 0..2 {
                for name in order {
                    let term = resolve(s, scope, name).unwrap();
                    match name {
                        "Evaluated" => assert_eq!(term, integer),
                        "Probed" => assert_eq!(term, text),
                        _ => assert_eq!(
                            s.constant_value(term),
                            Some(&Constant::Boolean(name != "No"))
                        ),
                    }
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert!(s.store.counters.retained_supports > 0);
            assert_eq!(s.store.counters.retained_fallback_requirements, 2);
            assert_eq!(
                s.store.counters.retained_concept_bodies, 5,
                "each demanded concept body runs once"
            );
        });
    }
}

/// P3-005/P3-006: evaluated truth may depend on N, but supports must not borrow
/// that Boolean-value cause to explain the validity of a successful concept.
#[test]
fn concept_truth_and_validity_proofs_keep_distinct_causes() {
    for (mode, argument, soft) in [
        ("evaluate", "K", true),
        ("evaluate", "1", false),
        ("supports", "K", false),
        ("supports", "1", false),
    ] {
        let source = format!("concept Leaf[value N:Integer] = evaluate(N>0)
            module Parent[value N:Integer] {{public alias Missing=Integer}}
            specialize[value K:Integer] module Parent[K] requires {mode}(Leaf[{argument}]) {{}}
            module Probe[value N:Integer] {{public alias Result=Integer}}
            specialize[value K:Integer] module Probe[K] requires supports(Parent[K].Missing) {{public alias Result=Text}}
            module Test {{public alias Consumer=Probe[1].Result; public alias Direct=Parent[1].Missing; public alias ConsumerZero=Probe[0].Result; public alias DirectZero=Parent[0].Missing; public alias Expected=Integer; public alias TextType=Text}}"
        );
        for order in [
            ["Consumer", "Direct", "ConsumerZero", "DirectZero"],
            ["DirectZero", "ConsumerZero", "Direct", "Consumer"],
        ] {
            program(&source, |s, scope| {
                let expected = resolve(s, scope, "Expected").unwrap();
                let text = resolve(s, scope, "TextType").unwrap();
                let mut cold = None;
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(s, scope, name);
                        if soft && name != "Direct" {
                            assert_eq!(
                                result.unwrap(),
                                if name == "ConsumerZero" {
                                    text
                                } else {
                                    expected
                                }
                            );
                        } else {
                            let error = result.unwrap_err();
                            assert_eq!(error.code, "E_MEMBER", "{mode} {argument} {name}");
                            assert_eq!(
                                error.line,
                                if name.starts_with("Consumer") { 5 } else { 6 }
                            );
                        }
                    }
                    if let Some(before) = cold {
                        assert_eq!(
                            work(s),
                            before,
                            "the legacy member consumer may project but must not rerun its retained child"
                        );
                    }
                    cold = Some(work(s));
                }
                support::assert_scheduler_roots(s);
                assert_eq!(
                    s.store.counters.retained_concept_bodies,
                    if argument == "K" { 2 } else { 1 },
                    "each demanded concept body runs once"
                );
            });
        }
    }
}

/// P3-010/P3-191/P4-037: concept values and selections remain pending in the
/// open lexical environment; no possible selected body may run prematurely.
#[test]
fn pending_concept_guards_rebind_without_entering_a_possible_body() {
    let source = "module Outer[value Flag:Boolean] {
        public concept Leaf[value N:Integer] = evaluate(Flag)
        public concept Mid[value N:Integer] = evaluate(Leaf[N])
        public module Parent[value N:Integer] {public alias Result=Integer}
        specialize[value K:Integer] module Parent[K] requires evaluate(Mid[K]) {public alias Result=MissingBody}
        public alias Value=Mid[1]
        public alias Result=Parent[1].Result
    }
    module Test {public alias OpenValue=Outer.Value; public alias YesValue=Outer[true].Value; public alias NoValue=Outer[false].Value; public alias Open=Outer.Result; public alias Yes=Outer[true].Result; public alias No=Outer[false].Result; public alias Expected=Integer}";
    for order in [
        ["OpenValue", "YesValue", "NoValue", "Open", "Yes", "No"],
        ["No", "Yes", "Open", "NoValue", "YesValue", "OpenValue"],
    ] {
        program(source, |s, scope| {
            let integer = resolve(s, scope, "Expected").unwrap();
            let mut cold = None;
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    match name {
                        "OpenValue" | "Open" => {
                            assert!(s.store.contains_dependent(result.unwrap()), "{name}")
                        }
                        "YesValue" | "NoValue" => assert_eq!(
                            s.constant_value(result.unwrap()),
                            Some(&Constant::Boolean(name == "YesValue"))
                        ),
                        "No" => assert_eq!(result.unwrap(), integer),
                        "Yes" => {
                            let error = result.unwrap_err();
                            assert_eq!(error.code, "E_NAME");
                            assert!(error.message.contains("MissingBody"));
                            assert_eq!(error.line, 5);
                        }
                        _ => unreachable!(),
                    }
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert!(s.store.counters.retained_runs > 0);
            assert_eq!(
                s.store.counters.retained_concept_bodies, 6,
                "each demanded concept body runs once"
            );
        });
    }
}

/// P4-037: an error inside a selected concept body stays hard at its definition,
/// even through a dependent evaluate/support caller. This is measured I4 behavior.
#[test]
fn selected_concept_body_errors_remain_hard_for_every_caller() {
    let source = "concept Add[value N] = evaluate(N + 1 > 0)
        module Evaluate[value N] {public alias Result=Integer}
        specialize[value K] module Evaluate[K] requires evaluate(Add[K]) {public alias Result=Text}
        module Probe[value N] {public alias Result=Integer}
        specialize[value K] module Probe[K] requires supports(Add[K]) {public alias Result=Text}
        module Closed[value N] {public alias Result=Integer}
        specialize[value K] module Closed[K] requires supports(Add[false]) {public alias Result=Text}
        module Test {public alias Direct=Add[false]; public alias Evaluated=Evaluate[false].Result; public alias Probed=Probe[false].Result; public alias Literal=Closed[1].Result; public alias Good=Evaluate[1].Result; public alias Expected=Text}";
    for order in [
        ["Direct", "Evaluated", "Probed", "Literal", "Good"],
        ["Good", "Literal", "Probed", "Evaluated", "Direct"],
    ] {
        program(source, |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            let mut cold = None;
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    if name == "Good" {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        let error = result.unwrap_err();
                        assert_eq!(error.code, "E_CONSTANT_OPERAND_TYPE", "{name}");
                        assert_eq!(error.line, 1);
                    }
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert!(s.store.counters.retained_runs > 0);
            assert_eq!(
                s.store.counters.retained_concept_bodies, 2,
                "each demanded concept body runs once"
            );
        });
    }
}

/// P4-037: explicit condition modes are validated before short circuiting.
/// Unknown left operands retain the established pending result; they do not
/// acquire a Boolean result merely from an algebraically decisive right operand.
#[test]
fn boolean_conditions_preserve_short_circuit_modes_and_pending_order() {
    let source = "concept Bad[value N:Integer] = evaluate(Missing)
        concept FalseAnd[value N:Integer] = evaluate(false) and evaluate(Bad[N])
        concept TrueOr[value N:Integer] = evaluate(true) or evaluate(Bad[N])
        concept FalseImplies[value N:Integer] = evaluate(false) implies evaluate(Bad[N])
        concept Negation[value N:Integer] = not evaluate(N>0)
        concept Invalid[value N:Integer] = evaluate(true) or true
        module Outer[value Flag:Boolean] {
            public concept And[value N:Integer] = evaluate(Flag) and evaluate(false)
            public concept Or[value N:Integer] = evaluate(Flag) or evaluate(true)
            public concept Implies[value N:Integer] = evaluate(Flag) implies evaluate(false)
            public alias A=And[1]; public alias O=Or[1]; public alias I=Implies[1]
        }
        module Test {public alias A=FalseAnd[1]; public alias O=TrueOr[1]; public alias I=FalseImplies[1]; public alias N=Negation[1]; public alias InvalidMode=Invalid[1]; public alias OpenA=Outer.A; public alias OpenO=Outer.O; public alias OpenI=Outer.I; public alias YesA=Outer[true].A; public alias YesO=Outer[true].O; public alias YesI=Outer[true].I; public alias NoA=Outer[false].A; public alias NoO=Outer[false].O; public alias NoI=Outer[false].I}";
    let names = [
        "A",
        "O",
        "I",
        "N",
        "InvalidMode",
        "OpenA",
        "OpenO",
        "OpenI",
        "YesA",
        "YesO",
        "YesI",
        "NoA",
        "NoO",
        "NoI",
    ];
    for reverse in [false, true] {
        program(source, |s, scope| {
            let mut order = names.to_vec();
            if reverse {
                order.reverse();
            }
            let mut cold = None;
            for _ in 0..2 {
                for name in &order {
                    let result = resolve(s, scope, name);
                    if *name == "InvalidMode" {
                        let error = result.unwrap_err();
                        assert_eq!(error.code, "E_CONSTANT_INVALID_VALUE");
                        assert_eq!(error.line, 6);
                    } else if name.starts_with("Open") {
                        assert!(s.store.contains_dependent(result.unwrap()));
                    } else {
                        let expected = matches!(*name, "O" | "I" | "YesO" | "NoO" | "NoI");
                        assert_eq!(
                            s.constant_value(result.unwrap()),
                            Some(&Constant::Boolean(expected)),
                            "{name}"
                        );
                    }
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert!(s.store.counters.retained_runs > 0);
            assert_eq!(
                s.store.counters.retained_concept_bodies,
                names.len() as u64,
                "each demanded body, including malformed-body validation, runs once"
            );
        });
    }
}

/// P3-007/P4-037: scalar evaluation stops after an earlier hard failure, so
/// collecting child concepts eagerly would be wrong. A pending operand instead
/// still allows the existing independent-operand validation to report its error.
#[test]
fn scalar_operands_do_not_eagerly_demand_later_concepts_after_a_hard_error() {
    let source = "concept Loop[value N:Integer] = evaluate(Loop[N])
        concept Early[value N:Integer] = evaluate((1+\"x\")==Loop[N])
        concept SumChain[value N:Integer] = evaluate(1+\"x\"+Loop[N]==0)
        concept Late[value N:Integer] = evaluate(Loop[N]==(1+\"x\"))
        module Outer[value Flag:Boolean] {
            public concept Unknown[value N:Integer] = evaluate(Flag)
            public concept Check[value N:Integer] = evaluate(Unknown[N]==(1+\"x\"))
            public alias Value=Check[1]
        }
        module Test {public alias First=Early[1]; public alias Chain=SumChain[1]; public alias Second=Late[1]; public alias Pending=Outer.Value; public alias Healthy=(true)}";
    // Cold isolated controls must not demand Loop at all, even if an error
    // aggregator could later hide that premature demand behind the first error.
    program(source, |s, scope| {
        for name in ["First", "Chain"] {
            assert_eq!(
                resolve(s, scope, name).unwrap_err().code,
                "E_CONSTANT_OPERAND_TYPE"
            );
        }
        assert_eq!(s.store.counters.retained_concept_bodies, 2);
        assert_eq!(s.store.counters.retained_concept_requests, 0);
    });
    for order in [
        ["First", "Chain", "Second", "Pending"],
        ["Pending", "Second", "Chain", "First"],
    ] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let error = resolve(s, scope, name).unwrap_err();
                    assert_eq!(
                        error.code,
                        if name == "Second" {
                            "E_CONCEPT_CYCLE"
                        } else {
                            "E_CONSTANT_OPERAND_TYPE"
                        },
                        "{name}"
                    );
                    assert_eq!(
                        error.line,
                        match name {
                            "First" => 2,
                            "Chain" => 3,
                            "Second" => 1,
                            "Pending" => 7,
                            _ => unreachable!(),
                        }
                    );
                    let healthy = resolve(s, scope, "Healthy").unwrap();
                    assert_eq!(s.constant_value(healthy), Some(&Constant::Boolean(true)));
                }
            }
            assert!(s.store.counters.retained_runs > 0);
        });
    }
}

/// P3-005/P3-007: earlier successful operands cannot lend permission to a later
/// closed failure. A local speculative default may reject softly despite having
/// a closed canonical cause; an omitted child default remains a hard application.
#[test]
fn boolean_supports_preserve_inner_permission_without_borrowed_causes() {
    for (formals, guard, soft) in [
        (
            "value K:Integer",
            "evaluate(K>0) and supports(Need[0])",
            false,
        ),
        (
            "value K:Integer,value Z:Integer=0",
            "evaluate(true) and supports(Need[Z])",
            true,
        ),
        (
            "value K:Integer",
            "evaluate(K>0) and supports(Need[])",
            false,
        ),
    ] {
        let source = format!("module Need[value N:Integer=0] requires evaluate(N>0) {{}}
            module Parent[value N:Integer] {{public alias Result=Integer}}
            specialize[{formals}] module Parent[K] requires {guard} {{public alias Result=Text}}
            module Test {{public alias One=Parent[1].Result; public alias Zero=Parent[0].Result; public alias Expected=Integer}}"
        );
        for order in [["One", "Zero"], ["Zero", "One"]] {
            program(&source, |s, scope| {
                let expected = resolve(s, scope, "Expected").unwrap();
                let mut cold = None;
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(s, scope, name);
                        if soft || name == "Zero" {
                            assert_eq!(result.unwrap(), expected);
                        } else {
                            let error = result.unwrap_err();
                            assert_eq!(error.code, "E_TEMPLATE_REQUIREMENT");
                            assert_eq!(error.line, 3);
                        }
                    }
                    if let Some(before) = cold {
                        assert_eq!(work(s), before);
                    }
                    cold = Some(work(s));
                }
                assert!(s.store.counters.retained_boolean_operands > 0);
                assert_eq!(s.store.counters.retained_fallback_requirements, 1);
            });
        }
    }
}
