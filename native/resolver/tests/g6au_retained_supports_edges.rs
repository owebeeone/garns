//! Pending, failure and preflight boundaries of the one-edge supports slice.
mod support;

use garns_resolver::templates::{Category, Term};
use garns_values::Constant;
use support::{program, program_with_depth, resolve};

/// P3-010/P3-191. A pending child leaves the body unopened. A true flag
/// reaches MissingBody. DR-12 OW-31 and OW-32 require a false inherited
/// flag to fail the child entry.
#[test]
fn pending_child_does_not_enter_the_possible_selected_parent_body() {
    let source = "module Outer[value Flag:Boolean] {
            public module Child[value N:Integer] requires all evaluate(Flag) {}
            public module Parent[value N:Integer] {public alias Result = Integer}
            specialize[value K:Integer] module Parent[K] requires supports(Child[K]) {public alias Result = MissingBody}
            public alias Result = Parent[1].Result
        }
        module Test {public alias Open = Outer.Result; public alias Yes = Outer[true].Result; public alias No = Outer[false].Result; public alias Expected = Integer}";
    for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
        program(source, |session, scope| {
            resolve(session, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = resolve(session, scope, name);
                    match name {
                        "Open" => assert!(session.store.contains_dependent(result.unwrap())),
                        "No" => {
                            let error = result.unwrap_err();
                            assert_eq!(
                                (error.code, error.line, error.column),
                                ("E_TEMPLATE_REQUIREMENT", 4, 81)
                            );
                        }
                        "Yes" => {
                            let error = result.unwrap_err();
                            assert_eq!(error.code, "E_NAME");
                            assert!(error.message.contains("MissingBody"));
                            assert_eq!(error.line, 4);
                        }
                        _ => unreachable!(),
                    }
                }
            }
            support::assert_scheduler_roots(session);
        });
    }
}

/// P3-007/P3-010/P3-191: a parent waiting on a pending child does not abandon an
/// independent required default in another matching parent candidate.
/// DR-12 OW-33 and OW-34. Candidate order decides which hard failure leads.
#[test]
fn pending_support_keeps_independent_parent_sibling_validation() {
    let candidates = [
        "specialize[value K:Integer] module Parent[K, K] requires supports(Child[K]) {}",
        "specialize[value K:Integer, value Next:Integer = MissingDefault] module Parent[K, K + 0] {}",
    ];
    for candidate_order in [[0, 1], [1, 0]] {
        let source = format!(
            "module Outer[value Flag:Boolean] {{
                public module Child[value N:Integer] requires all evaluate(Flag) {{}}
                public module Parent[value A:Integer, value B:Integer] {{}}
                {} {}
                public alias Result = Parent[1, 1]
            }}
            module Test {{public alias Open = Outer.Result; public alias Yes = Outer[true].Result; public alias No = Outer[false].Result; public alias Healthy = Integer}}",
            candidates[candidate_order[0]], candidates[candidate_order[1]],
        );
        for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
            program(&source, |session, scope| {
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(session, scope, name).unwrap_err();
                        if name == "No" && candidate_order[0] == 0 {
                            assert_eq!(
                                (error.code, error.line, error.column),
                                ("E_TEMPLATE_REQUIREMENT", 4, 88)
                            );
                        } else {
                            assert_eq!(error.code, "E_NAME");
                            assert!(error.message.contains("MissingDefault"));
                        }
                        resolve(session, scope, "Healthy").unwrap();
                    }
                }
                support::assert_scheduler_roots(session);
            });
        }
    }
}

/// P3-191: a dependent child argument is a completed semantic pending outcome,
/// not a request to run selection on a not-yet-concrete child application.
/// DR-12 OW-29 and OW-30. The rejected argument came from Outer.Value.
#[test]
fn dependent_child_argument_waits_without_scheduling_a_child_selection() {
    let source = "module Outer[value Value:Integer] {
            public module Child[value N:Integer] requires evaluate(N > 0) {}
            public module Parent[value N:Integer] {public alias Result = Integer}
            specialize[value K:Integer] module Parent[K] requires supports(Child[Value]) {public alias Result = Text}
            public alias Result = Parent[1].Result
        }
        module Test {public alias Open = Outer.Result; public alias Yes = Outer[1].Result; public alias No = Outer[-1].Result; public alias IntegerType = Integer; public alias TextType = Text}";
    for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
        program(source, |session, scope| {
            resolve(session, scope, "IntegerType").unwrap();
            let text = resolve(session, scope, "TextType").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = resolve(session, scope, name);
                    match name {
                        "Open" => {
                            assert!(session.store.contains_dependent(result.unwrap()));
                        }
                        "Yes" => assert_eq!(result.unwrap(), text),
                        "No" => {
                            let error = result.unwrap_err();
                            assert_eq!(
                                (error.code, error.line, error.column),
                                ("E_TEMPLATE_REQUIREMENT", 4, 81)
                            );
                        }
                        _ => unreachable!(),
                    }
                }
            }
            support::assert_scheduler_roots(session);
        });
    }
}

/// I4 migration of the original I3 exclusion control: both nested support
/// operations now share one driver, and the self-cycle is retained and cached.
/// The source outcomes are unchanged; deeper/resource coverage is separate.
#[test]
fn nested_and_self_support_migrate_to_one_retained_driver() {
    program("module Leaf[value N:Integer] requires evaluate(N > 0) {}
        module Mid[value N:Integer] {}
        specialize[value K:Integer] module Mid[K] requires supports(Leaf[K]) {}
        module Parent[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Parent[K] requires supports(Mid[K]) {public alias Result = Text}
        module Test {public alias First = Parent[1].Result; public alias Second = Parent[1].Result; public alias Expected = Text}", |session, scope| {
        let expected = resolve(session, scope, "Expected").unwrap();
        for name in ["First", "Second", "First"] {
            assert_eq!(resolve(session, scope, name).unwrap(), expected);
        }
        support::assert_scheduler_roots(session);
    });
    program(
        "module Loop[value N:Integer] {}
        specialize[value K:Integer] module Loop[K] requires supports(Loop[K]) {}
        module Test {public alias Bad = Loop[1]; public alias Healthy = Integer}",
        |session, scope| {
            for _ in 0..2 {
                assert_eq!(
                    resolve(session, scope, "Bad").unwrap_err().code,
                    "E_ALIAS_CYCLE"
                );
                resolve(session, scope, "Healthy").unwrap();
            }
            support::assert_scheduler_roots(session);
        },
    );
}

/// P3-007/P3-010, IC-05. All 96 arguments complete within either depth budget.
/// Both reads must return the same specialization of Parent[1].
#[test]
fn early_child_resource_failure_keeps_its_code_and_reuses_the_record() {
    let count = 96;
    let primary = (0..count)
        .map(|index| format!("value N{index}:Integer"))
        .collect::<Vec<_>>()
        .join(", ");
    let captures = (0..count)
        .map(|index| format!("value K{index}:Integer"))
        .collect::<Vec<_>>()
        .join(", ");
    let pattern = (0..count)
        .map(|index| format!("K{index}"))
        .collect::<Vec<_>>()
        .join(", ");
    let arguments = vec!["K"; count].join(", ");
    let source = format!(
        "module Child[{primary}] {{}}\nspecialize[{captures}] module Child[{pattern}] {{}}\nmodule Parent[value N:Integer] {{}}\nspecialize[value K:Integer] module Parent[K] requires supports(Child[{arguments}]) {{}}\nmodule Test {{public alias Result = Parent[1]; public alias Healthy = Integer}}"
    );
    for limit in [64, 4096] {
        program_with_depth(&source, limit, |session, scope| {
            let mut first = None;
            for _ in 0..2 {
                let result = resolve(session, scope, "Result").unwrap();
                assert!(!session.store.contains_dependent(result));
                let Term::Application {
                    family,
                    arguments,
                    category: Category::Module,
                } = *session.store.term(result)
                else {
                    panic!("expected Parent[1]");
                };
                let Term::Family {
                    symbol,
                    environment,
                    signature,
                } = *session.store.term(family)
                else {
                    panic!("expected the Parent family");
                };
                assert_eq!(Some(symbol), session.core.lookup("Parent", scope));
                let primary = session.core.note(symbol);
                assert_eq!((primary.line, primary.column), (3, 1));
                assert_eq!(environment, session.store.empty_environment());
                let formals = &session.store.signature_of(signature).formals;
                assert_eq!(formals.len(), 1);
                assert_eq!(formals[0].symbol, session.core.symbol(symbol).formals[0]);
                let (selected, _) = session.published_application(result).unwrap();
                let selection = session.core.note(selected);
                assert_eq!((selection.line, selection.column), (4, 1));
                assert_eq!(session.store.len(arguments), 1);
                let argument = session.store.element(arguments, 0).unwrap();
                assert_eq!(
                    session.constant_value(argument),
                    Some(&Constant::integer(1))
                );
                let healthy = resolve(session, scope, "Healthy").unwrap();
                assert!(
                    matches!(session.store.term(healthy), Term::Nominal { symbol, category: Category::Type } if Some(*symbol) == session.core.intrinsic("Integer"))
                );
                assert!(
                    matches!(session.store.term(argument), Term::Constant { ty, .. } if *ty == healthy)
                );
                assert_ne!(result, healthy);
                if let Some(previous) = first {
                    assert_eq!((result, healthy), previous);
                } else {
                    first = Some((result, healthy));
                }
                support::assert_scheduler_roots(session);
            }
        });
    }
}
