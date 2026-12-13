//! Counterexamples from the independent phase-two Code/State review.
mod support;
use support::{program, program_with_depth, resolve};

#[test]
fn requirement_source_expansions_preserve_contextual_depth() {
    let source = concat!(
        "module Step[value N:Integer] {public alias Value=1}\n",
        "specialize[value N:Integer] module Step[N] ",
        "requires evaluate(N < 40) and evaluate(Step[N + 1].Value > 0) ",
        "{public alias Value=1}\n",
        "module Test {public alias A=Step[0]; public alias Good=Integer}\n",
    );
    for limit in [64, 4096] {
        for order in [["A", "Good"], ["Good", "A"]] {
            program_with_depth(source, limit, |s, scope| {
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(s, scope, name);
                        if name == "A" && limit == 64 {
                            assert_eq!(result.unwrap_err().code, "E_ALIAS_LIMIT");
                        } else {
                            result.unwrap();
                        }
                    }
                }
            });
        }
    }
}

#[test]
fn expansion_failures_do_not_hide_hard_expansion_siblings() {
    for reverse in [false, true] {
        for hard in [false, true] {
            let second = if hard {
                "Pair[Items, Empty.Missing]..."
            } else {
                "Items.AlsoMissing..."
            };
            let arguments = if reverse {
                format!("{second}, Items.Missing...")
            } else {
                format!("Items.Missing..., {second}")
            };
            let source = format!(
                "module Empty {{}}\nmodule Bag[...Items] {{}}\nmodule Pair[module X, type Y] {{}}\n\
                module Select[...Items] {{public alias Result=Text}}\n\
                specialize[...Items] module Select[Items...] requires supports(Bag[{arguments}]) {{public alias Result=Integer}}\n\
                module Test {{public alias A=Select[Empty].Result; public alias Good=Text}}"
            );
            program(&source, |s, scope| {
                for _ in 0..2 {
                    let actual = resolve(s, scope, "A");
                    if hard {
                        assert_eq!(actual.unwrap_err().code, "E_MEMBER");
                    } else {
                        assert_eq!(actual.unwrap(), resolve(s, scope, "Good").unwrap());
                    }
                    resolve(s, scope, "Good").unwrap();
                }
            });
        }
    }
}

#[test]
fn unrelated_pack_cannot_soften_a_fixed_zip_contradiction() {
    for pattern in [
        "Triple[As, Bs, Cs]",
        "Triple[Cs, As, Bs]",
        "Triple[Bs, Cs, As]",
    ] {
        for indexed in [false, true] {
            for arguments in ["3", "3,4", "3,4,5"] {
                let expansion = if indexed {
                    format!("{pattern}...[0]")
                } else {
                    format!("{pattern}...")
                };
                let source = format!(
                    "module Triple[value A:Integer, value B:Integer, value C:Integer] {{}}\n\
                    module Bag[...Items] {{}}\n\
                    module Outer[...As] {{public module Inner[...Bs] {{\n\
                        public module Pick[...Cs] {{public alias Result=Text}}\n\
                        specialize[...Cs] module Pick[Cs...] requires supports(Bag[{expansion}]) {{public alias Result=Integer}}\n\
                    }}}}\n\
                    module Test {{public alias A=Outer[1].Inner[1,2].Pick[{arguments}].Result; public alias Good=Integer}}"
                );
                for order in [["A", "Good"], ["Good", "A"]] {
                    program(&source, |s, scope| {
                        for _ in 0..2 {
                            for name in order {
                                let result = resolve(s, scope, name);
                                if name == "A" {
                                    assert_eq!(
                                        result.unwrap_err().code,
                                        "E_PACK_LENGTH_MISMATCH",
                                        "{pattern} indexed={indexed} args={arguments}"
                                    );
                                } else {
                                    result.unwrap();
                                }
                            }
                        }
                    });
                }
            }
        }
    }
}

#[test]
fn genuinely_dependent_zip_mismatch_remains_a_rejection() {
    for indexed in [false, true] {
        let pattern = if indexed {
            "Pair[As, Cs]...[0]"
        } else {
            "Pair[As, Cs]..."
        };
        let source = format!(
            "module Pair[value A:Integer, value B:Integer] {{}}\n\
            module Bag[...Items] {{}}\n\
            module Outer[...As] {{\n\
                public module Pick[...Cs] {{public alias Result=Text}}\n\
                specialize[...Cs] module Pick[Cs...] requires supports(Bag[{pattern}]) {{public alias Result=Integer}}\n\
            }}\n\
            module Test {{public alias A=Outer[1].Pick[2,3].Result; public alias Good=Text}}"
        );
        program(&source, |s, scope| {
            for _ in 0..2 {
                assert_eq!(
                    resolve(s, scope, "A").unwrap(),
                    resolve(s, scope, "Good").unwrap()
                );
            }
        });
    }
}

/// Run the unbounded input in a subprocess so a recurrence of the depth reset
/// fails with a deadline rather than hanging the suite or exhausting its memory.
#[test]
fn increasing_requirement_expansions_hit_a_resource_limit() {
    const CHILD: &str = "GARNS_REVIEW_DEPTH_CHILD";
    if std::env::var_os(CHILD).is_some() {
        for entry in ["Loop[0]", "Pick[0]"] {
            let source = format!(
                "module Loop[value N:Integer] requires evaluate(Loop[N + 1].Value > 0) {{public alias Value=1}}\n\
                module Pick[value N:Integer] {{}}\n\
                specialize[value K:Integer,value Extra=Loop[K].Value] module Pick[K] {{}}\n\
                module Test {{public alias A={entry}; public alias Good=Integer}}\n"
            );
            for order in [["A", "Good"], ["Good", "A"]] {
                program_with_depth(&source, 64, |s, scope| {
                    for _ in 0..2 {
                        for name in order {
                            let before = s.store.counters.retained_tasks;
                            let limits = s.store.counters.retained_context_limits;
                            let result = resolve(s, scope, name);
                            if name == "A" {
                                assert_eq!(result.unwrap_err().code, "E_ALIAS_LIMIT");
                                assert!(
                                    s.store.counters.retained_context_limits > limits,
                                    "contextual failures must be retried, not memoized"
                                );
                            } else {
                                result.unwrap();
                            }
                            assert!(s.store.counters.retained_tasks - before < 10_000);
                        }
                    }
                    support::assert_scheduler_roots(s);
                });
            }
        }
        return;
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "increasing_requirement_expansions_hit_a_resource_limit",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(
                status.success(),
                "resource-boundary subprocess failed: {status}"
            );
            break;
        }
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("increasing requirements did not terminate within 15 seconds");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

#[test]
fn pending_pack_does_not_hide_a_hard_sibling_after_soft_formation_failure() {
    for hard in [
        "Pair[Items, Empty.Missing]...",
        "Empty.Missing",
        "Items.AlsoMissing...",
    ] {
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            for outer in ["Holder", "Holder[1]"] {
                let parts = ["Items.Missing...", "Ys...", hard];
                let args = order.map(|i| parts[i]).join(", ");
                let source = format!(
                    "module Empty {{}}\nmodule Bag[...Items] {{}}\nmodule Pair[module X, type Y] {{}}\n\
                    module Holder[...Ys] {{\n\
                    public module Select[...Items] {{public alias Result=Text}}\n\
                    specialize[...Items] module Select[Items...] requires supports(Bag[{args}]) {{public alias Result=Integer}}\n\
                    public alias Result=Select[Empty].Result\n}}\n\
                    module Test {{public alias A={outer}.Result; public alias Good=Text}}"
                );
                program(&source, |s, scope| {
                    for _ in 0..2 {
                        resolve(s, scope, "Good").unwrap();
                        let actual = resolve(s, scope, "A");
                        if hard.starts_with("Items.") {
                            assert_eq!(actual.unwrap(), resolve(s, scope, "Good").unwrap());
                        } else {
                            let error = actual.unwrap_err();
                            assert_eq!(error.code, "E_MEMBER", "{args} via {outer}");
                            let offset = source.find("Empty.Missing").unwrap();
                            let line = source[..offset].bytes().filter(|&b| b == b'\n').count() + 1;
                            let start = source[..offset].rfind('\n').map_or(0, |i| i + 1);
                            let column = offset - start + 1;
                            assert_eq!(error.line, line);
                            assert!(
                                (column..column + "Empty.Missing".len()).contains(&error.column),
                                "{error:?}"
                            );
                        }
                        resolve(s, scope, "Good").unwrap();
                    }
                });
            }
        }
    }
}

#[test]
fn transparent_aliases_do_not_soften_independent_zip_failures() {
    for indexed in [false, true] {
        for (left, right) in [("1", "1,2"), ("1,2", "1")] {
            for candidate in ["3", "3,4", "3,4,5"] {
                let expansion = if indexed {
                    "Pair[As, Bs]...[0]"
                } else {
                    "Pair[As, Bs]..."
                };
                let source = format!(
                    "module Pair[value A:Integer,value B:Integer] {{}}\nmodule Bag[...Items] {{}}\n\
                    module Outer[...As] {{public module Inner[...Bs] {{\n\
                    public alias Broken=Bag[{expansion}]\npublic alias Wrapped=Broken\n\
                    public module Pick[...Cs] {{public alias Result=Text}}\n\
                    specialize[...Cs] module Pick[Cs...] requires supports(Broken) {{public alias Result=Integer}}\n\
                    public module ViaWrapper[...Cs] {{public alias Result=Text}}\n\
                    specialize[...Cs] module ViaWrapper[Cs...] requires supports(Wrapped) {{public alias Result=Integer}}\n\
                    public module Inline[...Cs] {{public alias Result=Text}}\n\
                    specialize[...Cs] module Inline[Cs...] requires supports(Bag[{expansion}]) {{public alias Result=Integer}}\n\
                    }}}}\nmodule Test {{\n\
                    public alias A=Outer[{left}].Inner[{right}].Pick[{candidate}].Result\n\
                    public alias B=Outer[{left}].Inner[{right}].Inline[{candidate}].Result\n\
                    public alias C=Outer[{left}].Inner[{right}].ViaWrapper[{candidate}].Result\n\
                    public alias Good=Text\n}}"
                );
                for order in [["A", "B", "C"], ["C", "B", "A"]] {
                    program(&source, |s, scope| {
                        for _ in 0..2 {
                            for name in order {
                                assert_eq!(
                                    resolve(s, scope, name).unwrap_err().code,
                                    "E_PACK_LENGTH_MISMATCH",
                                    "{name}"
                                );
                                resolve(s, scope, "Good").unwrap();
                            }
                        }
                    });
                }
            }
        }
    }
}

#[test]
fn transparent_aliases_retain_genuine_candidate_zip_permission() {
    for indexed in [false, true] {
        let expansion = if indexed {
            "Pair[As, Ds]...[0]"
        } else {
            "Pair[As, Ds]..."
        };
        let source = format!(
            "module Pair[value A:Integer,value B:Integer] {{}}\nmodule Bag[...Items] {{}}\n\
            module Outer[...As] {{public alias Broken[...Ds]=Bag[{expansion}]}}\n\
            module Pick[...Cs] {{public alias Result=Text}}\n\
            specialize[...Cs] module Pick[Cs...] requires supports(Outer[1].Broken[Cs...]) {{public alias Result=Integer}}\n\
            module Test {{public alias A=Pick[2,3].Result; public alias Good=Text}}"
        );
        program(&source, |s, scope| {
            for _ in 0..2 {
                assert_eq!(
                    resolve(s, scope, "A").unwrap(),
                    resolve(s, scope, "Good").unwrap()
                );
            }
        });
    }
}

#[test]
fn alias_zip_witness_must_survive_different_caller_input_ownership() {
    let source = concat!(
        "module Triple[value A:Integer,value B:Integer,value C:Integer] {}\n",
        "module Bag[...Items] {}\n",
        "module Outer[...As] {public module Inner[...Bs] {\n",
        "public alias Broken[...Cs]=Bag[Triple[As, Bs, Cs]...]\n",
        "}}\n",
        "module Pick[...Xs] {public alias Result=Text}\n",
        "specialize[...Xs] module Pick[Xs...] requires supports(Outer[Xs...].Inner[1].Broken[1,2]) {public alias Result=Integer}\n",
        "module Test {public alias A=Pick[1].Result; public alias Good=Text}\n",
    );
    program(source, |s, scope| {
        for _ in 0..2 {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_PACK_LENGTH_MISMATCH"
            );
            resolve(s, scope, "Good").unwrap();
        }
    });
}

#[test]
fn shared_zip_failure_keeps_fixed_contradictions_across_query_orders() {
    let source = concat!(
        "module Triple[value A:Integer,value B:Integer,value C:Integer] {}\n",
        "module Bag[...Items] {}\n",
        "module Outer[...As] {public module Inner[...Bs] {\n",
        "public alias Broken[...Cs]=Bag[Triple[As,Bs,Cs]...]\n",
        "public alias Wrap[...Cs]=Broken[Cs...]\n",
        "}}\n",
        "module PickA[...Xs] {public alias Result=Text}\n",
        "specialize[...Xs] module PickA[Xs...] requires supports(Outer[Xs...].Inner[1].Wrap[1,2]) {public alias Result=Integer}\n",
        "module PickB[...Xs] {public alias Result=Text}\n",
        "specialize[...Xs] module PickB[Xs...] requires supports(Outer[1].Inner[Xs...].Wrap[1,2]) {public alias Result=Integer}\n",
        "module PickC[...Xs] {public alias Result=Text}\n",
        "specialize[...Xs] module PickC[Xs...] requires supports(Outer[1].Inner[1].Wrap[Xs...]) {public alias Result=Integer}\n",
        "module Test {public alias A=PickA[1].Result; public alias B=PickB[1].Result; public alias C=PickC[1,2].Result; public alias Good=Text}\n",
    );
    for order in [["A", "B", "C"], ["C", "B", "A"]] {
        program(source, |s, scope| {
            let mut bodies = None;
            for _ in 0..2 {
                for name in order {
                    let result = resolve(s, scope, name);
                    if name == "C" {
                        assert_eq!(result.unwrap(), resolve(s, scope, "Good").unwrap());
                    } else {
                        assert_eq!(result.unwrap_err().code, "E_PACK_LENGTH_MISMATCH", "{name}");
                    }
                }
                if let Some(previous) = bodies {
                    assert_eq!(s.store.counters.source_alias_bodies, previous);
                }
                bodies = Some(s.store.counters.source_alias_bodies);
            }
            support::assert_scheduler_roots(s);
        });
    }
}

#[test]
fn canonical_alias_retains_each_failed_mandatory_zip_operation() {
    for both_eligible in [false, true] {
        for reverse in [false, true] {
            for pending in [false, true] {
                let mut expansions = [
                    "Pair[As,Cs]...",
                    if both_eligible {
                        "Pair[Bs,Cs]..."
                    } else {
                        "Pair[As,Bs]..."
                    },
                ];
                if reverse {
                    expansions.reverse();
                }
                let bs = if both_eligible { "1" } else { "1,2" };
                let middle = if pending { ",Pair[Pending,As]..." } else { "" };
                let source = format!(
                    "module Pair[value A:Integer,value B:Integer] {{}} module Bag[...Items] {{}}\n\
                module Open[...Pending] {{public module Outer[...As] {{public module Inner[...Bs] {{\n\
                public alias Broken[...Cs]=Bag[{}{},{}]\n\
                }}}}}}\n\
                module Pick[...Xs] {{public alias Result=Text}}\n\
                specialize[...Xs] module Pick[Xs...] requires supports(Open.Outer[1].Inner[{bs}].Broken[Xs...]) {{public alias Result=Integer}}\n\
                module Test {{public alias A=Pick[2,3].Result;public alias Good=Text}}",
                    expansions[0], middle, expansions[1]
                );
                for order in [["A", "Good"], ["Good", "A"]] {
                    program(&source, |s, scope| {
                        let mut bodies = None;
                        for _ in 0..2 {
                            for name in order {
                                let result = resolve(s, scope, name);
                                if name == "A" && !both_eligible {
                                    assert_eq!(
                                        result.unwrap_err().code,
                                        "E_PACK_LENGTH_MISMATCH",
                                        "reverse={reverse}"
                                    );
                                } else {
                                    result.unwrap();
                                }
                            }
                            if let Some(prior) = bodies {
                                assert_eq!(s.store.counters.source_alias_bodies, prior);
                            }
                            bodies = Some(s.store.counters.source_alias_bodies);
                        }
                        support::assert_scheduler_roots(s);
                    });
                }
            }
        }
    }
}

#[test]
fn failed_zip_index_retains_independent_receiver_type_failure() {
    for receiver in ["1", "[1]", "V"] {
        let dependent = receiver == "V";
        let (formals, pattern, supplied) = if dependent {
            ("value V,...Xs", "V,Xs...", "1,2,3")
        } else {
            ("...Xs", "Xs...", "2,3")
        };
        let source = format!(
            "module Pair[value A:Integer,value B:Integer] {{}} module Bag[...Items] {{}}\n\
            module Outer[...As] {{public alias Broken[...Cs]=Bag[Pair[As,Cs]...]}}\n\
            module Carrier[value R] {{public alias Bad[...Cs]=R[Outer[1].Broken[Cs...]]}}\n\
            module Pick[{formals}] {{public alias Result=Text}}\n\
            specialize[{formals}] module Pick[{pattern}] requires supports(Carrier[{receiver}].Bad[Xs...]) {{public alias Result=Integer}}\n\
            module Test {{public alias A=Pick[{supplied}].Result;public alias Good=Text}}"
        );
        for order in [["A", "Good"], ["Good", "A"]] {
            program(&source, |s, scope| {
                let mut bodies = None;
                for _ in 0..2 {
                    for name in order {
                        let result = resolve(s, scope, name);
                        if name == "A" && receiver == "1" {
                            assert_eq!(result.unwrap_err().code, "E_CONSTANT_OPERAND_TYPE");
                        } else {
                            let actual = result.unwrap();
                            assert_eq!(actual, resolve(s, scope, "Good").unwrap());
                        }
                    }
                    if let Some(previous) = bodies {
                        assert_eq!(s.store.counters.source_alias_bodies, previous);
                    }
                    bodies = Some(s.store.counters.source_alias_bodies);
                }
                support::assert_scheduler_roots(s);
            });
        }
    }
}
