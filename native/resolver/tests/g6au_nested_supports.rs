//! I4: recursively positive application supports share one retained driver.
mod support;

use garns_resolver::templates::Session;
use support::{program, resolve};

fn work(s: &Session<'_>) -> [u64; 12] {
    let c = &s.store.counters;
    [
        c.retained_runs,
        c.retained_tasks,
        c.retained_child_requests,
        c.retained_supports,
        c.retained_defaults,
        c.retained_admissions,
        c.retained_replays,
        c.retained_guards,
        c.retained_entry_requirements,
        c.retained_fallback_requirements,
        c.retained_polls,
        c.selection_records,
    ]
}

/// P3-005/P3-007: a closed inner rejection stays hard through two support
/// boundaries, even when unrelated enclosing payloads change or hit a warm child.
#[test]
fn nested_closed_failure_does_not_borrow_any_enclosing_payload() {
    for argument in ["0", "K"] {
        let source = format!("module Leaf[value N:Integer] requires evaluate(N > 0) {{}}
            module Mid[value N:Integer];
            specialize[value K:Integer] module Mid[K] requires supports(Leaf[{argument}]) {{}}
            module Parent[value N:Integer] {{public alias Result = Integer}}
            specialize[value K:Integer] module Parent[K] requires supports(Mid[K]) {{public alias Result = Text}}
            module Test {{public alias Zero = Parent[0].Result; public alias Negative = Parent[-1].Result; public alias Positive = Parent[2].Result; public alias IntegerType = Integer; public alias TextType = Text}}"
        );
        for order in [
            ["Zero", "Negative", "Positive"],
            ["Positive", "Negative", "Zero"],
        ] {
            program(&source, |s, scope| {
                let integer = resolve(s, scope, "IntegerType").unwrap();
                let text = resolve(s, scope, "TextType").unwrap();
                let mut cold = None;
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(s, scope, name);
                        if argument == "0" {
                            let error = result.unwrap_err();
                            assert_eq!(error.code, "E_TEMPLATE_REQUIREMENT");
                            assert_eq!(error.line, 3);
                        } else {
                            assert_eq!(
                                result.unwrap(),
                                if name == "Positive" { text } else { integer }
                            );
                        }
                    }
                    if let Some(before) = cold {
                        assert_eq!(work(s), before, "warm causal consumers reran semantic work");
                    }
                    cold = Some(work(s));
                }
                assert_eq!(s.store.counters.retained_runs, 3);
                assert_eq!(s.store.counters.retained_supports, 6);
                assert_eq!(s.store.counters.retained_child_requests, 6);
                assert_eq!(
                    s.store.counters.retained_fallback_requirements,
                    if argument == "0" { 1 } else { 3 }
                );
            });
        }
    }
}

/// P3-010/P3-191: pending propagates across two parents without entering the
/// possible selected body; independent environments complete separately.
#[test]
fn nested_pending_rebinds_without_entering_a_possible_body() {
    for body in ["Text", "MissingBody"] {
        let source = format!("module Outer[value Flag:Boolean] {{
            public module Leaf[value N:Integer] requires all evaluate(Flag) {{}}
            public module Mid[value N:Integer];
            specialize[value K:Integer] module Mid[K] requires supports(Leaf[K]) {{}}
            public module Parent[value N:Integer] {{public alias Result = Integer}}
            specialize[value K:Integer] module Parent[K] requires supports(Mid[K]) {{public alias Result = {body}}}
            public alias Result = Parent[1].Result
        }}
        module Test {{public alias Open = Outer.Result; public alias Yes = Outer[true].Result; public alias No = Outer[false].Result; public alias IntegerType = Integer; public alias TextType = Text}}"
        );
        for order in [["Open", "Yes", "No"], ["No", "Yes", "Open"]] {
            program(&source, |s, scope| {
                let integer = resolve(s, scope, "IntegerType").unwrap();
                let text = resolve(s, scope, "TextType").unwrap();
                let mut cold = None;
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(s, scope, name);
                        match name {
                            "Open" => assert!(s.store.contains_dependent(result.unwrap())),
                            "No" => assert_eq!(result.unwrap(), integer),
                            "Yes" if body == "Text" => assert_eq!(result.unwrap(), text),
                            "Yes" => {
                                let error = result.unwrap_err();
                                assert_eq!(error.code, "E_NAME");
                                assert!(error.message.contains("MissingBody"));
                                assert_eq!(error.line, 6);
                            }
                            _ => unreachable!(),
                        }
                    }
                    if let Some(before) = cold {
                        assert_eq!(work(s), before);
                    }
                    cold = Some(work(s));
                }
                assert_eq!(s.store.counters.retained_runs, 3);
                assert_eq!(s.store.counters.retained_supports, 6);
                assert_eq!(s.store.counters.retained_entry_requirements, 3);
            });
        }
    }
}

/// P3-007: distinct same-driver parents share one canonical leaf while retaining
/// separate probe mappings. Different actuals require their own leaf outcome.
#[test]
fn nested_diamond_shares_the_leaf_and_separates_actuals() {
    let source = "module Leaf[value N:Integer] requires evaluate(N > 0) {}
        module Left[value N:Integer];
        specialize[value K:Integer] module Left[K] requires supports(Leaf[K]) {}
        module Right[value N:Integer];
        specialize[value K:Integer] module Right[K] requires supports(Leaf[K]) {}
        module Parent[value N:Integer] {public alias Result = Integer}
        specialize[value K:Integer] module Parent[K] requires supports(Left[K]) {public alias Result = Text}
        specialize[value K:Integer] module Parent[K] requires supports(Right[K]) {public alias Result = Boolean}
        module Test {public alias First = Parent[0].Result; public alias Second = Parent[-1].Result; public alias Expected = Integer}";
    for order in [["First", "Second"], ["Second", "First"]] {
        program(source, |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            let mut cold = None;
            for _ in 0..2 {
                for name in order {
                    assert_eq!(resolve(s, scope, name).unwrap(), expected);
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert_eq!(s.store.counters.retained_runs, 2);
            assert_eq!(s.store.counters.retained_supports, 8);
            assert_eq!(s.store.counters.retained_child_requests, 8);
            assert_eq!(s.store.counters.selection_records, 8);
            assert_eq!(s.store.counters.retained_fallback_requirements, 2);
        });
    }
}

/// P3-007/P3-191: independent required defaults survive nested pending guards.
#[test]
fn nested_pending_keeps_independent_sibling_failures() {
    let candidates = [
        "specialize[value K:Integer] module Parent[K,K] requires supports(Mid[K]) {}",
        "specialize[value K:Integer,value Next:Integer=MissingDefault] module Parent[K,K+0] {}",
    ];
    for order in [[0, 1], [1, 0]] {
        let source = format!("module Outer[value Flag:Boolean] {{
            public module Leaf[value N:Integer] requires all evaluate(Flag) {{}}
            public module Mid[value N:Integer];
            specialize[value K:Integer] module Mid[K] requires supports(Leaf[K]) {{}}
            public module Parent[value A:Integer,value B:Integer] {{}}
            {} {}
            public alias Result = Parent[1,1]
        }}
        module Test {{public alias Open=Outer.Result; public alias Yes=Outer[true].Result; public alias No=Outer[false].Result}}", candidates[order[0]], candidates[order[1]]);
        program(&source, |s, scope| {
            let mut cold = None;
            for _ in 0..2 {
                for name in ["Open", "Yes", "No"] {
                    let error = resolve(s, scope, name).unwrap_err();
                    assert_eq!(error.code, "E_NAME");
                    assert!(error.message.contains("MissingDefault"));
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert_eq!(s.store.counters.retained_runs, 3);
            assert_eq!(s.store.counters.retained_supports, 6);
            assert_eq!(s.store.counters.retained_defaults, 3);
        });
    }
}

/// P3-005/P3-006: a composed successful proof gives a legacy member consumer
/// only the values actually read at the leaf, never an unused enclosing payload.
#[test]
fn nested_success_proof_keeps_only_values_the_leaf_actually_reads() {
    for (condition, argument, soft) in [
        ("true", "K", false),
        ("N > 0", "K", true),
        ("N > 0", "1", false),
    ] {
        let source = format!("module Leaf[value N:Integer] requires evaluate({condition}) {{}}
            module Mid[value N:Integer];
            specialize[value K:Integer] module Mid[K] requires supports(Leaf[{argument}]) {{}}
            module Parent[value N:Integer] {{public alias Missing = Integer}}
            specialize[value K:Integer] module Parent[K] requires supports(Mid[K]) {{}}
            module Probe[value N:Integer] {{public alias Result = Integer}}
            specialize[value K:Integer] module Probe[K] requires supports(Parent[K].Missing) {{public alias Result = Text}}
            module Test {{public alias Direct = Parent[1].Missing; public alias Consumer = Probe[1].Result; public alias Expected = Integer}}"
        );
        for order in [["Direct", "Consumer"], ["Consumer", "Direct"]] {
            program(&source, |s, scope| {
                let expected = resolve(s, scope, "Expected").unwrap();
                let mut cold: Option<[u64; 12]> = None;
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(s, scope, name);
                        if name == "Consumer" && soft {
                            assert_eq!(result.unwrap(), expected);
                        } else {
                            assert_eq!(result.unwrap_err().code, "E_MEMBER");
                        }
                    }
                    if let Some(before) = cold {
                        // The excluded outer member probe owns legacy records; only
                        // the retained driver and its semantic leaves must be reused.
                        assert_eq!(&work(s)[..11], &before[..11]);
                    }
                    cold = Some(work(s));
                }
                assert_eq!(s.store.counters.retained_runs, 1);
                assert_eq!(s.store.counters.retained_supports, 2);
                assert_eq!(s.store.counters.retained_fallback_requirements, 1);
                assert!(s.store.counters.recipe_instantiations > 0);
            });
        }
    }
}

/// P3-005/P3-007: measured I3 behavior separates immediate probe permission
/// from the enclosing canonical cause. Local Z=0 is a speculative variable and
/// may reject softly; a written zero or an omitted child's default stays hard.
#[test]
fn captured_local_default_literal_and_child_default_keep_distinct_permissions() {
    let source = concat!(
        "module Need[value N:Integer=0] requires evaluate(N>0) {}\n",
        "module Captured[value N:Integer] {public alias Result=Integer}\n",
        "specialize[value K:Integer] module Captured[K] requires supports(Need[K]) {public alias Result=Text}\n",
        "module Written[value N:Integer] {public alias Result=Integer}\n",
        "specialize[value K:Integer] module Written[K] requires supports(Need[0]) {public alias Result=Text}\n",
        "module Local[value N:Integer] {public alias Result=Integer}\n",
        "specialize[value K:Integer,value Z:Integer=0] module Local[K] requires supports(Need[Z]) {public alias Result=Text}\n",
        "module Default[value N:Integer] {public alias Result=Integer}\n",
        "specialize[value K:Integer] module Default[K] requires supports(Need[]) {public alias Result=Text}\n",
        "module Test {public alias C=Captured[0].Result; public alias W=Written[1].Result; public alias L=Local[1].Result; public alias D=Default[1].Result; public alias Expected=Integer}\n",
    );
    for order in [["C", "W", "L", "D"], ["D", "L", "W", "C"]] {
        program(source, |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            let mut cold = None;
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    if matches!(name, "C" | "L") {
                        assert_eq!(result.unwrap(), expected, "{name}");
                    } else {
                        let error = result.unwrap_err();
                        assert_eq!(error.code, "E_TEMPLATE_REQUIREMENT", "{name}");
                        assert_eq!(error.line, if name == "W" { 5 } else { 9 });
                    }
                }
                if let Some(before) = cold {
                    assert_eq!(work(s), before);
                }
                cold = Some(work(s));
            }
            assert_eq!(s.store.counters.retained_runs, 4);
            assert_eq!(s.store.counters.retained_supports, 4);
            assert_eq!(s.store.counters.retained_child_requests, 4);
            assert_eq!(s.store.counters.retained_fallback_requirements, 1);
        });
    }
}
