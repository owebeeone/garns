//! Boundaries of the first retained scalar slice: rejected captures, causal
//! consumers of cached outcomes, and preflight exclusion of structured values.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

fn leaves(session: &Session<'_>) -> [u64; 4] {
    let counters = &session.store.counters;
    [
        counters.retained_defaults,
        counters.retained_admissions,
        counters.retained_replays,
        counters.retained_guards,
    ]
}

/// P3-007/P3-193/P3-218: a failed capture is unavailable to its dependent
/// defaults. Re-evaluating K+1 after rejecting a text K must not create a hard error.
#[test]
fn rejected_capture_does_not_form_a_default_that_requires_that_capture() {
    let source = "module Pick[value A] {public alias Result = Integer}
        specialize[value K:Integer, value Next:Integer = K + 1]
            module Pick[K] {public alias Result = Text}
        module Test {
            public alias Bad = Pick[\"text\"].Result
            public alias Good = Pick[1].Result
            public alias IntegerType = Integer
            public alias TextType = Text
        }";
    for order in [["Bad", "Good"], ["Good", "Bad"]] {
        program(source, |session, scope| {
            let integer = resolve(session, scope, "IntegerType").unwrap();
            let text = resolve(session, scope, "TextType").unwrap();
            for name in order {
                let before = leaves(session);
                let expected = if name == "Bad" { integer } else { text };
                assert_eq!(resolve(session, scope, name).unwrap(), expected);
                let after = leaves(session);
                assert_eq!(after[0] - before[0], u64::from(name == "Good"));
                assert_eq!(after[1] - before[1], if name == "Good" { 2 } else { 1 });
                assert_eq!(resolve(session, scope, name).unwrap(), expected);
                assert_eq!(leaves(session), after);
            }
            assert!(session.store.counters.retained_tasks > 0);
        });
    }
}

/// P3-007/P3-193/P3-218: skipping the default that needs an unavailable capture
/// must still leave an independent later default mandatory.
#[test]
fn rejected_capture_still_validates_an_independent_later_default() {
    let source = "module Pick[value A] {public alias Result = Integer}
        specialize[value K:Integer, value Next:Integer = K + 1, value Other:Integer = Missing]
            module Pick[K] {public alias Result = Text}
        module Test {
            public alias Bad = Pick[\"text\"].Result
            public alias Good = Pick[1].Result
        }";
    for order in [["Bad", "Good"], ["Good", "Bad"]] {
        program(source, |session, scope| {
            for name in order {
                let before = leaves(session);
                for _ in 0..2 {
                    let diagnostic = resolve(session, scope, name).unwrap_err();
                    assert_eq!(diagnostic.code, "E_NAME");
                    assert!(diagnostic.message.contains("Missing"));
                    assert_eq!(diagnostic.line, 2);
                    let expected_defaults = if name == "Good" { 2 } else { 1 };
                    assert_eq!(leaves(session)[0] - before[0], expected_defaults);
                }
            }
            assert!(session.store.counters.retained_tasks > 0);
        });
    }
}

/// P3-005/P3-007: one cached exhaustion cause is hard for a direct application
/// and soft in a genuinely dependent immediate probe. Projection must not form
/// or admit the same candidate again, regardless of which caller ran first.
#[test]
fn cached_no_implementation_projects_to_each_callers_boundary_without_rerunning() {
    let source = "module Pick[value A];
        specialize[value K:Integer, value Next:Integer = K + 1] module Pick[K] {}
        module Choose[value X] {public alias Result = Integer}
        specialize[value X] module Choose[X] requires supports(Pick[X]) {public alias Result = Text}
        module Test {
            public alias Soft = Choose[\"text\"].Result
            public alias Hard = Pick[\"text\"]
            public alias Expected = Integer
        }";
    for order in [["Soft", "Hard"], ["Hard", "Soft"]] {
        program(source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            let mut first_work = [None, None];
            let mut parent_seen = false;
            for _ in 0..2 {
                for name in order {
                    if name == "Soft" {
                        assert_eq!(resolve(session, scope, name).unwrap(), expected);
                        parent_seen = true;
                    } else {
                        assert_eq!(
                            resolve(session, scope, name).unwrap_err().code,
                            "E_NO_SPECIALIZATION"
                        );
                    }
                    // I3 migrates Choose as well: its admission and support guard
                    // run once. Pick's rejected admission still runs only once.
                    assert_eq!(
                        leaves(session),
                        [0, 1 + u64::from(parent_seen), 0, u64::from(parent_seen)]
                    );
                    let tasks = session.store.counters.retained_tasks;
                    assert!(tasks > 0);
                    let state = usize::from(parent_seen);
                    if let Some(first) = first_work[state] {
                        assert_eq!(leaves(session), first);
                    } else {
                        first_work[state] = Some(leaves(session));
                    }
                }
            }
            // I4 projects this migrated application probe through the shared
            // canonical set; it no longer flattens that set into Evidence.
            assert!(session.store.counters.support_rebase_slots > 0);
            assert!(session.store.counters.retained_set_node_visits > 0);
        });
    }
}

/// P3-005/P3-007: actual formed default values retain their causal recipes.
/// The dependent consumer rejects softly; the literal consumer stays hard. Both
/// consume the same Pick[-2] record without repeating a formation or check leaf.
#[test]
fn cached_default_value_projects_to_dependent_and_closed_consumers_without_rerunning() {
    let source = "module Pick[value A:Integer] {}
        specialize[value K:Integer, value Next:Integer = K + 1]
            module Pick[K] {public alias Result = Next}
        module Need[value N:Integer] requires evaluate(N > 0) {}
        module Choose[value X:Integer] {public alias Result = Integer}
        specialize[value X:Integer] module Choose[X] requires supports(Need[Pick[X].Result]) {public alias Result = Text}
        module Closed[value X:Integer] {public alias Result = Integer}
        specialize[value X:Integer] module Closed[X] requires supports(Need[Pick[-2].Result]) {public alias Result = Text}
        module Test {
            public alias Soft = Choose[-2].Result
            public alias Hard = Closed[-2].Result
            public alias Expected = Integer
        }";
    for order in [["Soft", "Hard"], ["Hard", "Soft"]] {
        program(source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            let mut parents = std::collections::BTreeSet::new();
            let mut completed = None;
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
                    parents.insert(name);
                    assert_eq!(
                        leaves(session),
                        [1, 2 + parents.len() as u64, 0, parents.len() as u64]
                    );
                    let tasks = session.store.counters.retained_tasks;
                    assert!(tasks > 0);
                    if let Some(first) = completed {
                        assert_eq!(leaves(session), first);
                    }
                    if parents.len() == 2 {
                        completed = Some(leaves(session));
                    }
                }
            }
            assert!(session.store.counters.recipe_instantiations > 0);
        });
    }
}

/// P3-007/P3-008: excluded structured values use the existing route before any
/// retained producer is created, including when only an ambient default is structured.
#[test]
fn structured_actuals_and_ambient_defaults_are_excluded_before_retained_work() {
    for source in [
        "module Pick[value A] {}
         specialize[value K, value Next = K] module Pick[K] {public alias Result = Next[1]}
         module Test {public alias Result = Pick[[1, 2]].Result; public alias Expected = 2}",
        "module Outer[value xs:list[Integer]] {
            public module Pick[value A:Integer] {}
            specialize[value K:Integer, value Next = xs] module Pick[K] {public alias Result = Next[1]}
            public alias Result = Pick[1].Result
         }
         module Test {public alias Result = Outer[[1, 2]].Result; public alias Expected = 2}",
    ] {
        program(source, |session, scope| {
            let expected = resolve(session, scope, "Expected").unwrap();
            for _ in 0..2 {
                assert_eq!(resolve(session, scope, "Result").unwrap(), expected);
                assert!(session.store.counters.retained_tasks > 0);
                support::assert_scheduler_roots(session);
            }
        });
    }
}
