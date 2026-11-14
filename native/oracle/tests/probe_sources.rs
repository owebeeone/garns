//! Causal boundaries stay explicit even when routine examples use output goldens.
mod support;
use support::{program, resolve};

#[test]
fn shared_constructor_capture_patterns_do_not_rescan_a_deep_alias_for_each_argument() {
    fn work(n: usize) -> u64 {
        let mut source =
            "module Missing {} module Wrap[module X] {} alias A0[module X] = X\n".to_owned();
        for index in 1..=n {
            source.push_str(&format!(
                "alias A{index}[module X] = Wrap[A{}[X]]\n",
                index - 1
            ));
        }
        let pattern = std::iter::repeat_n(format!("A{n}[X]"), n)
            .collect::<Vec<_>>()
            .join(",");
        let actuals = std::iter::repeat_n(format!("A{n}[Missing]"), n)
            .collect::<Vec<_>>()
            .join(",");
        source.push_str(&format!("module Selected[...Xs] {{}} specialize[module X] module Selected[{pattern}] {{public alias Key = X.Key}} module Choose[...Xs] {{public alias Result = Integer}} specialize[...Xs] module Choose[Xs...] requires supports(Selected[Xs...].Key) {{public alias Result = Text}} module Test {{public alias A = Choose[{actuals}].Result; public alias B = Integer}}"));
        let mut count = 0;
        support::program_with_depth(&source, 32768, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap(),
                resolve(session, scope, "B").unwrap()
            );
            count = session.store.counters.frames
                + session.store.counters.source_alias_bodies
                + session.store.counters.source_alias_projections
                + session.store.counters.source_alias_projection_nodes
                + session.store.counters.pattern_steps
                + session.store.counters.pack_elements
                + session.store.counters.causal_value_nodes
                + session.uses.environment_steps
                + session.uses.evidence_steps;
        });
        count
    }
    let start = std::time::Instant::now();
    let a = work(256);
    let elapsed_a = start.elapsed();
    let start = std::time::Instant::now();
    let b = work(1024);
    let elapsed_b = start.elapsed();
    assert!(b * 10 <= a * 45, "{a} -> {b}");
    assert!(
        elapsed_b.as_secs_f64() <= elapsed_a.as_secs_f64() * 6.0,
        "{elapsed_a:?} -> {elapsed_b:?}"
    );
}

#[test]
fn causal_selected_peeling_shares_capture_tails_and_keeps_linear_work() {
    fn work(n: usize) -> u64 {
        let actuals = std::iter::repeat_n("Known", n)
            .collect::<Vec<_>>()
            .join(",");
        let source = format!(
            "module Known {{}} module Count[...Xs] {{public alias Result = 0}} specialize[module Head, ...Tail] module Count[Head, Tail...] {{public alias Result = Count[Tail...].Result + 1}} module Choose[...Xs] {{public alias Result = Integer}} specialize[...Xs] module Choose[Xs...] requires supports(Count[Xs...].Result + 1) {{public alias Result = Text}} module Test {{public alias A = Choose[{actuals}].Result; public alias B = Text}}"
        );
        let mut count = 0;
        support::program_with_depth(&source, 16384, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap(),
                resolve(session, scope, "B").unwrap()
            );
            count = session.store.counters.frames
                + session.store.counters.source_alias_bodies
                + session.store.counters.source_alias_projections
                + session.store.counters.source_alias_projection_nodes
                + session.store.counters.pack_elements
                + session.store.counters.causal_value_nodes
                + session.uses.pack_evidence_steps
                + session.uses.environment_steps
                + session.uses.evidence_steps;
        });
        count
    }
    let start = std::time::Instant::now();
    let a = work(256);
    let elapsed_a = start.elapsed();
    let start = std::time::Instant::now();
    let b = work(1024);
    let elapsed_b = start.elapsed();
    assert!(b * 10 <= a * 45, "{a} -> {b}");
    assert!(
        elapsed_b.as_secs_f64() <= elapsed_a.as_secs_f64() * 6.0,
        "{elapsed_a:?} -> {elapsed_b:?}"
    );
}

#[test]
fn causal_pack_indices_form_one_pattern_element_and_preserve_the_work_bound() {
    fn work(n: usize, builtin: bool) -> u64 {
        let expression = if builtin {
            format!("pack_element[{}, Xs...].Key", n - 1)
        } else {
            format!("Box[Xs]...[{}].Item.Key", n - 1)
        };
        let actuals = std::iter::repeat_n("Present", n)
            .collect::<Vec<_>>()
            .join(",");
        let source = format!(
            "module Present {{public type Key = Integer}} module Box[module M] {{public alias Item = M}} module Choose[...Xs] {{public alias Result = Integer}} specialize[...Xs] module Choose[Xs...] requires supports({expression}) {{public alias Result = Text}} module Test {{public alias A = Choose[{actuals}].Result; public alias B = Text}}"
        );
        let mut work = 0;
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap(),
                resolve(session, scope, "B").unwrap()
            );
            assert_eq!(
                session.store.counters.expansion_elements,
                u64::from(!builtin)
            );
            work = session.store.counters.pack_elements
                + session.store.counters.validity_nodes
                + session.store.counters.causal_value_nodes
                + session.uses.pack_evidence_steps
                + session.uses.evidence_steps
                + session.uses.environment_steps;
        });
        work
    }
    for builtin in [false, true] {
        let start = std::time::Instant::now();
        let a = work(256, builtin);
        let elapsed_a = start.elapsed();
        let start = std::time::Instant::now();
        let b = work(1024, builtin);
        let elapsed_b = start.elapsed();
        assert!(b * 10 <= a * 45, "builtin={builtin}: {a} -> {b}");
        assert!(
            elapsed_b.as_secs_f64() <= elapsed_a.as_secs_f64() * 6.0,
            "builtin={builtin}: {elapsed_a:?} -> {elapsed_b:?}"
        );
    }
}

#[test]
fn nested_support_guard_proofs_reuse_prior_results_with_linear_work() {
    fn work(n: usize, shape: usize) -> u64 {
        let (formal, forwarded, probe) = if shape == 4 {
            ("value Items:list[Integer]", "Items", "Items[0] > 0")
        } else if shape == 2 {
            ("...Xs", "Xs...", "Xs...[0].Key")
        } else {
            ("module M", "M", "M.Key")
        };
        let owner_start = if shape == 3 {
            "module Outer[module Captured] {"
        } else {
            ""
        };
        let probe = if shape == 3 { "Captured.Key" } else { probe };
        let visibility = if shape == 3 { "public " } else { "" };
        let guard = if shape == 4 {
            format!("evaluate({probe})")
        } else {
            format!("supports({probe})")
        };
        let mut source = format!(
            "module Known {{}} module Container[module X, module Y] {{public alias Key = Y.Key}} {owner_start}{visibility}module G0[{formal}] requires {guard} {{}}\n"
        );
        for index in 1..=n {
            source.push_str(&format!(
                "{visibility}module G{index}[{formal}] requires supports(G{}[{forwarded}]) {{}}\n",
                index - 1
            ));
        }
        let actual = match shape {
            1 => "Container[Known, Known]",
            2 => "Known, Known",
            4 => "[-1, 1]",
            _ => "Known",
        };
        let call = if shape == 3 {
            source.push_str("}\n");
            format!("Outer[M].G{n}[Known]")
        } else {
            format!("G{n}[{forwarded}]")
        };
        source.push_str(&format!("module Choose[{formal}] {{public alias Result = Integer}} specialize[{formal}] module Choose[{forwarded}] requires supports({call}) {{public alias Result = Text}} module Test {{public alias A = Choose[{actual}].Result; public alias B = Integer}}"));
        let mut count = 0;
        support::program_with_depth(&source, 16384, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap(),
                resolve(session, scope, "B").unwrap()
            );
            count = session.store.counters.validity_nodes
                + session.store.counters.frames
                + session.store.counters.pack_elements
                + session.store.counters.causal_value_nodes
                + session.uses.evidence_steps
                + session.uses.environment_steps;
        });
        count
    }
    for shape in 0..5 {
        let start = std::time::Instant::now();
        let a = work(256, shape);
        let elapsed_a = start.elapsed();
        let start = std::time::Instant::now();
        let b = work(1024, shape);
        let elapsed_b = start.elapsed();
        assert!(b * 10 <= a * 45, "shape={shape}: {a} -> {b}");
        assert!(
            elapsed_b.as_secs_f64() <= elapsed_a.as_secs_f64() * 6.0,
            "shape={shape}: {elapsed_a:?} -> {elapsed_b:?}"
        );
    }
}

#[test]
fn nested_support_guards_cannot_borrow_an_unused_outer_argument() {
    for (definition, call) in [
        (
            "module Need[module X] requires supports(X.Key) {}",
            "Need[Missing]",
        ),
        (
            "alias Key[module X] = X.Key module Need[...Xs] requires supports(Key[Xs...]) {}",
            "Need[Missing]",
        ),
        (
            "module Need[module X = Missing] requires supports(X.Key) {}",
            "Need[]",
        ),
        (
            "module Container[module X, module Y] {public alias Key = Y.Key} module Need[module X] requires supports(X.Key) {}",
            "Need[Container[M, Missing]]",
        ),
        (
            "module Container[module X, module Y] {public alias Key = Y.Key} module Need[module X] requires supports(X.Absent) {}",
            "Need[Container[M, Missing]]",
        ),
        (
            "module Need[module X, value N:Integer] requires supports(X.Key) and evaluate(N > 0) {}",
            "Need[M, -1]",
        ),
        (
            "module Types {public type View[type T, module Ignore] = T} module Need[type T] requires supports(T.Key) {}",
            "Need[Types.View[Integer, M]]",
        ),
        (
            "module Types[module Ignore] {public type View = Integer} module Need[type T] requires supports(T.Key) {}",
            "Need[Types[M].View]",
        ),
        (
            "module Need[...Xs] requires supports(Xs...[0].Key) {}",
            "Need[Missing, M]",
        ),
        (
            "module Need[...Xs] requires supports(pack_element[0, Xs...].Key) {}",
            "Need[Missing, M]",
        ),
        (
            "module Need[...Xs] requires evaluate(pack_length[Xs...] > 0) {}",
            "Need[]",
        ),
        (
            "module Need[...Xs] requires supports(Xs...[0].Key) {} alias Drop[module Head, ...Tail] = Need[Tail...] module Peel[...Xs] requires supports(Drop[Xs...]) {}",
            "Peel[M, Missing, M]",
        ),
        (
            "module Outer[module X, module Y] {public module Need[module Z] requires supports(Y.Key) {}}",
            "Outer[M, Missing].Need[M]",
        ),
        (
            "module Need[value Items:list[Integer]] requires evaluate(Items[0] > 0) {}",
            "Need[[0, M.N]]",
        ),
        (
            "module Selected[module X, module Y] {} specialize[module A, module B] module Selected[A, B] {public alias Key = B.Key} module Need[module X] requires supports(X.Key) {}",
            "Need[Selected[M, Missing]]",
        ),
        (
            "module Selected[type X, type Y, module Ignore] {} specialize[type A, module Ignore] module Selected[A, A, Ignore] {} module Need[module X] requires supports(X.Key) {}",
            "Need[Selected[Integer, Integer, M]]",
        ),
        (
            "module Selected[...Xs] {} specialize[module Head, ...Tail] module Selected[Head, Tail...] {} module Need[module X] requires supports(X.Key) {}",
            "Need[Selected[Integer, M]]",
        ),
        (
            "module Selected[type X, type Y, module Ignore] {} specialize[type A, module Ignore] module Selected[A, A, Ignore] {} module Need[module X] requires supports(X.Key) {}",
            "Need[Selected[Integer, Text, M]]",
        ),
        (
            "module Holder[module X] {} module Selected[module Item] {} specialize[module X] module Selected[Holder[X]] {} module Need[module Item] requires supports(Selected[Item].Key) {}",
            "Need[Holder[M]]",
        ),
        (
            "module Types {public type Wrapped[type T, module Ignore] = list[T]} module Selected[type Item] {} specialize[type X] module Selected[list[X]] {public alias Item = X} module Need[module Item] requires supports(Item.Item.Key) {}",
            "Need[Selected[Types.Wrapped[Integer, M]]]",
        ),
    ] {
        let source = format!(
            "module Present {{public type Key = Integer; public alias N = (1)}} module Missing {{}}\n{definition}\nmodule Choose[module M] {{}} specialize[module M] module Choose[M] requires supports({call}) {{}}\nmodule Test {{public alias A = Choose[Present]}}"
        );
        program(&source, |session, scope| {
            let error = resolve(session, scope, "A").expect_err(call);
            assert_eq!(error.code, "E_TEMPLATE_REQUIREMENT", "{call}");
            assert_eq!(error.line, 3);
        });
    }
    program(
        "module Missing {} module Present {} module Need[module X] requires supports(X.Key) {} module Forward[module M] {public alias Result = Integer} specialize[module M] module Forward[M] requires supports(Need[M]) {public alias Result = Text} module Literal[module M] {} specialize[module M] module Literal[M] requires supports(Need[Missing]) {} module Test {public alias A = Forward[Missing].Result; public alias B = Literal[Present]; public alias C = Forward[Missing].Result; public alias D = Integer}",
        |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap(),
                resolve(session, scope, "D").unwrap()
            );
            assert_eq!(
                resolve(session, scope, "B").unwrap_err().code,
                "E_TEMPLATE_REQUIREMENT"
            );
            assert_eq!(
                resolve(session, scope, "C").unwrap(),
                resolve(session, scope, "D").unwrap()
            );
        },
    );
}

#[test]
fn evaluated_primary_guards_keep_closed_false_conditions_hard() {
    for (guard, actual, argument) in [
        ("requires evaluate(N > 0)", "1", "-1"),
        ("requires evaluate(false)", "1", "N"),
        ("requires evaluate(N > 0) and evaluate(false)", "1", "N"),
        (
            "requires all evaluate(N > 0) requires evaluate(false)",
            "1",
            "N",
        ),
    ] {
        let source = format!(
            "module Positive[value N:Integer] {guard} {{}} module Choose[value N:Integer] {{}} specialize[value N:Integer] module Choose[N] requires supports(Positive[{argument}]) {{}} module Test {{public alias A = Choose[{actual}]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                "E_TEMPLATE_REQUIREMENT",
                "{guard}: {argument}"
            );
        });
    }
    program(
        "module Positive[value N:Integer] requires all evaluate(N > 0) requires evaluate(false) {} module Choose[value N:Integer] {public alias Result = Integer} specialize[value N:Integer] module Choose[N] requires supports(Positive[N]) {public alias Result = Text} module Test {public alias A = Choose[-1].Result; public alias B = Integer}",
        |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap(),
                resolve(session, scope, "B").unwrap()
            );
        },
    );
}

#[test]
fn alias_template_arguments_keep_their_own_causal_binding() {
    for (argument, soft) in [("M", true), ("Known", false)] {
        let source = format!(
            "module Known {{}} alias Key[module X] = X.Missing\nmodule Choose[module M] {{public alias Result = Integer}} specialize[module M] module Choose[M] requires supports(Key[{argument}]) {{public alias Result = Text}} module Test {{public alias A = Choose[Known].Result; public alias B = Integer}}"
        );
        program(&source, |session, scope| {
            let result = resolve(session, scope, "A");
            if soft {
                assert_eq!(result.unwrap(), resolve(session, scope, "B").unwrap());
            } else {
                assert_eq!(result.unwrap_err().code, "E_MEMBER");
            }
        });
    }
}

#[test]
fn declared_kind_and_arity_errors_in_application_probes_stay_hard() {
    for (expression, code) in [
        ("Target[M]", "E_ARGUMENT_KIND"),
        ("Target[M, M]", "E_ARITY"),
    ] {
        let source = format!(
            "module Known {{}} module Target[type T] {{}} module Choose[module M] {{}} specialize[module M] module Choose[M] requires supports({expression}) {{}} module Test {{public alias A = Choose[Known]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                code,
                "{expression}"
            );
        });
    }
    for (expression, code) in [("F[M]", "E_ARGUMENT_KIND"), ("F[Integer, Text]", "E_ARITY")] {
        let source = format!(
            "module Good[type X] {{}} module Known {{}} module Choose[module F[type X], module M] {{}} specialize[module F[type X], module M] module Choose[F, M] requires supports({expression}) {{}} module Test {{public alias A = Choose[Good, Known]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                code,
                "{expression}"
            );
        });
    }
}

#[test]
fn declared_value_types_stay_independent_of_the_supplied_payload() {
    for expression in ["N + \"x\"", "Increment[N] + \"x\""] {
        let source = format!(
            "alias Increment[value V:Integer] = V + 1 module Choose[value N:Integer] {{}} specialize[value N:Integer] module Choose[N] requires supports({expression}) {{}} module Test {{public alias A = Choose[1]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                "E_CONSTANT_OPERAND_TYPE",
                "{expression}"
            );
        });
    }
    for (mode, ty, code) in [
        (
            "supports(Types.Data[Boolean, M].flag + 1)",
            "Boolean",
            "E_CONSTANT_OPERAND_TYPE",
        ),
        ("supports(Computed)", "Integer", "E_CONSTANT_RUNTIME"),
    ] {
        let source = format!(
            "module Types {{public record Data[type T, module Ignore] {{flag:T}}}} module Known {{}} module Choose[module M] {{}} specialize[module M] module Choose[M] requires {mode} {{public alias Computed = Types.Data[{ty}, M].flag + 1}} module Test {{public alias A = Choose[Known]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                code,
                "{mode}"
            );
        });
    }
}

#[test]
fn constant_index_failures_use_index_type_and_length_evidence() {
    for (expression, code) in [
        ("[M.enabled][2]", "E_CONSTANT_INVALID_VALUE"),
        ("[M.Missing, 1][2]", "E_CONSTANT_INVALID_VALUE"),
        ("M.Missing[Unknown]", "E_NAME"),
        ("Key[Unknown]", "E_NAME"),
        ("3[M.Missing]", "E_CONSTANT_OPERAND_TYPE"),
        ("M.values[[M.Missing]]", "E_INDEX_TYPE"),
        ("[M.Missing][true]", "E_INDEX_TYPE"),
        ("[M.Missing][[]]", "E_INDEX_TYPE"),
        ("[M.Missing][]", "E_INDEX_EMPTY"),
        ("[M.Missing][[1 / 2]]", "E_CONSTANT_UNSUPPORTED"),
        ("M.values[-1]", "E_CONSTANT_INVALID_VALUE"),
        ("M.values[true]", "E_INDEX_TYPE"),
        ("M.values[]", "E_INDEX_EMPTY"),
        ("M.values[0, 1]", "E_ARITY"),
        ("M.values[Unknown]", "E_NAME"),
        ("pack_element[true, M]", "E_PACK_INDEX"),
        ("pack_element[0, M, Unknown]", "E_NAME"),
        ("pack_length[M] + \"x\"", "E_CONSTANT_OPERAND_TYPE"),
        ("[M.enabled, 1][1] + \"x\"", "E_CONSTANT_OPERAND_TYPE"),
        ("(M.enabled == 1) + 1", "E_CONSTANT_OPERAND_TYPE"),
        ("(M.enabled - 1) + \"x\"", "E_CONSTANT_OPERAND_TYPE"),
        ("M.values[M.enabled == 1]", "E_INDEX_TYPE"),
    ] {
        let source = format!(
            "module Provider {{public alias enabled = (1); public alias values = [10, 20]}} module Choose[module M] {{}} specialize[module M] module Choose[M] requires supports({expression}) {{public alias Key = M.Missing}} module Test {{public alias A = Choose[Provider]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").expect_err(expression).code,
                code,
                "{expression}"
            );
        });
    }
}

#[test]
fn value_validation_reuses_nested_alias_operands_instead_of_reforming_them() {
    fn work(n: usize, failed: bool) -> u64 {
        let formal = if failed {
            "module V"
        } else {
            "value V:Integer"
        };
        let first = if failed { "V.Missing" } else { "V" };
        let mut source = format!("module Known {{}} alias A0[{formal}] = {first}\n");
        for index in 1..=n {
            source.push_str(&format!(
                "alias A{index}[{formal}] = A{}[V] + 1\n",
                index - 1
            ));
        }
        let parameter = if failed {
            "module N"
        } else {
            "value N:Integer"
        };
        let actual = if failed { "Known" } else { "1" };
        source.push_str(&format!("module Choose[{parameter}] {{}} specialize[{parameter}] module Choose[N] requires supports(A{n}[N]) {{}} module Test {{public alias A = Choose[{actual}]}}"));
        let mut count = 0;
        support::program_with_depth(&source, 16384, |session, scope| {
            resolve(session, scope, "A").unwrap();
            count =
                session.store.counters.causal_value_nodes + session.store.counters.validity_nodes;
        });
        count
    }
    for failed in [false, true] {
        let a = work(256, failed);
        let b = work(1024, failed);
        assert!(b * 10 <= a * 45, "failed={failed}: {a} -> {b}");
    }
}

#[test]
fn written_pack_length_is_independent_of_its_dependent_elements() {
    program(
        "module Known {} alias One[module X] = X alias Forward[...Xs] = One[Xs...] module Choose[module M] {} specialize[module M] module Choose[M] requires supports(Forward[M, M]) {} module Test {public alias A = Choose[Known]}",
        |session, scope| {
            assert_eq!(resolve(session, scope, "A").unwrap_err().code, "E_ARITY");
        },
    );
    program(
        "module Pair[type X, type Y] {} module Tuple[...Xs] {} module Outer[...Xs] {public alias Zip[...Ys] = Tuple[Pair[Xs, Ys]...]} module Choose[type T] {} specialize[type T] module Choose[T] requires supports(Outer[T].Zip[T, T]) {} module Test {public alias A = Choose[Integer]}",
        |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                "E_PACK_LENGTH_MISMATCH"
            );
        },
    );
}

#[test]
fn captured_probe_arguments_keep_linear_pack_and_default_work() {
    fn work(n: usize, defaults: bool) -> u64 {
        let source = if defaults {
            let formals = (0..n)
                .map(|i| {
                    format!(
                        "value V{i}:Integer = {}",
                        if i == 0 {
                            "1".to_owned()
                        } else {
                            format!("V{}", i - 1)
                        }
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "alias Defaults[{formals}] = V{} module Choose[type T] {{}} specialize[type T] module Choose[T] requires supports(Defaults[]) {{}} module Test {{public alias A = Choose[Integer]}}",
                n - 1
            )
        } else {
            let arguments = std::iter::repeat_n("Known", n)
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "module Known {{}} module Holder[...Ys] {{}} alias Forward[...Xs] = Holder[Xs...] module Choose[...Xs] {{}} specialize[...Ys] module Choose[Ys...] requires supports(Forward[Ys...]) {{}} module Test {{public alias A = Choose[{arguments}]}}"
            )
        };
        let mut count = 0;
        program(&source, |session, scope| {
            resolve(session, scope, "A").unwrap();
            count = if defaults {
                session.uses.environment_steps
            } else {
                assert!(session.uses.pack_evidence_steps <= 16);
                session.uses.pack_evidence_steps + session.store.counters.pack_elements
            };
        });
        assert!(count >= n as u64);
        count
    }
    for defaults in [false, true] {
        let a = work(256, defaults);
        let b = work(1024, defaults);
        assert!(b * 10 <= a * 45, "defaults={defaults}: {a} -> {b}");
    }
}

#[test]
fn alias_template_unused_arguments_cannot_soften_closed_or_ordinary_body_errors() {
    for definition in [
        "module Definitions { public alias Bad[module X] = Known.Missing }",
        "module Definitions { public type Bad[module X] = X.Missing }",
    ] {
        let source = format!(
            "module Known {{}} {definition} module Choose[module M] {{}} specialize[module M] module Choose[M] requires supports(Definitions.Bad[M]) {{}} module Test {{public alias A = Choose[Known]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(resolve(session, scope, "A").unwrap_err().code, "E_MEMBER");
        });
    }
    program(
        "module Missing {} module Known {} module Maker[module X] {public alias Key = X.Key} module Selected[module Item] {} specialize[module F[module X], module Y] module Selected[F[Y]] {public alias Key = F[Missing].Key} module Need[module Item] requires supports(Item.Key) {} module Choose[module M] {} specialize[module M] module Choose[M] requires supports(Need[Selected[Maker[M]]]) {} module Test {public alias A = Choose[Known]}",
        |session, scope| {
            assert_eq!(resolve(session, scope, "A").unwrap_err().code, "E_MEMBER");
        },
    );
}

#[test]
fn alias_template_failure_cannot_hide_an_independent_later_argument() {
    program(
        "module Pair[type X, type Y] {} module Tuple[...Xs] {} module Outer[...Xs] {public alias Zip[...Ys] = Tuple[Pair[Xs, Ys]..., Unknown]} module Choose[...Xs] {} specialize[...Ys] module Choose[Ys...] requires supports(Outer[Ys...].Zip[Integer, Integer]) {} module Test {public alias A = Choose[Text]}",
        |session, scope| {
            assert_eq!(resolve(session, scope, "A").unwrap_err().code, "E_NAME");
        },
    );
    for (argument, code) in [
        ("Unknown", "E_NAME"),
        ("true + 1", "E_CONSTANT_OPERAND_TYPE"),
        ("Known", "E_ARGUMENT_KIND"),
    ] {
        let source = format!(
            "module Known {{}} alias Pair[type X, type Y] = X module Choose[module M] {{}} specialize[module M] module Choose[M] requires supports(Pair[M.Missing, {argument}]) {{}} module Test {{public alias A = Choose[Known]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                code,
                "{argument}"
            );
        });
    }
}

#[test]
fn transparent_aliases_preserve_causality_without_softening_independent_paths() {
    for (target, soft) in [("M.Missing", true), ("Known.Missing", false)] {
        let source = format!(
            "module Known {{}}\nmodule Choose[module M] {{public alias Result = Integer}}\nspecialize[module M] module Choose[M] requires supports(Key) {{public alias Key = {target}; public alias Result = Text}}\nmodule Test {{public alias A = Choose[Known].Result; public alias B = Integer}}"
        );
        program(&source, |session, scope| {
            let result = resolve(session, scope, "A");
            if soft {
                assert_eq!(result.unwrap(), resolve(session, scope, "B").unwrap());
            } else {
                let error = result.unwrap_err();
                assert_eq!(error.code, "E_MEMBER");
                assert_eq!(error.line, 3);
                assert!(error.message.contains("Known"));
            }
        });
    }
}

#[test]
fn alias_probe_cycles_are_hard_and_leave_no_active_boundary() {
    program(
        "module Known {} alias Loop[module X] = Loop[X] module Choose[module M] {} specialize[module M] module Choose[M] requires supports(Loop[M]) {} module Test {public alias A = Choose[Known]; public alias B = Integer}",
        |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                "E_ALIAS_CYCLE"
            );
            resolve(session, scope, "B").unwrap();
        },
    );
    program(
        "module Known {}\nmodule Choose[module M] {}\nspecialize[module M] module Choose[M] requires supports(Key) {public alias Key = Other; public alias Other = Key}\nmodule Test {public alias A = Choose[Known]; public alias B = Integer}",
        |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                "E_ALIAS_CYCLE"
            );
            resolve(session, scope, "B").unwrap();
        },
    );
}

#[test]
fn alias_value_failures_do_not_hide_independent_operand_errors() {
    for (expression, code) in [
        ("M.Missing + true", "E_CONSTANT_OPERAND_TYPE"),
        ("true + M.Missing", "E_CONSTANT_OPERAND_TYPE"),
        ("[M.Missing, 1 + \"x\"]", "E_CONSTANT_OPERAND_TYPE"),
        ("[M.Missing, Unknown]", "E_NAME"),
        ("[M.Missing, 1 / 2]", "E_CONSTANT_UNSUPPORTED"),
        ("Known.Missing + 1", "E_MEMBER"),
    ] {
        let source = format!(
            "module Known {{}} module Choose[module M] {{}} specialize[module M] module Choose[M] requires supports(Computed) {{public alias Computed = {expression}}} module Test {{public alias A = Choose[Known]}}"
        );
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                code,
                "{expression}"
            );
        });
    }
}

#[test]
fn causal_value_formation_has_linear_work_for_flat_alias_arithmetic() {
    fn work(n: usize) -> u64 {
        let expression = std::iter::repeat_n("M.enabled", n)
            .collect::<Vec<_>>()
            .join(" + ");
        let source = format!(
            "module Provider {{public alias enabled = (1)}} module Choose[module M] {{}} specialize[module M] module Choose[M] requires supports(Computed) {{public alias Computed = {expression}}} module Test {{public alias A = Choose[Provider]}}"
        );
        let mut count = 0;
        program(&source, |session, scope| {
            resolve(session, scope, "A").unwrap();
            count = session.store.counters.causal_value_nodes;
        });
        count
    }
    let a = work(256);
    let b = work(1024);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}

#[test]
fn evaluated_guard_boolean_proofs_have_linear_work() {
    fn work(n: usize) -> u64 {
        let mut leaves = std::iter::repeat_n("evaluate(N > 0)", n).collect::<Vec<_>>();
        leaves.push("evaluate(false)");
        let guard = leaves.join(" and ");
        let source = format!(
            "module Checked[value N:Integer] requires {guard} {{}} module Choose[value N:Integer] {{}} specialize[value N:Integer] module Choose[N] requires supports(Checked[N]) {{}} module Test {{public alias A = Choose[1]}}"
        );
        let mut count = 0;
        program(&source, |session, scope| {
            assert_eq!(
                resolve(session, scope, "A").unwrap_err().code,
                "E_TEMPLATE_REQUIREMENT"
            );
            count = session.store.counters.causal_value_nodes;
        });
        count
    }
    let a = work(256);
    let b = work(1024);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}
