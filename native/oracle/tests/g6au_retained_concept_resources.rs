//! I5 concept identity, termination and whole-entry preflight exclusions.
mod support;

use garns_resolver::declarations::Core;
use garns_resolver::templates::{Session, replay_plain};
use garns_syntax::Parser;
use garns_values::Constant;
use serde_json::json;
use support::{program, program_with_depth, resolve};

fn work(s: &Session<'_>) -> [u64; 16] {
    let c = &s.store.counters;
    [
        c.retained_runs,
        c.retained_tasks,
        c.retained_plan_entries,
        c.retained_child_requests,
        c.retained_polls,
        c.retained_requests,
        c.retained_stall_passes,
        c.retained_context_limits,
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

// A distinct authored root has its own source tasks, while semantic producers reuse.
fn semantic_work(s: &Session<'_>) -> Vec<u64> {
    let w = work(s);
    [2, 3, 6, 7, 8, 10, 11, 12, 13, 14, 15]
        .into_iter()
        .map(|i| w[i])
        .collect()
}

/// P4-002/P4-037: instance cycles are hard and release their active execution
/// state. Opposite entries of a mutual cycle retain different closing-edge sites.
/// I5 may repeat contextual cycle work; it cannot reuse one entry's diagnostic
/// for another. Successful healthy queries still require zero warm semantic work.
#[test]
fn self_and_mutual_concept_cycles_leave_healthy_instances_usable() {
    for mutual in [false, true] {
        let definitions = if mutual {
            "concept Loop[value N:Integer] = evaluate(Other[N])\nconcept Other[value N:Integer] = evaluate(Loop[N])"
        } else {
            "concept Loop[value N:Integer] = evaluate(Loop[N])"
        };
        let peer = if mutual { "Other" } else { "Loop" };
        let source = format!(
            "{definitions}\nconcept Healthy[value N:Integer] = evaluate(N>0)\nmodule Test {{public alias Bad=Loop[1]; public alias Peer={peer}[1]; public alias Good=Healthy[1]}}"
        );
        for order in [["Bad", "Peer"], ["Peer", "Bad"]] {
            program(&source, |s, scope| {
                for repetition in 0..2 {
                    for name in order {
                        let runs = s.store.counters.retained_runs;
                        let bodies = s.store.counters.retained_concept_bodies;
                        let error = resolve(s, scope, name).unwrap_err();
                        assert_eq!(error.code, "E_CONCEPT_CYCLE");
                        assert_eq!(error.line, if mutual && name == "Bad" { 2 } else { 1 });
                        let run_delta = s.store.counters.retained_runs - runs;
                        let body_delta = s.store.counters.retained_concept_bodies - bodies;
                        assert!(run_delta <= 1);
                        assert!(body_delta <= if mutual { 2 } else { 1 });
                        eprintln!(
                            "concept cycle mutual={mutual} query={name} repeat={repetition}: runs={run_delta} bodies={body_delta}"
                        );
                        let healthy = resolve(s, scope, "Good").unwrap();
                        assert_eq!(s.constant_value(healthy), Some(&Constant::Boolean(true)));
                        let completed = work(s);
                        assert_eq!(resolve(s, scope, "Good").unwrap(), healthy);
                        assert_eq!(work(s), completed);
                    }
                }
                assert!(s.store.counters.retained_runs > 0);
                assert!(s.store.counters.retained_stall_passes > 0);
            });
        }
    }
}

/// P4-002/P4-037: accepted I4 reports the operation re-entered by this caller.
/// The mixed graph must not publish one globally reusable code chosen by LIFO:
/// C-entry sees a concept cycle; M-entry sees a specialization-selection cycle.
#[test]
fn mixed_cycles_preserve_the_entry_specific_code_and_origin() {
    let source = concat!(
        "concept C[value N:Integer] = supports(M[N])\n",
        "module M[value N:Integer] {}\n",
        "specialize[value K:Integer] module M[K] requires evaluate(C[K]) {}\n",
        "concept Healthy[value N:Integer] = evaluate(N>0)\n",
        "module Test {public alias Concept=C[1]; public alias Module=M[1]; public alias Good=Healthy[1]}\n",
    );
    for order in [["Concept", "Module"], ["Module", "Concept"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let error = resolve(s, scope, name).unwrap_err();
                    let (code, line, column) = if name == "Concept" {
                        ("E_CONCEPT_CYCLE", 3, 60)
                    } else {
                        ("E_ALIAS_CYCLE", 1, 40)
                    };
                    assert_eq!(
                        (error.code, error.line, error.column),
                        (code, line, column),
                        "{name}"
                    );
                    let healthy = resolve(s, scope, "Good").unwrap();
                    assert_eq!(s.constant_value(healthy), Some(&Constant::Boolean(true)));
                }
            }
            assert!(s.store.counters.retained_runs > 0);
            assert!(s.store.counters.retained_stall_passes > 0);
        });
    }
    // P is declared before Q, but M demands Q first. The closing edge follows
    // authored dependency traversal, not the minimum source offset or the
    // incoming edge of whichever root was queried. Exact I4 baseline: 16 rows.
    for (root, code, line, column) in [
        ("C", "E_CONCEPT_CYCLE", 3, 40),
        ("P", "E_CONCEPT_CYCLE", 3, 40),
        ("M", "E_ALIAS_CYCLE", 1, 40),
        ("Q", "E_CONCEPT_CYCLE", 5, 60),
    ] {
        let source = format!(
            "concept C[value N:Integer] = supports(M[N])\n\
             concept P[value N:Integer] = evaluate(C[N])\n\
             concept Q[value N:Integer] = evaluate(C[N])\n\
             module M[value N:Integer] {{}}\n\
             specialize[value K:Integer] module M[K] requires evaluate(Q[K]) {{}}\n\
             specialize[value K:Integer] module M[K] requires evaluate(P[K]) {{}}\n\
             module Test {{public alias Bad={root}[1]; public alias Again={root}[1]; public alias Good=Integer}}"
        );
        program(&source, |s, scope| {
            for name in ["Bad", "Again", "Bad"] {
                let error = resolve(s, scope, name).unwrap_err();
                assert_eq!((error.code, error.line, error.column), (code, line, column));
                resolve(s, scope, "Good").unwrap();
            }
            assert!(s.store.counters.retained_runs > 0);
        });
    }
}

/// P3-007/P4-002: two callers in one driver may reach the same mixed SCC
/// through different operations. Its diagnostic must follow the first authored
/// candidate, rather than whichever LIFO task discovers the cycle first.
/// Both exact code/site pairs were measured on accepted I4 ef3da9d.
#[test]
fn shared_mixed_cycle_keeps_each_candidates_entry_diagnostic() {
    for concept_first in [true, false] {
        let guards = if concept_first {
            ["evaluate(C[K])", "supports(M[K])"]
        } else {
            ["supports(M[K])", "evaluate(C[K])"]
        };
        let source = format!(
            "concept C[value N:Integer] = supports(M[N])\n\
             module M[value N:Integer] {{}}\n\
             specialize[value K:Integer] module M[K] requires evaluate(C[K]) {{}}\n\
             module Root[value N:Integer] {{public alias Result=Integer}}\n\
             specialize[value K:Integer] module Root[K] requires {} {{public alias Result=Text}}\n\
             specialize[value K:Integer] module Root[K] requires {} {{public alias Result=Text}}\n\
             module Test {{public alias Bad=Root[1].Result; public alias Again=Root[1].Result; public alias Good=Integer}}",
            guards[0], guards[1]
        );
        program(&source, |s, scope| {
            for (index, name) in ["Bad", "Again", "Bad"].into_iter().enumerate() {
                let error = resolve(s, scope, name).unwrap_err();
                assert_eq!(
                    (error.code, error.line, error.column),
                    if concept_first {
                        ("E_CONCEPT_CYCLE", 3, 60)
                    } else {
                        ("E_ALIAS_CYCLE", 1, 40)
                    }
                );
                if index == 0 {
                    assert_eq!(s.store.counters.retained_runs, 1);
                    assert_eq!(s.store.counters.retained_stall_passes, 1);
                }
                resolve(s, scope, "Good").unwrap();
            }
            assert!(s.store.counters.retained_runs > 0);
            assert!(s.store.counters.retained_stall_passes > 0);
        });
    }
}

/// P3-007/P4-037: cycles cannot mask an earlier authored candidate failure.
#[test]
fn concept_guard_cycles_do_not_mask_earlier_candidate_errors() {
    for guards in [
        ["evaluate(Missing)", "evaluate(Loop[K])"],
        ["evaluate(Loop[K])", "evaluate(Missing)"],
    ] {
        let source = format!(
            "concept Loop[value N:Integer] = evaluate(Loop[N])
            concept Pick[value N:Integer] = evaluate(true)
            specialize[value K:Integer] concept Pick[K] requires {} = evaluate(false)
            specialize[value K:Integer] concept Pick[K] requires {} = evaluate(false)
            module Test {{public alias Bad=Pick[1]; public alias Good=(true)}}",
            guards[0], guards[1]
        );
        program(&source, |s, scope| {
            for _ in 0..2 {
                let error = resolve(s, scope, "Bad").unwrap_err();
                assert_eq!(
                    error.code,
                    if guards[0] == "evaluate(Missing)" {
                        "E_NAME"
                    } else {
                        "E_CONCEPT_CYCLE"
                    }
                );
                resolve(s, scope, "Good").unwrap();
            }
            assert!(s.store.counters.retained_runs > 0);
        });
    }
}

/// P3-007/P4-037: pattern, admission and replay rejection precede guard demand.
#[test]
fn rejected_concept_candidates_never_demand_their_recursive_guard() {
    for (primary, formal, pattern, actual) in [
        ("value A", "", "0", "1"),
        ("value A", "value K:Integer", "K", "false"),
        ("value A,value B", "value K:Integer", "K,K+1", "1,3"),
    ] {
        let specialization = if formal.is_empty() {
            "specialize".to_owned()
        } else {
            format!("specialize[{formal}]")
        };
        let source = format!("concept Pick[{primary}] = evaluate(true)
            {specialization} concept Pick[{pattern}] requires evaluate(Pick[{pattern}]) = evaluate(false)
            module Test {{public alias Value=Pick[{actual}]}}"
        );
        program(&source, |s, scope| {
            let value = resolve(s, scope, "Value").unwrap();
            assert_eq!(s.constant_value(value), Some(&Constant::Boolean(true)));
            assert_eq!(s.store.counters.retained_runs, 1);
            assert_eq!(s.store.counters.retained_stall_passes, 0);
            assert_eq!(s.store.counters.retained_concept_bodies, 1);
            assert_eq!(s.store.counters.retained_concept_requests, 0);
            let cold = work(s);
            assert_eq!(resolve(s, scope, "Value").unwrap(), value);
            assert_eq!(work(s), cold);
        });
    }
}

fn countdown() -> &'static str {
    "concept Countdown[value N:Integer] = evaluate(Countdown[N-1])
    specialize concept Countdown[0] = evaluate(true)
    module Outer[value N:Integer] {public alias Value=Countdown[N]}
    module Test {public alias Deep=Countdown[96]; public alias Shallow=Countdown[8]; public alias Open=Outer.Value}"
}

/// P4-001/P4-002/P4-037: a low-budget failure leaves a smaller direct query
/// usable. Accepted I4 surfaced E_ALIAS_LIMIT here; retained concept expansion
/// intentionally uses the plan's E_CONCEPT_LIMIT, without claiming old thresholds.
#[test]
fn concept_depth_limits_allow_later_shallow_queries() {
    program_with_depth(countdown(), 64, |s, scope| {
        assert_eq!(
            resolve(s, scope, "Deep").unwrap_err().code,
            "E_CONCEPT_LIMIT"
        );
        let shallow = resolve(s, scope, "Shallow").unwrap();
        assert_eq!(s.constant_value(shallow), Some(&Constant::Boolean(true)));
        let cold = work(s);
        assert_eq!(resolve(s, scope, "Shallow").unwrap(), shallow);
        assert_eq!(work(s), cold);
        let bodies = s.store.counters.retained_concept_bodies;
        let runs = s.store.counters.retained_runs;
        let open = resolve(s, scope, "Open").unwrap();
        assert!(s.store.contains_dependent(open));
        assert_eq!(s.store.counters.retained_concept_bodies, bodies);
        assert_eq!(s.store.counters.retained_runs, runs + 1);
        assert!(s.store.counters.retained_context_limits > 0);
    });
    program_with_depth(countdown(), 64, |s, scope| {
        let shallow = resolve(s, scope, "Shallow").unwrap();
        assert_eq!(
            resolve(s, scope, "Deep").unwrap_err().code,
            "E_CONCEPT_LIMIT"
        );
        assert_eq!(resolve(s, scope, "Shallow").unwrap(), shallow);
    });
}

/// P4-001/P4-037: unique keys do not form a cycle. Expansion must stop at the
/// concept budget, retain that hard class through support/evaluate and retire.
#[test]
fn unbounded_concept_instances_fail_with_the_concept_budget_and_recover() {
    let source = "concept Loop[value N:Integer] = evaluate(Loop[N-1])
        concept Healthy[value N:Integer] = evaluate(N>0)
        module Test {public alias Bad=Loop[1]; public alias Good=Healthy[1]}";
    program_with_depth(source, 64, |s, scope| {
        for _ in 0..2 {
            assert_eq!(
                resolve(s, scope, "Bad").unwrap_err().code,
                "E_CONCEPT_LIMIT"
            );
            let good = resolve(s, scope, "Good").unwrap();
            assert_eq!(s.constant_value(good), Some(&Constant::Boolean(true)));
        }
        assert!(s.store.counters.retained_context_limits > 0);
        assert_eq!(s.store.counters.retained_stall_passes, 0);
    });
}

/// P4-002/P4-037: a real dynamic source recursion completes on a fixed 8 MiB
/// stack. The dedicated legacy helper's depth-scaled stack is deliberately absent.
/// This is bounded I5 evidence, not the later 65,536-level acceptance gate.
#[test]
fn deep_countdown_uses_one_retained_driver_on_a_fixed_stack() {
    let capture = garns_resolver::templates::capture::test_name();
    std::thread::Builder::new()
        .name("concept-fixed-stack".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(move || {
            let source = "concept Countdown[value N:Integer] = evaluate(Countdown[N-1])
            specialize concept Countdown[0] = evaluate(true)
            module Test {public alias Cold=Countdown[4096]; public alias Warm=Countdown[4096]}";
            garns_resolver::templates::capture::install(&capture, &[("/p/concept-depth.garns", source)], 65_536);
            let parser = Parser::embedded().unwrap();
            let (root, _) = parser
                .parse(source)
                .unwrap_or_else(|_| panic!("invalid concept depth source"));
            let documents = vec![("/p/concept-depth.garns".to_owned(), root)];
            let mut core = Core::new(&parser, &documents).unwrap();
            core.link_all();
            assert!(core.diagnostics().is_empty(), "{:?}", core.diagnostics());
            let file = core.file_scopes().next().unwrap().1;
            let scope = core
                .symbol(core.lookup("Test", file).unwrap())
                .members()
                .unwrap();
            let mut s = Session::new(core, 65_536).unwrap();
            let value = resolve(&mut s, scope, "Cold").unwrap();
            assert_eq!(s.constant_value(value), Some(&Constant::Boolean(true)));
            assert_eq!(s.store.counters.retained_runs, 1);
            assert!(s.store.counters.retained_tasks > 4096);
            assert_eq!(s.store.counters.retained_concept_bodies, 4097);
            assert_eq!(s.store.counters.retained_concept_requests, 4096);
            assert_eq!(s.store.counters.retained_context_limits, 0);
            let cold = semantic_work(&s);
            assert_eq!(resolve(&mut s, scope, "Warm").unwrap(), value);
            assert_eq!(semantic_work(&s), cold);
        })
        .unwrap()
        .join()
        .unwrap();
}

/// Nested mode operators in scalar leaves remain excluded. Their established
/// diagnostics must survive preflight without partial migrated execution.
#[test]
fn unsupported_scalar_condition_shapes_keep_the_legacy_route() {
    let source = "concept Leaf = evaluate(true)
        concept NestedEvaluate[value N:Integer] = evaluate(evaluate(true))
        concept NestedSupports[value N:Integer] = evaluate(supports(Leaf[]))
        concept ScalarBoolean[value N:Integer] = evaluate((N>0 and N<2)==true)
        module Test {public alias A=NestedEvaluate[1]; public alias B=NestedSupports[1]; public alias C=ScalarBoolean[1]; public alias D=ScalarBoolean[2]}";
    for order in [["A", "B", "C", "D"], ["D", "C", "B", "A"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let error = resolve(s, scope, name).unwrap_err();
                    assert_eq!(
                        error.code,
                        if matches!(name, "A" | "B") {
                            "E_CONSTANT_UNSUPPORTED"
                        } else {
                            "E_CONSTANT_OPERAND_TYPE"
                        }
                    );
                }
            }
            support::assert_scheduler_roots(s);
        });
    }
}

/// Preflight is keyed by actual lexical environment. A plan certified for the
/// scalar X cannot certify the same source with a structured enclosing binding.
#[test]
fn atomic_and_structured_ambient_bindings_do_not_share_eligibility() {
    let source = "module Outer[value X] {
        public concept C[value N:Integer] = evaluate(X==X)
        public alias Value=C[1]
    }
    module Test {public alias Atomic=Outer[1].Value; public alias Structured=Outer[[1,2]].Value}";
    for order in [["Atomic", "Structured"], ["Structured", "Atomic"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    if name == "Atomic" {
                        assert_eq!(
                            s.constant_value(result.unwrap()),
                            Some(&Constant::Boolean(true))
                        );
                    } else {
                        let error = result.unwrap_err();
                        assert_eq!(error.code, "E_CONSTANT_OPERAND_TYPE");
                        assert_eq!(error.line, 2);
                    }
                }
            }
            support::assert_scheduler_roots(s);
        });
    }
}

/// Generic bare support checks the family, without applying defaults or entering
/// its body. An explicit empty application and evaluate mode do require binding.
#[test]
fn bare_generic_support_does_not_apply_or_evaluate_the_concept() {
    let source = "concept Generic[value N:Integer] = evaluate(Missing)
        concept Bare[value K:Integer] = supports(Generic)
        concept Explicit[value K:Integer] = supports(Generic[])
        concept Evaluated[value K:Integer] = evaluate(Generic)
        concept Zero = evaluate(false)
        concept ZeroSupport[value K:Integer] = supports(Zero)
        module Test {public alias B=Bare[1]; public alias E=Explicit[1]; public alias V=Evaluated[1]; public alias Z=ZeroSupport[1]}";
    for order in [["B", "E", "V", "Z"], ["Z", "V", "E", "B"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    if matches!(name, "B" | "Z") {
                        assert_eq!(
                            s.constant_value(result.unwrap()),
                            Some(&Constant::Boolean(true))
                        );
                    } else {
                        assert_eq!(result.unwrap_err().code, "E_ARITY");
                    }
                }
            }
            assert!(s.store.counters.retained_concept_bodies > 0);
        });
    }
}

/// Calls inside call actuals or default formation are excluded before the parent
/// starts. Eligible children may run once as independent retained roots beneath
/// that legacy parent; no partial parent execution or seeded retry is permitted.
#[test]
fn calls_in_actuals_and_defaults_share_the_parent_scheduler() {
    for (definition, expected_children, pending_children) in [
        (
            "concept Parent[value N:Integer] = evaluate(Identity[Leaf[N]])",
            2,
            0,
        ),
        // M4b: the signature no longer evaluates `B`'s default with `N` unbound,
        // so the pending `Leaf` child that evaluation started (formerly counted
        // here as one pending child) is gone; the binder's run is unchanged.
        (
            "concept Parent[value N:Integer,value B:Boolean=Leaf[N]] = evaluate(B)",
            1,
            0,
        ),
        (
            "concept Parent[value N:Integer] = evaluate(false) specialize[value K:Integer,value B:Boolean=Leaf[K]] concept Parent[K] = evaluate(B)",
            1,
            0,
        ),
    ] {
        let source = format!(
            "concept Leaf[value N:Integer] = evaluate(N>0)
            concept Identity[value B:Boolean] = evaluate(B)
            {definition}
            module Test {{public alias Cold=Parent[1]; public alias Warm=Parent[1]}}"
        );
        program(&source, |s, scope| {
            let result = resolve(s, scope, "Cold").unwrap();
            assert_eq!(s.constant_value(result), Some(&Constant::Boolean(true)));
            assert_eq!(s.store.counters.retained_runs, 1);
            assert_eq!(
                s.store.counters.retained_concept_bodies,
                expected_children + 1
            );
            let cold = semantic_work(s);
            assert_eq!(resolve(s, scope, "Warm").unwrap(), result);
            assert_eq!(semantic_work(s), cold);
        });
        // Primary default validation also requests symbolic Leaf[N]. It must
        // publish Pending without entering the body; Parent remains excluded.
        let file = "<virtual>/containment.garns";
        let queries: Vec<_> = ["Cold", "Warm"].into_iter().enumerate().map(|(index, name)| {
            let start = source.find(&format!("alias {name}=")).unwrap();
            json!({"index": index, "file": file, "entry_alias": format!("{file}:{start}:name_alias:{name}")})
        }).collect();
        let rows = replay_plain(&json!({"observe_selection_decisions": true, "max_depth": 65_536,
            "programs": [{"files": [{"path": "/virtual/containment.garns", "stable": file, "source": source}], "queries": queries}]})).unwrap();
        for row in &rows {
            let observation = &row["observation"];
            assert_eq!(observation["observer_work_unchanged"], true);
            let retained = &observation["retained"];
            assert!(
                retained["applications"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|application| application["application"]["family"][0]
                        .as_str()
                        .is_some_and(|name| name.ends_with(":concept:Parent")))
            );
            let concepts = retained["concepts"].as_array().unwrap();
            assert_eq!(
                concepts.len() as u64,
                expected_children + pending_children + 1
            );
            assert_eq!(
                concepts
                    .iter()
                    .filter(|record| record["body"]["reached"] == true)
                    .count() as u64,
                expected_children + 1
            );
            let pending: Vec<_> = concepts
                .iter()
                .filter(|record| record["selection_outcome"] == "pending")
                .collect();
            assert_eq!(pending.len() as u64, pending_children);
            for record in pending {
                assert!(
                    record["primary"]
                        .as_str()
                        .unwrap()
                        .ends_with(":concept:Leaf")
                );
                assert_eq!(record["body"]["reached"], false);
                assert_eq!(record["value"]["outcome"], "pending");
            }
        }
        for field in [
            "bodies",
            "boolean_operands",
            "expression_tasks",
            "operator_lookups",
            "operator_nodes",
            "scalar_operators",
            "scalar_source_visits",
        ] {
            assert_eq!(
                rows[0]["observation"]["work"]["concepts"][field],
                rows[1]["observation"]["work"]["concepts"][field],
                "{field}"
            );
        }
        let setup_runs = u64::from(definition.contains("specialize"));
        assert_eq!(
            rows[0]["observation"]["work"]["retained_runs"],
            1 + setup_runs
        );
        assert_eq!(
            rows[1]["observation"]["work"]["retained_runs"],
            2 + setup_runs
        );
    }
}

/// P3-007/P4-002: different instance SCCs can execute the same authored call.
/// A failure from C[1]/M[1] must not be rewritten as the caller's C[0]/M[0]
/// cycle merely because their source nodes coincide. Exact I4 codes and sites
/// also differ when the literal and generic candidates exchange source order.
#[test]
fn distinct_cycle_components_do_not_collide_at_the_same_source_location() {
    let literal = "specialize module M[0] requires evaluate(C[1]) {}";
    let generic = "specialize[value K:Integer] module M[K] requires evaluate(C[K]) {}";
    for literal_first in [true, false] {
        let candidates = if literal_first {
            [literal, generic]
        } else {
            [generic, literal]
        };
        let source = format!(
            "concept C[value N:Integer] = supports(M[N])\n\
             module M[value N:Integer] {{}}\n{}\n{}\n\
             module Test {{public alias Zero=M[0]; public alias ConceptZero=C[0]; public alias One=M[1]; public alias ConceptOne=C[1]; public alias Good=Integer}}",
            candidates[0], candidates[1]
        );
        for order in [
            ["Zero", "ConceptZero", "One", "ConceptOne"],
            ["ConceptOne", "One", "ConceptZero", "Zero"],
        ] {
            program(&source, |s, scope| {
                let healthy = resolve(s, scope, "Good").unwrap();
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(s, scope, name).unwrap_err();
                        let concept_cycle =
                            name.starts_with("Concept") || (literal_first && name == "Zero");
                        assert_eq!(
                            (error.code, error.line, error.column),
                            if concept_cycle {
                                ("E_CONCEPT_CYCLE", if literal_first { 4 } else { 3 }, 60)
                            } else {
                                ("E_ALIAS_CYCLE", 1, 40)
                            },
                            "literal_first={literal_first}, query={name}"
                        );
                        let completed = work(s);
                        assert_eq!(resolve(s, scope, "Good").unwrap(), healthy);
                        assert_eq!(work(s), completed);
                    }
                }
                assert!(s.store.counters.retained_runs > 0);
                assert!(s.store.counters.retained_stall_passes > 0);
            });
        }
    }
}
