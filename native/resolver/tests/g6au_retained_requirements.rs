//! Atomic primary requirements: entry ordering, fallback-only local requirements,
//! pending selection and caller-specific causes of cached requirement outcomes.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

fn requirement_work(session: &Session<'_>, entry: u64, fallback: u64) {
    assert!(session.store.counters.retained_tasks > 0);
    assert_eq!(session.store.counters.retained_entry_requirements, entry);
    assert_eq!(
        session.store.counters.retained_fallback_requirements,
        fallback
    );
}

/// P3-004/P3-007: a decisive entry failure precedes every candidate and fallback
/// obligation. Later bad defaults and guards must not replace that first failure.
#[test]
fn entry_false_or_error_stops_before_candidates_and_local_requirement() {
    for (entry, code, message) in [
        ("false", "E_TEMPLATE_REQUIREMENT", "family requirement"),
        ("MissingEntry", "E_NAME", "MissingEntry"),
    ] {
        let source = format!(
            "module Pick[value N:Integer] requires all evaluate({entry}) requires evaluate(MissingLocal) {{}}
            specialize[value K:Integer, value Next:Integer = MissingDefault]
                module Pick[K] requires evaluate(MissingCandidateGuard) {{}}
            module Test {{
                public alias First = Pick[1]
                public alias Second = Pick[1]
            }}"
        );
        for order in [["First", "Second"], ["Second", "First"]] {
            program(&source, |session, scope| {
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(session, scope, name).unwrap_err();
                        assert_eq!(error.code, code);
                        assert!(error.message.contains(message), "{error:?}");
                        let line = if entry == "MissingEntry" {
                            1
                        } else if name == "First" {
                            5
                        } else {
                            6
                        };
                        assert_eq!(error.line, line, "{name}: {error:?}");
                    }
                }
                assert_eq!(session.store.counters.retained_defaults, 0);
                assert_eq!(session.store.counters.retained_guards, 0);
                assert_eq!(session.store.counters.selection_candidates, 0);
                requirement_work(session, 1, 0);
            });
        }
    }
}

/// P3-007/P3-191: unknown entry is not a reason to skip a required independent
/// candidate default. A closed-false entry still stops before that default.
#[test]
fn unknown_entry_keeps_independent_candidate_validation_required() {
    let source = "module Outer[value Flag:Boolean] {
            public module Pick[value N:Integer] requires all evaluate(Flag) {}
            specialize[value K:Integer, value Next:Integer = MissingDefault] module Pick[K] {}
            public alias Result = Pick[1]
        }
        module Test {
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
        }";
    for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
        program(source, |session, scope| {
            for _ in 0..2 {
                for name in order {
                    let error = resolve(session, scope, name).unwrap_err();
                    if name == "No" {
                        assert_eq!(error.code, "E_TEMPLATE_REQUIREMENT");
                    } else {
                        assert_eq!(error.code, "E_NAME");
                        assert!(error.message.contains("MissingDefault"));
                        assert_eq!(error.line, 3);
                    }
                }
            }
            requirement_work(session, 3, 0);
            assert_eq!(session.store.counters.retained_defaults, 2);
        });
    }
}

/// P3-007/P3-191: an unknown entry retains the valid candidate's completed work
/// but cannot enter its body; binding later selects or reports the entry failure.
#[test]
fn unknown_entry_cannot_publish_a_viable_candidate_body() {
    let source = "module Outer[value Flag:Boolean] {
            public module Pick[value N:Integer] requires all evaluate(Flag) requires evaluate(MissingLocal) {}
            specialize[value K:Integer, value Next:Integer = K + 1]
                module Pick[K] {public alias Result = Next}
            public alias Result = Pick[1].Result
        }
        module Test {
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
            public alias Expected = 2
        }";
    for order in [
        ["Open", "Yes", "No", "Open", "No", "Yes"],
        ["No", "Yes", "Open", "Yes", "No", "Open"],
    ] {
        program(source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            let outcomes: Vec<_> = order
                .into_iter()
                .map(|name| (name, resolve(session, scope, name)))
                .collect();
            for (name, result) in outcomes {
                match name {
                    "Open" => assert!(session.store.contains_dependent(result.unwrap())),
                    "Yes" => assert_eq!(result.unwrap(), expected),
                    "No" => assert_eq!(result.unwrap_err().code, "E_TEMPLATE_REQUIREMENT"),
                    _ => unreachable!(),
                }
            }
            requirement_work(session, 3, 0);
            assert_eq!(session.store.counters.retained_defaults, 2);
        });
    }
}

/// P3-004/P3-191: a selected, ambiguous, failed or still-pending candidate outcome
/// precedes the fallback-local requirement, whose missing name must stay dormant.
#[test]
fn candidate_outcomes_bypass_the_fallback_local_requirement() {
    for (candidates, outcome) in [
        (
            "specialize[type T] module Pick[T] {public alias Result = Text}",
            "winner",
        ),
        (
            "specialize[type T] module Pick[T] requires evaluate(true) {}
          specialize[type T] module Pick[T] requires not evaluate(false) {}",
            "ambiguous",
        ),
        (
            "specialize[type T, value Next:Integer = MissingDefault] module Pick[T] {}",
            "hard",
        ),
        (
            "specialize[type T] module Pick[T] requires evaluate(Flag) {public alias Result = Text}",
            "pending",
        ),
    ] {
        let source = format!(
            "module Outer[value Flag:Boolean] {{
                public module Pick[type T] requires evaluate(MissingLocal) {{}}
                {candidates}
                public alias Result = Pick[Integer].Result
            }}
            module Test {{public alias First = Outer.Result; public alias Second = Outer.Result}}"
        );
        for order in [["First", "Second"], ["Second", "First"]] {
            program(&source, |session, scope| {
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(session, scope, name);
                        match outcome {
                            "winner" => assert!(!session.store.contains_dependent(result.unwrap())),
                            "pending" => assert!(session.store.contains_dependent(result.unwrap())),
                            "ambiguous" => {
                                assert_eq!(result.unwrap_err().code, "E_SPECIALIZATION_AMBIGUOUS")
                            }
                            "hard" => {
                                let error = result.unwrap_err();
                                assert_eq!(error.code, "E_NAME");
                                assert!(error.message.contains("MissingDefault"));
                            }
                            _ => unreachable!(),
                        }
                    }
                }
                requirement_work(session, 0, 0);
                assert_eq!(
                    session.store.counters.selection_candidates,
                    if outcome == "ambiguous" { 2 } else { 1 }
                );
            });
        }
    }
}

/// P3-004/P3-242 / D19: registered-candidate exhaustion includes false primary
/// fallback; primary-only failure remains distinct, and a declaration has no body
/// whose local requirement can be evaluated as a fallback.
#[test]
fn exhaustion_distinguishes_registered_candidates_primary_only_and_declaration_only() {
    for (primary, candidates, code) in [
        (
            "module Pick[value N:Integer] requires evaluate(false) {}",
            "specialize[value K:Integer] module Pick[K] requires evaluate(K > 0) {}",
            "E_NO_SPECIALIZATION",
        ),
        (
            "module Pick[value N:Integer] requires evaluate(false) {}",
            "",
            "E_TEMPLATE_REQUIREMENT",
        ),
        (
            "module Pick[value N:Integer] requires evaluate(MissingLocal);",
            "specialize[value K:Integer] module Pick[K] requires evaluate(K > 0) {}",
            "E_NO_SPECIALIZATION",
        ),
    ] {
        let source = format!(
            "{primary}\n{candidates}\nmodule Test {{\npublic alias First = Pick[0]\npublic alias Second = Pick[0]\n}}"
        );
        for order in [["First", "Second"], ["Second", "First"]] {
            program(&source, |session, scope| {
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(session, scope, name).unwrap_err();
                        assert_eq!(error.code, code, "{error:?}");
                        assert!(!error.message.contains("MissingLocal"));
                        assert_eq!(error.line, if name == "First" { 4 } else { 5 }, "{error:?}");
                    }
                }
                requirement_work(session, 0, u64::from(!primary.ends_with(';')));
                assert_eq!(
                    session.store.counters.retained_guards,
                    u64::from(!candidates.is_empty())
                );
            });
        }
    }
}

/// P3-004/P3-191/P3-242: exhausted candidates defer an unknown eligible primary
/// requirement, then recheck true and false without treating pending as success.
#[test]
fn unknown_fallback_requirement_rechecks_true_and_false_bindings() {
    for registered in [false, true] {
        let candidates = if registered {
            "specialize[value K:Integer] module Pick[K] requires evaluate(K > 0) {public alias Result = Text}"
        } else {
            ""
        };
        let source = format!("module Outer[value Flag:Boolean] {{
            public module Pick[value N:Integer] requires evaluate(Flag) {{public alias Result = Integer}}
            {candidates}
            public alias Result = Pick[0].Result
        }}
        module Test {{
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
            public alias Expected = Integer
        }}");
        for order in [
            ["Open", "Yes", "No", "Open", "No", "Yes"],
            ["No", "Yes", "Open", "Yes", "No", "Open"],
        ] {
            program(&source, |session, scope| {
                let expected = resolve(session, scope, "Expected").unwrap();
                let outcomes: Vec<_> = order
                    .into_iter()
                    .map(|name| (name, resolve(session, scope, name)))
                    .collect();
                for (name, result) in outcomes {
                    match name {
                        "Open" => assert!(session.store.contains_dependent(result.unwrap())),
                        "Yes" => assert_eq!(result.unwrap(), expected),
                        "No" => assert_eq!(
                            result.unwrap_err().code,
                            if registered {
                                "E_NO_SPECIALIZATION"
                            } else {
                                "E_TEMPLATE_REQUIREMENT"
                            }
                        ),
                        _ => unreachable!(),
                    }
                }
                requirement_work(session, 0, 3);
                assert_eq!(
                    session.store.counters.retained_guards,
                    if registered { 3 } else { 0 }
                );
            });
        }
    }
}

/// P3-005: an earlier true family requirement cannot lend its dependence to a
/// later closed-false local requirement. A genuinely false entry can reject softly.
#[test]
fn closed_local_failure_cannot_borrow_an_earlier_true_entry_cause() {
    let source = "module Pick[value N:Integer] requires all evaluate(N > 0) requires evaluate(false) {}
        module Choose[value X:Integer] {public alias Result = Integer}
        specialize[value X:Integer] module Choose[X] requires supports(Pick[X]) {public alias Result = Text}
        module Test {
            public alias Soft = Choose[-1].Result
            public alias Hard = Choose[1].Result
            public alias Direct = Pick[1]
            public alias Expected = Integer
        }";
    for order in [["Soft", "Hard", "Direct"], ["Direct", "Hard", "Soft"]] {
        program(source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    if name == "Soft" {
                        assert_eq!(resolve(session, scope, name).unwrap(), expected);
                    } else {
                        assert_eq!(
                            resolve(session, scope, name).unwrap_err().code,
                            "E_TEMPLATE_REQUIREMENT"
                        );
                    }
                }
            }
            requirement_work(session, 2, 1);
            // I4 consumes canonical sets directly, including the empty closed
            // cause; legacy Evidence instantiation is no longer this route.
            assert!(session.store.counters.retained_set_node_visits > 0);
            assert!(session.store.counters.retained_set_conversions > 0);
        });
    }
}

/// P3-005/P3-007: an independent hard candidate default uses its own failure
/// cause, even after an entry requirement succeeded using the caller's argument.
#[test]
fn hard_candidate_failure_does_not_borrow_a_successful_entry_cause() {
    let source = "module Pick[value N:Integer] requires all evaluate(N > 0) {}
        specialize[value K:Integer, value Next:Integer = MissingDefault] module Pick[K] {}
        module Choose[value X:Integer] {public alias Result = Integer}
        specialize[value X:Integer] module Choose[X] requires supports(Pick[X]) {public alias Result = Text}
        module Test {public alias Probe = Choose[1].Result; public alias Direct = Pick[1]}";
    for order in [["Probe", "Direct"], ["Direct", "Probe"]] {
        program(source, |session, scope| {
            for _ in 0..2 {
                for name in order {
                    let error = resolve(session, scope, name).unwrap_err();
                    assert_eq!(error.code, "E_NAME");
                    assert!(error.message.contains("MissingDefault"));
                    assert_eq!(error.line, 2);
                }
            }
            requirement_work(session, 1, 0);
            assert_eq!(session.store.counters.retained_defaults, 1);
        });
    }
}

/// P3-004/P3-191: unknown entry cannot establish ambiguity between otherwise
/// viable candidates. True entry reveals the tie; false entry stops before it.
#[test]
fn unknown_entry_defers_ambiguity_until_its_binding_is_known() {
    let source = "module Outer[value Flag:Boolean] {
            public module Pick[type T] requires all evaluate(Flag) {}
            specialize[type T] module Pick[T] requires evaluate(true) {public alias Result = Text}
            specialize[type T] module Pick[T] requires not evaluate(false) {public alias Result = Boolean}
            public alias Result = Pick[Integer].Result
        }
        module Test {
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
        }";
    for order in [
        ["Open", "Yes", "No", "Open", "No", "Yes"],
        ["No", "Yes", "Open", "Yes", "No", "Open"],
    ] {
        program(source, |session, scope| {
            let outcomes: Vec<_> = order
                .into_iter()
                .map(|name| (name, resolve(session, scope, name)))
                .collect();
            for (name, result) in outcomes {
                match name {
                    "Open" => assert!(session.store.contains_dependent(result.unwrap())),
                    "Yes" => assert_eq!(result.unwrap_err().code, "E_SPECIALIZATION_AMBIGUOUS"),
                    "No" => assert_eq!(result.unwrap_err().code, "E_TEMPLATE_REQUIREMENT"),
                    _ => unreachable!(),
                }
            }
            requirement_work(session, 3, 0);
            assert_eq!(session.store.counters.retained_guards, 4);
        });
    }
}

/// P3-005/P3-242 / D19: exhaustion uses both the candidate rejection witness
/// and the false primary requirement. Either actual may change the outcome; a
/// literal consumer of the identical cached application remains hard.
#[test]
fn exhaustion_projects_both_rejection_and_primary_causes_without_rerunning() {
    let source = "module Pick[value A:Integer, value B:Integer] requires evaluate(B > 0) {}
        specialize[value X:Integer, value Y:Integer] module Pick[X, Y] requires evaluate(X > 0) {}
        module ByCandidate[value N:Integer] {public alias Result = Integer}
        specialize[value N:Integer] module ByCandidate[N] requires supports(Pick[N, 0]) {public alias Result = Text}
        module ByPrimary[value N:Integer] {public alias Result = Integer}
        specialize[value N:Integer] module ByPrimary[N] requires supports(Pick[0, N]) {public alias Result = Text}
        module Closed[value N:Integer] {public alias Result = Integer}
        specialize[value N:Integer] module Closed[N] requires supports(Pick[0, 0]) {public alias Result = Text}
        module Test {
            public alias CandidateSoft = ByCandidate[0].Result
            public alias PrimarySoft = ByPrimary[0].Result
            public alias Hard = Closed[0].Result
            public alias Direct = Pick[0, 0]
            public alias Expected = Integer
        }";
    for order in [
        ["CandidateSoft", "PrimarySoft", "Hard", "Direct"],
        ["Direct", "Hard", "PrimarySoft", "CandidateSoft"],
    ] {
        program(source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    if matches!(name, "CandidateSoft" | "PrimarySoft") {
                        assert_eq!(resolve(session, scope, name).unwrap(), expected, "{name}");
                    } else {
                        assert_eq!(
                            resolve(session, scope, name).unwrap_err().code,
                            "E_NO_SPECIALIZATION"
                        );
                    }
                }
            }
            requirement_work(session, 0, 1);
            // I3 also retains the three distinct support parents. Pick's two
            // admissions and one candidate guard still execute only once.
            assert_eq!(session.store.counters.retained_admissions, 2 + 3);
            assert_eq!(session.store.counters.retained_guards, 1 + 3);
            assert_eq!(session.store.counters.retained_supports, 3);
            assert_eq!(session.store.counters.retained_child_requests, 3);
            // Both canonical witness sets reach their distinct caller inputs.
            assert!(session.store.counters.support_rebase_slots > 0);
            assert!(session.store.counters.retained_set_node_visits > 0);
        });
    }
}

/// P3-004/P3-191/P3-242: unknown entry still reaches an eligible fallback's
/// independent local failure. Only a true local result leaves that entry pending;
/// a candidate that is itself pending is covered separately and bypasses fallback.
#[test]
fn unknown_entry_keeps_reached_fallback_failures_and_defers_local_success() {
    for registered in [false, true] {
        for local in ["false", "MissingLocal", "true"] {
            let candidates = if registered {
                "specialize[value K:Integer] module Pick[K] requires evaluate(K > 0) {}"
            } else {
                ""
            };
            let source = format!(
                "module Outer[value Flag:Boolean] {{
                    public module Pick[value N:Integer] requires all evaluate(Flag) requires evaluate({local}) {{public alias Result = Integer}}
                    {candidates}
                    public alias Result = Pick[0].Result
                }}
                module Test {{
                    public alias Open = Outer.Result
                    public alias Yes = Outer[true].Result
                    public alias No = Outer[false].Result
                    public alias Expected = Integer
                }}"
            );
            for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
                program(&source, |session, scope| {
                    let expected = resolve(session, scope, "Expected").unwrap();
                    for _ in 0..2 {
                        for name in order {
                            let result = resolve(session, scope, name);
                            if name == "No" {
                                assert_eq!(result.unwrap_err().code, "E_TEMPLATE_REQUIREMENT");
                            } else if local == "MissingLocal" {
                                let error = result.unwrap_err();
                                assert_eq!(error.code, "E_NAME");
                                assert!(error.message.contains("MissingLocal"));
                                assert_eq!(error.line, 2);
                            } else if local == "false" {
                                assert_eq!(
                                    result.unwrap_err().code,
                                    if registered {
                                        "E_NO_SPECIALIZATION"
                                    } else {
                                        "E_TEMPLATE_REQUIREMENT"
                                    }
                                );
                            } else if name == "Open" {
                                assert!(session.store.contains_dependent(result.unwrap()));
                            } else {
                                assert_eq!(result.unwrap(), expected);
                            }
                        }
                    }
                    requirement_work(session, 3, 2);
                    assert_eq!(
                        session.store.counters.retained_guards,
                        if registered { 2 } else { 0 }
                    );
                });
            }
        }
    }
}
