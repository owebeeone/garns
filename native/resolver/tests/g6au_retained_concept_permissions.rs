//! I5 selection validation and the explicit evaluate/support permission boundary.
mod support;

use garns_resolver::templates::Session;
use garns_values::Constant;
use support::{program, resolve};

fn work(s: &Session<'_>) -> [u64; 12] {
    let c = &s.store.counters;
    [
        c.retained_runs,
        c.retained_tasks,
        c.retained_polls,
        c.retained_requests,
        c.retained_concept_bodies,
        c.retained_concept_requests,
        c.retained_defaults,
        c.retained_admissions,
        c.retained_replays,
        c.retained_guards,
        c.retained_entry_requirements,
        c.retained_fallback_requirements,
    ]
}

/// P3-005/P3-007: measured accepted-I4 behavior: evaluate does not introduce a
/// speculative rejection boundary. Supports may reject a failed application from
/// a captured or local-default input, while literal and omitted-default uses stay hard.
#[test]
fn failed_concept_requirements_keep_evaluate_and_supports_permissions_separate() {
    let modes = ["evaluate", "supports"];
    let arguments = [
        ("K", "value K:Integer"),
        ("0", "value K:Integer"),
        ("Z", "value K:Integer,value Z:Integer=0"),
        ("", "value K:Integer"),
    ];
    let mut source =
        String::from("concept Need[value N:Integer=0] requires evaluate(N>0) = evaluate(true)\n");
    for (mode_index, mode) in modes.into_iter().enumerate() {
        for (argument_index, (argument, formals)) in arguments.into_iter().enumerate() {
            let index = mode_index * 4 + argument_index;
            source.push_str(&format!("module Parent{index}[value N:Integer] {{public alias Result=Integer}}\nspecialize[{formals}] module Parent{index}[K] requires {mode}(Need[{argument}]) {{public alias Result=Text}}\n"));
        }
    }
    source.push_str("module Test {public alias Expected=Integer; ");
    for index in 0..8 {
        source.push_str(&format!(
            "public alias Query{index}=Parent{index}[0].Result; "
        ));
    }
    source.push('}');
    for reverse in [false, true] {
        program(&source, |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            let mut order: Vec<_> = (0..8).collect();
            if reverse {
                order.reverse();
            }
            let mut cold = None;
            for _ in 0..2 {
                for &index in &order {
                    let result = resolve(s, scope, &format!("Query{index}"));
                    if matches!(index, 4 | 6) {
                        assert_eq!(result.unwrap(), expected, "query {index}");
                    } else {
                        let error = result.unwrap_err();
                        assert_eq!(error.code, "E_TEMPLATE_REQUIREMENT", "query {index}");
                        assert_eq!(error.line, 3 + 2 * index);
                        assert_eq!(error.column, if index == 2 { 87 } else { 69 });
                    }
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert_eq!(
                s.store.counters.retained_concept_bodies, 0,
                "a false requirement cannot enter Need's body"
            );
            assert_eq!(s.store.counters.retained_concept_requests, 8);
            assert_eq!(s.store.counters.retained_fallback_requirements, 1);
        });
    }
}

/// P3-007/P3-193/P3-218: concept candidates use the approved D24 validation
/// order. Accepted I4 incorrectly skipped MissingDefault after Bad's captured
/// admission failed; this is the same already-repaired module-case invariant.
#[test]
fn concept_candidates_keep_defaults_replay_and_independent_failures_ordered() {
    for independent_failure in [false, true] {
        let extra = if independent_failure {
            ",value Extra:Integer=MissingDefault"
        } else {
            ""
        };
        let source = format!("concept Pick[value A,value B] = evaluate(false)
            specialize[value K:Integer,value Next:Integer=K+1{extra}] concept Pick[K,K+1] = evaluate(Next>0)
            module Test {{public alias Good=Pick[1,2]; public alias Replay=Pick[1,3]; public alias Bad=Pick[false,1]}}"
        );
        for order in [["Good", "Replay", "Bad"], ["Bad", "Replay", "Good"]] {
            program(&source, |s, scope| {
                let mut cold = None;
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(s, scope, name);
                        if independent_failure {
                            let error = result.unwrap_err();
                            assert_eq!(error.code, "E_NAME", "{name}");
                            assert!(error.message.contains("MissingDefault"));
                            assert_eq!(error.line, 2);
                        } else {
                            assert_eq!(
                                s.constant_value(result.unwrap()),
                                Some(&Constant::Boolean(name == "Good")),
                                "{name}"
                            );
                        }
                    }
                    if let Some(before) = cold {
                        assert_eq!(work(s), before);
                    }
                    cold = Some(work(s));
                }
                assert_eq!(
                    s.store.counters.retained_concept_bodies,
                    if independent_failure { 0 } else { 3 }
                );
                assert_eq!(
                    s.store.counters.retained_defaults,
                    if independent_failure { 5 } else { 2 }
                );
            });
        }
    }
}

/// P3-005/P3-006: every completed concept value has fixed Boolean type, even
/// when its value comes from an input. Downstream arithmetic cannot borrow the
/// input's Type facet and turn the same invalid Boolean operation into rejection.
#[test]
fn concept_results_do_not_lend_input_type_permission_to_arithmetic() {
    for body in ["evaluate(B)", "not evaluate(B)"] {
        let source = format!("concept C[value B:Boolean] = {body}
            module Parent[value B:Boolean] {{public alias Result=Integer}}
            specialize[value K:Boolean] module Parent[K] requires evaluate(C[K]+1>0) {{public alias Result=Text}}
            module Test {{public alias Yes=Parent[true].Result; public alias No=Parent[false].Result}}"
        );
        for order in [["Yes", "No"], ["No", "Yes"]] {
            program(&source, |s, scope| {
                let mut cold = None;
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(s, scope, name).unwrap_err();
                        assert_eq!(error.code, "E_CONSTANT_OPERAND_TYPE", "{body} {name}");
                        assert_eq!(error.line, 3);
                    }
                    if let Some(before) = cold {
                        assert_eq!(work(s), before);
                    }
                    cold = Some(work(s));
                }
                assert_eq!(s.store.counters.retained_concept_bodies, 2);
            });
        }
    }
}

/// P3-007/P4-037: child argument admission retains the authored argument site,
/// including a captured value or a local-default variable. Accepted I4 locates
/// these at K/Z, distinct from requirement failure's application bracket.
#[test]
fn failed_concept_argument_admission_preserves_the_argument_origin() {
    let source = concat!(
        "concept Need[value N:Integer=0] = evaluate(true)\n",
        "module EvaluateCaptured[value N] {public alias Result=Integer}\n",
        "specialize[value K] module EvaluateCaptured[K] requires evaluate(Need[K]) {public alias Result=Text}\n",
        "module EvaluateLocal[value N] {public alias Result=Integer}\n",
        "specialize[value K,value Z=\"x\"] module EvaluateLocal[K] requires evaluate(Need[Z]) {public alias Result=Text}\n",
        "module Test {public alias Captured=EvaluateCaptured[\"x\"].Result; public alias Local=EvaluateLocal[\"x\"].Result}\n",
    );
    for order in [["Captured", "Local"], ["Local", "Captured"]] {
        program(source, |s, scope| {
            let mut cold = None;
            for _ in 0..2 {
                for name in order {
                    let error = resolve(s, scope, name).unwrap_err();
                    assert_eq!(error.code, "E_CONSTANT_OPERAND_TYPE");
                    assert_eq!(
                        (error.line, error.column),
                        if name == "Captured" { (3, 71) } else { (5, 80) }
                    );
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert!(s.store.counters.retained_runs > 0);
            assert_eq!(s.store.counters.retained_concept_bodies, 0);
        });
    }
}

/// P3-007/P3-191/P4-037: required candidate siblings are collected even when
/// another concept guard is Pending. These are independent guards, not operands
/// whose scalar/Boolean evaluation order would authorize short circuiting.
#[test]
fn pending_concept_candidate_does_not_hide_an_independent_sibling_error() {
    for guards in [["Waiting[K]", "Bad[K]"], ["Bad[K]", "Waiting[K]"]] {
        let source = format!(
            "module Outer[value Flag:Boolean] {{\n\
             public concept Waiting[value N:Integer] = evaluate(Flag)\n\
             public concept Bad[value N:Integer] = evaluate(MissingIndependent)\n\
             public concept Pick[value N:Integer] = evaluate(MissingPrimaryBody)\n\
             specialize[value K:Integer] concept Pick[K] requires evaluate({}) = evaluate(MissingCandidateBody)\n\
             specialize[value K:Integer] concept Pick[K] requires evaluate({}) = evaluate(MissingCandidateBody)\n\
             public alias Result=Pick[1]\n}}\n\
             module Test {{public alias Open=Outer.Result; public alias Yes=Outer[true].Result; public alias No=Outer[false].Result}}",
            guards[0], guards[1]
        );
        for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
            program(&source, |s, scope| {
                let mut cold = None;
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(s, scope, name).unwrap_err();
                        assert_eq!(error.code, "E_NAME");
                        assert_eq!((error.line, error.column), (3, 48));
                        assert!(error.message.contains("MissingIndependent"));
                    }
                    if let Some(before) = cold {
                        assert_eq!(work(s), before);
                    }
                    cold = Some(work(s));
                }
                assert_eq!(s.store.counters.retained_runs, 3);
                assert_eq!(s.store.counters.retained_concept_requests, 6);
                assert_eq!(s.store.counters.retained_guards, 6);
                assert_eq!(s.store.counters.retained_concept_bodies, 6);
            });
        }
    }
}
