//! Stage 3 slice 3 source-level boundaries for retained selection work.
//! These tests do not depend on the scheduler's queue or future representation.
mod support;

use support::{program, resolve};

const DEFAULT_REPLAY_GUARD: &str = "module Outer[value Flag:Boolean] {
        public module Pick[value A:Integer, value B:Integer] {public alias Result = 0}
        specialize[value K:Integer, value Next:Integer = K + 1]
            module Pick[K, K + 1] requires evaluate(Flag) {public alias Result = Next}
        public alias Result = Pick[1, 2].Result
    }
    module Test {
        public alias Open = Outer.Result
        public alias Yes = Outer[true].Result
        public alias No = Outer[false].Result
        public alias Two = 2
        public alias Three = 3
        public alias Zero = 0
    }";

/// P3-007/P3-008/P3-191: captured K is admitted, Next is formed from K, the
/// non-deduced K+1 pattern is replayed, then the ambient guard remains unresolved.
/// A pending result must preserve enough work to recheck each later environment.
#[test]
fn captured_default_and_replay_precede_a_pending_guard_without_selecting_a_body() {
    for order in [
        ["Open", "Yes", "No", "Open", "No", "Yes"],
        ["No", "Yes", "Open", "Yes", "No", "Open"],
    ] {
        program(DEFAULT_REPLAY_GUARD, |s, scope| {
            let yes = resolve(s, scope, "Two").unwrap();
            let no = resolve(s, scope, "Zero").unwrap();
            let outcomes: Vec<_> = order
                .iter()
                .map(|name| (*name, resolve(s, scope, name)))
                .collect();
            for (name, result) in outcomes {
                let term = result.unwrap_or_else(|error| panic!("{name}: {error:?}"));
                match name {
                    "Open" => assert!(
                        s.store.contains_dependent(term),
                        "unresolved guard selected a concrete body: {:?}",
                        s.store.term(term)
                    ),
                    "Yes" => assert_eq!(term, yes),
                    "No" => assert_eq!(term, no),
                    _ => unreachable!(),
                }
            }
        });
    }
}

/// Concrete control for the same default/admission/replay/guard path. A successful
/// scheduler integration must not change these outcomes or introduce cache-order drift.
#[test]
fn concrete_bindings_preserve_captured_default_replay_and_guard_outcomes() {
    for order in [["Yes", "No", "Yes", "No"], ["No", "Yes", "No", "Yes"]] {
        program(DEFAULT_REPLAY_GUARD, |s, scope| {
            let yes = resolve(s, scope, "Two").unwrap();
            let no = resolve(s, scope, "Zero").unwrap();
            for name in order {
                assert_eq!(
                    resolve(s, scope, name).unwrap(),
                    if name == "Yes" { yes } else { no }
                );
            }
        });
    }
}

/// P3-007/P3-008/P3-191: both candidate continuations perform their own required
/// defaults and replay. Opposite unresolved guards still cannot establish ambiguity.
#[test]
fn opposite_pending_guards_keep_both_default_and_replay_candidates_open() {
    let source = DEFAULT_REPLAY_GUARD.replace(
        "public alias Result = Pick[1, 2].Result",
        "specialize[value K:Integer, value Next:Integer = K + 1]
            module Pick[K, K + 1] requires not evaluate(Flag) {public alias Result = Next + 1}
         public alias Result = Pick[1, 2].Result",
    );
    for order in [
        ["Open", "Yes", "No", "Open", "No", "Yes"],
        ["No", "Yes", "Open", "Yes", "No", "Open"],
    ] {
        program(&source, |s, scope| {
            let yes = resolve(s, scope, "Two").unwrap();
            let no = resolve(s, scope, "Three").unwrap();
            let outcomes: Vec<_> = order
                .iter()
                .map(|name| (*name, resolve(s, scope, name)))
                .collect();
            for (name, result) in outcomes {
                let term = result.unwrap_or_else(|error| panic!("{name}: {error:?}"));
                match name {
                    "Open" => assert!(s.store.contains_dependent(term)),
                    "Yes" => assert_eq!(term, yes),
                    "No" => assert_eq!(term, no),
                    _ => unreachable!(),
                }
            }
        });
    }
}

/// P3-010/P3-191: an error inside the possible selected body must not be reached
/// while its guard is unresolved. Once selected it is hard, with no primary retry.
#[test]
fn unknown_guard_does_not_enter_the_possible_selected_body() {
    let source = "module Outer[value Flag:Boolean] {
            public module Pick[type T] {public alias Result = Integer}
            specialize[type T] module Pick[T] requires evaluate(Flag) {
                public alias Result = Missing
            }
            public alias Result = Pick[Text].Result
        }
        module Test {
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
            public alias Expected = Integer
        }";
    for order in [
        ["Open", "Yes", "No", "Open", "No", "Yes"],
        ["No", "Yes", "Open", "Yes", "No", "Open"],
    ] {
        program(source, |s, scope| {
            let no = resolve(s, scope, "Expected").unwrap();
            let outcomes: Vec<_> = order
                .iter()
                .map(|name| (*name, resolve(s, scope, name)))
                .collect();
            for (name, result) in outcomes {
                match name {
                    "Open" => {
                        let term = result.unwrap();
                        assert!(s.store.contains_dependent(term));
                    }
                    "Yes" => {
                        let diagnostic = result.unwrap_err();
                        assert_eq!(diagnostic.code, "E_NAME");
                        assert_eq!(diagnostic.line, 4);
                    }
                    "No" => assert_eq!(result.unwrap(), no),
                    _ => unreachable!(),
                }
            }
        });
    }
}

/// P3-007/P3-010: mandatory candidate-default work cannot be abandoned because
/// a later guard is unresolved or false. The missing name is independent of Flag.
#[test]
fn independent_required_default_failure_is_not_hidden_by_a_pending_guard() {
    let source = "module Outer[value Flag:Boolean] {
            public module Pick[type T] {public alias Result = Integer}
            specialize[type T, value K:Integer = Missing]
                module Pick[T] requires evaluate(Flag) {public alias Result = K}
            public alias Result = Pick[Text].Result
        }
        module Test {
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
            public alias Unrelated = Integer
        }";
    for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let diagnostic = resolve(s, scope, name).unwrap_err();
                    assert_eq!(diagnostic.code, "E_NAME");
                    assert_eq!(diagnostic.line, 3);
                }
                resolve(s, scope, "Unrelated").unwrap();
            }
        });
    }
}

/// P3-007/P3-010: a pending candidate does not cancel another matching candidate's
/// required default. Source-order collection must preserve its independent hard error.
#[test]
fn pending_candidate_does_not_abandon_an_independent_sibling_default_failure() {
    let candidates = [
        "specialize[value K:Integer] module Pick[K, K] requires evaluate(Flag) {public alias Result = 1}",
        "specialize[value K:Integer, value Next:Integer = Missing] module Pick[K, K + 0] {public alias Result = Next}",
    ];
    for candidate_order in [[0, 1], [1, 0]] {
        let source = format!(
            "module Outer[value Flag:Boolean] {{
                public module Pick[value A:Integer, value B:Integer] {{public alias Result = 0}}
                {} {}
                public alias Result = Pick[1, 1].Result
            }}
            module Test {{
                public alias Open = Outer.Result
                public alias Yes = Outer[true].Result
                public alias No = Outer[false].Result
                public alias Unrelated = Integer
            }}",
            candidates[candidate_order[0]], candidates[candidate_order[1]]
        );
        for query_order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
            program(&source, |s, scope| {
                for _ in 0..2 {
                    for name in query_order {
                        let diagnostic = resolve(s, scope, name).unwrap_err();
                        assert_eq!(diagnostic.code, "E_NAME");
                        assert!(diagnostic.message.contains("Missing"));
                    }
                    resolve(s, scope, "Unrelated").unwrap();
                }
                assert!(s.metrics().1.unique_tasks > 0);
            });
        }
    }
}

// Completed hits increase even when a repeated root schedules no work.
fn scheduler_work(runtime: garns_kernel::execution::Metrics) -> [u64; 8] {
    [
        runtime.unique_tasks,
        runtime.polls,
        runtime.requests,
        runtime.join_slot_updates,
        runtime.notifications,
        runtime.peak_live_tasks as u64,
        runtime.stall_passes,
        runtime.stall_graph_visits,
    ]
}

/// P3-007/P3-008/P3-191. Conformance measures selection/scalar_defaults at 256 and 1024.
#[test]
fn retained_scalar_defaults_form_once_per_environment_with_linear_task_growth() {
    fn check(count: usize) {
        let defaults = (0..count)
            .map(|index| {
                let previous = if index == 0 {
                    "K".to_owned()
                } else {
                    format!("D{}", index - 1)
                };
                format!("value D{index}:Integer = {previous} + 1")
            })
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!(
            "module Outer[value Flag:Boolean] {{
                public module Pick[value A:Integer, value B:Integer] {{public alias Result = 0}}
                specialize[value K:Integer, {defaults}]
                    module Pick[K, K + 1] requires evaluate(Flag) {{public alias Result = D{last}}}
                public alias Result = Pick[1, 2].Result
            }}
            module Test {{
                public alias Open = Outer.Result
                public alias Yes = Outer[true].Result
                public alias No = Outer[false].Result
                public alias Expected = {expected}
                public alias Zero = 0
            }}",
            last = count - 1,
            expected = count + 1,
        );
        program(&source, |session, scope| {
            let yes = resolve(session, scope, "Expected").unwrap();
            let no = resolve(session, scope, "Zero").unwrap();
            let initial = session.metrics().1;
            for name in ["Open", "Yes", "No"] {
                let before = session.metrics().1;
                let term = resolve(session, scope, name).unwrap();
                match name {
                    "Open" => assert!(session.store.contains_dependent(term)),
                    "Yes" => assert_eq!(term, yes),
                    "No" => assert_eq!(term, no),
                    _ => unreachable!(),
                }
                let cold = session.metrics().1;
                assert!(cold.unique_tasks > before.unique_tasks, "{name}");
                assert!(cold.polls > before.polls, "{name}");
                assert_eq!(resolve(session, scope, name).unwrap(), term);
                assert_eq!(
                    scheduler_work(session.metrics().1),
                    scheduler_work(cold),
                    "{name} repeated work"
                );
            }
            let warm = session.metrics().1;
            assert!(warm.requests > initial.requests);
            assert!(warm.join_slot_updates > initial.join_slot_updates);
            assert!(warm.notifications > initial.notifications);
            assert!(warm.peak_live_tasks > initial.peak_live_tasks);
            assert_eq!(warm.stall_passes, 0);
            assert_eq!(warm.stall_graph_visits, 0);
            for name in ["No", "Open", "Yes", "Open", "No"] {
                resolve(session, scope, name).unwrap();
            }
            assert_eq!(scheduler_work(session.metrics().1), scheduler_work(warm));
        });
    }
    for count in [256, 1024] {
        check(count);
    }
}

/// P3-007/P3-193/P3-218 (D24): an earlier substitution-dependent default
/// rejection cannot skip an independent required default in the same candidate.
#[test]
fn dependent_default_rejection_does_not_hide_a_later_independent_default_failure() {
    let source = "module Outer[value Flag:Boolean] {
            public module Pick[value N] {public alias Result = 0}
            specialize[value K, value A:Integer = K + 1, value B:Integer = Missing]
                module Pick[K] requires evaluate(Flag) {public alias Result = A}
            public alias Result = Pick[false].Result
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
                    let diagnostic = resolve(session, scope, name).unwrap_err();
                    assert_eq!(diagnostic.code, "E_NAME", "{name}: {diagnostic:?}");
                    assert!(diagnostic.message.contains("Missing"));
                    assert_eq!(diagnostic.line, 3);
                }
            }
            assert!(session.metrics().1.unique_tasks > 0);
        });
    }
}

/// Control for D24: the rejected default's certainty does not make it hard.
/// Without the independent Missing default, the primary remains the result.
#[test]
fn dependent_default_failure_alone_rejects_the_candidate() {
    let source = "module Outer[value Flag:Boolean] {
            public module Pick[value N] {public alias Result = 0}
            specialize[value K, value A:Integer = K + 1]
                module Pick[K] requires evaluate(Flag) {public alias Result = A}
            public alias Result = Pick[false].Result
        }
        module Test {
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
            public alias Zero = 0
        }";
    for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
        program(source, |session, scope| {
            let zero = resolve(session, scope, "Zero").unwrap();
            let before = session.metrics().1.unique_tasks;
            for _ in 0..2 {
                for name in order {
                    assert_eq!(resolve(session, scope, name).unwrap(), zero);
                }
            }
            assert!(session.metrics().1.unique_tasks > before);
        });
    }
}

/// P3-005/P3-010: a cached hard outcome preserves a declaration's own location,
/// while a failure owned by the application is rendered at each caller's site.
#[test]
fn cached_hard_failures_preserve_declaration_and_caller_diagnostic_origins() {
    for (candidates, code, declaration_origin) in [
        (
            "specialize[type T, value Next:Integer = Missing] module Pick[T] {}\n",
            "E_NAME",
            true,
        ),
        (
            "specialize[type T] module Pick[T] requires evaluate(true) {}\n\
            specialize[type T] module Pick[T] requires not evaluate(false) {}",
            "E_SPECIALIZATION_AMBIGUOUS",
            false,
        ),
    ] {
        let source = format!(
            "module Pick[type T] {{}}\n\
            {candidates}\n\
            module Test {{\n\
                public alias First = Pick[Integer]\n\
                public alias Second = Pick[Integer]\n\
            }}"
        );
        for order in [["First", "Second"], ["Second", "First"]] {
            program(&source, |session, scope| {
                let mut first = None;
                for _ in 0..2 {
                    for name in order {
                        let diagnostic = resolve(session, scope, name).unwrap_err();
                        assert_eq!(diagnostic.code, code, "{name}: {diagnostic:?}");
                        let expected_line = if declaration_origin {
                            2
                        } else if name == "First" {
                            5
                        } else {
                            6
                        };
                        assert_eq!(diagnostic.line, expected_line, "{name}: {diagnostic:?}");
                        let (store, runtime, _) = session.metrics();
                        assert!(runtime.unique_tasks > 0);
                        // A different caller can start tasks, but the shared
                        // application must not be matched and ranked again.
                        let work = (store.work.matcher_steps, store.work.ordering_pairs);
                        assert!(store.work.matcher_steps > 0);
                        assert_eq!(work, *first.get_or_insert(work), "{name}");
                    }
                }
            });
        }
    }
}

/// P3-191/D20: an unresolved guard matters only if its candidate can change the
/// choice. A dominated pending candidate cannot delay an unconditional winner.
#[test]
fn dominated_unknown_guard_cannot_delay_an_unconditional_more_specific_winner() {
    let candidates = [
        "specialize[type T] module Pick[T] requires evaluate(Flag) {public alias Result = Text}",
        "specialize module Pick[Integer] {public alias Result = Boolean}",
    ];
    for candidate_order in [[0, 1], [1, 0]] {
        let source = format!(
            "module Outer[value Flag:Boolean] {{
                public module Pick[type T] {{public alias Result = Integer}}
                {} {}
                public alias Result = Pick[Integer].Result
            }}
            module Test {{
                public alias Open = Outer.Result
                public alias Yes = Outer[true].Result
                public alias No = Outer[false].Result
                public alias Expected = Boolean
            }}",
            candidates[candidate_order[0]], candidates[candidate_order[1]]
        );
        for query_order in [
            ["Open", "Yes", "No", "Open", "No", "Yes"],
            ["No", "Yes", "Open", "Yes", "No", "Open"],
        ] {
            program(&source, |session, scope| {
                let expected = resolve(session, scope, "Expected").unwrap();
                let before = session.metrics().1.unique_tasks;
                for name in query_order {
                    assert_eq!(resolve(session, scope, name).unwrap(), expected, "{name}");
                }
                assert!(session.metrics().1.unique_tasks > before);
            });
        }
    }
}
