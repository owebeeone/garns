//! One positive application-support guard with an atomic I2 child selection.
//! Outer member consumers remain legacy and consume the migrated child's proof.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

fn migrated(session: &Session<'_>, roots: u64, supports: u64) {
    assert_eq!(
        session.store.counters.retained_runs, roots,
        "nested selection must share its parent's driver"
    );
    assert_eq!(session.store.counters.retained_supports, supports);
    assert_eq!(session.store.counters.retained_child_requests, supports);
}

/// P3-005/P3-007: direct selection already worked; a successful guard's causal
/// consumer previously failed because its positive interface proof was unavailable.
#[test]
fn successful_application_support_has_a_proof_for_a_legacy_causal_consumer() {
    let source = "module Need[value N:Integer] requires evaluate(N > 0) {}
        module Choose[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Choose[K] requires supports(Need[K]) {public alias Result = Text}
        module Outer[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Outer[K] requires supports(Choose[K].Result) {public alias Result = Text}
        module Test {
            public alias Direct = Choose[1].Result
            public alias Consumer = Outer[1].Result
            public alias Expected = Text
        }";
    for order in [["Direct", "Consumer"], ["Consumer", "Direct"]] {
        program(source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    assert_eq!(resolve(session, scope, name).unwrap(), expected, "{name}");
                }
            }
            migrated(session, 1, 1);
        });
    }
}

fn successful_guard_cause(condition: &str, argument: &str, primary_member: bool, soft: bool) {
    let member = if primary_member {
        "public alias Missing = Integer"
    } else {
        ""
    };
    let source = format!(
        "module Leaf[value N:Integer] requires evaluate({condition}) {{}}
        module Mid[value N:Integer] {{{member}}}
        specialize[value K:Integer] module Mid[K] requires supports(Leaf[{argument}]) {{}}
        module Probe[value X:Integer] {{public alias Result = Integer}}
        specialize[value X:Integer] module Probe[X] requires supports(Mid[X].Missing) {{public alias Result = Text}}
        module Test {{
            public alias Consumer = Probe[1].Result
            public alias Direct = Mid[1].Missing
            public alias Expected = Integer
        }}"
    );
    for order in [["Consumer", "Direct"], ["Direct", "Consumer"]] {
        program(&source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = resolve(session, scope, name);
                    if name == "Consumer" && soft {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert_eq!(result.unwrap_err().code, "E_MEMBER", "{name}");
                    }
                }
            }
            migrated(session, 1, 1);
            assert_eq!(session.store.counters.retained_fallback_requirements, 1);
            assert!(session.store.counters.recipe_instantiations > 0);
        });
    }
}

/// P3-005/P3-006: successful validity of Leaf must not borrow an unused payload.
#[test]
fn invariant_child_success_does_not_lend_an_unused_value_cause() {
    successful_guard_cause("true", "K", false, false);
}

/// P3-005: changing the supplied value can select the primary with Missing,
/// so this true child requirement supplies an actual value-dependent cause.
#[test]
fn dependent_child_success_supplies_its_needed_value_cause() {
    successful_guard_cause("N > 0", "K", true, true);
}

/// P3-005/P3-006: a written child argument keeps its cause closed, even when an
/// enclosing candidate has an unrelated supplied argument with the same value.
#[test]
fn written_child_argument_does_not_borrow_the_parents_value_cause() {
    successful_guard_cause("N > 0", "1", true, false);
}

/// P3-191: a child selection's unresolved requirement remains pending at its
/// parent guard and is reconsidered for each later enclosing environment.
#[test]
fn child_pending_requirement_rechecks_in_each_outer_environment() {
    let source = "module Outer[value Flag:Boolean] {
            public module Child[value N:Integer] requires all evaluate(Flag) {}
            public module Parent[value N:Integer] {public alias Result = Integer}
            specialize[value K:Integer] module Parent[K] requires supports(Child[K]) {public alias Result = Text}
            public alias Result = Parent[1].Result
        }
        module Test {
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
            public alias TextType = Text
            public alias IntegerType = Integer
        }";
    for order in [
        ["Open", "Yes", "No", "Open", "No", "Yes"],
        ["No", "Yes", "Open", "Yes", "No", "Open"],
    ] {
        program(source, |session, scope| {
            let text = resolve(session, scope, "TextType").unwrap();
            let integer = resolve(session, scope, "IntegerType").unwrap();
            let results: Vec<_> = order
                .into_iter()
                .map(|name| (name, resolve(session, scope, name)))
                .collect();
            for (name, result) in results {
                match name {
                    "Open" => assert!(session.store.contains_dependent(result.unwrap())),
                    "Yes" => assert_eq!(result.unwrap(), text),
                    "No" => assert_eq!(result.unwrap(), integer),
                    _ => unreachable!(),
                }
            }
            migrated(session, 3, 3);
            assert_eq!(session.store.counters.retained_entry_requirements, 3);
        });
    }
}

/// P3-005/P3-007: the same child failure can reject a dependent parent guard,
/// while a written child argument and a direct child application remain hard.
#[test]
fn child_success_false_and_closed_failure_keep_their_caller_boundaries() {
    let source = "module Need[value N:Integer] requires evaluate(N > 0) {}
        module Choose[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Choose[K] requires supports(Need[K]) {public alias Result = Text}
        module Closed[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Closed[K] requires supports(Need[-1]) {public alias Result = Text}
        module Test {
            public alias Good = Choose[1].Result
            public alias Bad = Choose[-1].Result
            public alias ClosedFailure = Closed[1].Result
            public alias DirectFailure = Need[-1]
            public alias TextType = Text
            public alias IntegerType = Integer
        }";
    for order in [
        ["Good", "Bad", "ClosedFailure", "DirectFailure"],
        ["DirectFailure", "ClosedFailure", "Bad", "Good"],
    ] {
        program(source, |session, scope| {
            let text = resolve(session, scope, "TextType").unwrap();
            let integer = resolve(session, scope, "IntegerType").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = resolve(session, scope, name);
                    match name {
                        "Good" => assert_eq!(result.unwrap(), text),
                        "Bad" => assert_eq!(result.unwrap(), integer),
                        _ => {
                            let error = result.unwrap_err();
                            assert_eq!(error.code, "E_TEMPLATE_REQUIREMENT");
                            assert_eq!(error.line, if name == "ClosedFailure" { 5 } else { 10 });
                        }
                    }
                }
            }
            assert_eq!(session.store.counters.retained_fallback_requirements, 2);
            migrated(session, if order[0] == "DirectFailure" { 4 } else { 3 }, 3);
        });
    }
}

/// P3-005/P3-007: separate parents share an identical child instance, while
/// different child actuals receive separate authoritative requirement outcomes.
#[test]
fn different_parents_share_identical_children_and_separate_distinct_actuals() {
    let source = "module Need[value N:Integer] requires all evaluate(N >= 0) requires evaluate(N >= 0) {}
        module First[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module First[K] requires supports(Need[K]) {public alias Result = Text}
        module Second[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Second[K] requires supports(Need[K]) {public alias Result = Text}
        module Test {
            public alias First1 = First[1].Result
            public alias Second1 = Second[1].Result
            public alias First2 = First[2].Result
            public alias Second2 = Second[2].Result
            public alias Expected = Text
        }";
    for order in [
        ["First1", "Second1", "First2", "Second2"],
        ["Second2", "First2", "Second1", "First1"],
    ] {
        program(source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            let mut seen = [false; 2];
            for _ in 0..2 {
                for name in order {
                    assert_eq!(resolve(session, scope, name).unwrap(), expected);
                    seen[usize::from(name.ends_with('2'))] = true;
                    let children = seen.into_iter().filter(|seen| *seen).count() as u64;
                    assert_eq!(session.store.counters.retained_entry_requirements, children);
                    assert_eq!(
                        session.store.counters.retained_fallback_requirements,
                        children
                    );
                }
            }
            migrated(session, 4, 4);
        });
    }
}

/// P3-007/P3-191: pending child entry does not abandon the child's independent
/// required default. Its hard failure must survive the enclosing supports boundary.
#[test]
fn child_pending_entry_does_not_hide_an_independent_default_failure() {
    let source = "module Outer[value Flag:Boolean] {
            public module Child[value N:Integer] requires all evaluate(Flag) {}
            specialize[value K:Integer, value Next:Integer = MissingDefault] module Child[K] {}
            public module Parent[value N:Integer] {public alias Result = Integer}
            specialize[value K:Integer] module Parent[K] requires supports(Child[K]) {public alias Result = Text}
            public alias Result = Parent[1].Result
        }
        module Test {
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
            public alias IntegerType = Integer
        }";
    for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
        program(source, |session, scope| {
            let integer = resolve(session, scope, "IntegerType").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = resolve(session, scope, name);
                    if name == "No" {
                        assert_eq!(result.unwrap(), integer);
                    } else {
                        let error = result.unwrap_err();
                        assert_eq!(error.code, "E_NAME");
                        assert!(error.message.contains("MissingDefault"));
                        assert_eq!(error.line, 3);
                    }
                }
            }
            migrated(session, 3, 3);
            assert_eq!(session.store.counters.retained_defaults, 2);
        });
    }
}

/// P3-005/P3-010: child ambiguity is always hard, even for an argument-dependent
/// support application. A later unrelated query must still resolve normally.
#[test]
fn child_ambiguity_stays_hard_and_does_not_poison_later_queries() {
    let source = "module Child[value N:Integer] {}
        specialize[value K:Integer] module Child[K] requires evaluate(true) {}
        specialize[value K:Integer] module Child[K] requires not evaluate(false) {}
        module Parent[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Parent[K] requires supports(Child[K]) {public alias Result = Text}
        module Test {
            public alias First = Parent[1].Result
            public alias Second = Parent[1].Result
            public alias Healthy = Integer
        }";
    for order in [["First", "Second"], ["Second", "First"]] {
        program(source, |session, scope| {
            for _ in 0..2 {
                for name in order {
                    assert_eq!(
                        resolve(session, scope, name).unwrap_err().code,
                        "E_SPECIALIZATION_AMBIGUOUS"
                    );
                    resolve(session, scope, "Healthy").unwrap();
                }
            }
            migrated(session, 1, 1);
        });
    }
}

/// P3-005/P3-006: two sibling probes in one driver demand the same child record.
/// The substituted probe rejects softly; the written probe remains hard, with
/// its own source location regardless of LIFO execution or registration order.
#[test]
fn sibling_supports_share_one_child_but_keep_dependent_and_literal_causes_separate() {
    let candidates = [
        "specialize[value K:Integer] module Parent[K] requires supports(Child[K]) {}",
        "specialize[value K:Integer] module Parent[K] requires supports(Child[1]) {}",
    ];
    for candidate_order in [[0, 1], [1, 0]] {
        let source = format!(
            "module Child[value N:Integer] requires evaluate(N < 0) {{}}\nmodule Parent[value N:Integer] {{}}\n{}\n{}\nmodule Test {{public alias First = Parent[1]; public alias Second = Parent[1]}}",
            candidates[candidate_order[0]], candidates[candidate_order[1]],
        );
        for query_order in [["First", "Second"], ["Second", "First"]] {
            program(&source, |session, scope| {
                for _ in 0..2 {
                    for name in query_order {
                        let error = resolve(session, scope, name).unwrap_err();
                        assert_eq!(error.code, "E_TEMPLATE_REQUIREMENT");
                        assert_eq!(error.line, if candidate_order[0] == 1 { 3 } else { 4 });
                    }
                }
                migrated(session, 1, 2);
                assert_eq!(session.store.counters.retained_fallback_requirements, 1);
                assert_eq!(session.store.counters.selection_records, 2);
            });
        }
    }
}
