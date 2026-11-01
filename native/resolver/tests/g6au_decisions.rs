//! Source acceptance cases for the operator's G6AU decisions, 1 November 2026.
//!
//! The four formerly held cases use the strict source scheduler, including
//! pending/concrete controls, query orders and warm repeats. Other pre-existing
//! cases retain their entry points. Passing tests do not themselves close a
//! ledger row. Production code is outside this test-only alignment.
mod support;

use garns_resolver::cst::after_token;
use garns_resolver::declarations::model::{Diagnostic, ScopeId};
use garns_resolver::templates::{Session, TermId};
use support::{program, resolve};

fn scheduled(s: &mut Session<'_>, scope: ScopeId, name: &str) -> Result<TermId, Diagnostic> {
    let view = s.core.symbol(s.core.names(scope).get(name).unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    s.resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
        .map(|term| s.store.unalias(term))
}

fn assert_no_legacy(s: &Session<'_>) {
    assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
    assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
}

fn guarded_inner(opposite: bool) -> String {
    let other = if opposite {
        "specialize[type T] module Inner[T] requires not evaluate(Flag) {public alias Result = Boolean}"
    } else {
        ""
    };
    format!(
        "module Outer[value Flag:Boolean] {{
            public module Inner[type T] {{public alias Result = Integer}}
            specialize[type T] module Inner[T] requires evaluate(Flag) {{public alias Result = Text}}
            {other}
            public alias Result = Inner[Integer].Result
        }}
        module Test {{
            public alias Open = Outer.Result
            public alias Yes = Outer[true].Result
            public alias No = Outer[false].Result
            public alias I = Integer
            public alias T = Text
            public alias B = Boolean
        }}"
    )
}

fn pending_guard_case(opposite: bool) {
    for order in [
        ["Open", "Yes", "No", "Open", "No", "Yes"],
        ["No", "Yes", "Open", "Yes", "No", "Open"],
    ] {
        program(&guarded_inner(opposite), |s, scope| {
            let yes = resolve(s, scope, "T").unwrap();
            let no = resolve(s, scope, if opposite { "B" } else { "I" }).unwrap();
            // Resolve the whole sequence before asserting, so an incorrect open result
            // cannot prevent the concrete and warm-cache operations from being exercised.
            let outcomes: Vec<_> = order
                .iter()
                .map(|name| (*name, resolve(s, scope, name)))
                .collect();
            for (name, outcome) in outcomes {
                let term = outcome.unwrap_or_else(|error| panic!("{name}: {error:?}"));
                match name {
                    "Open" => assert!(
                        s.store.contains_dependent(term),
                        "an unknown guard must remain pending, got {:?}",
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

/// P3-191, D-20(2b): one unknown guard cannot establish a selected specialization.
#[test]
fn p3_191_unknown_guard_defers_selection_and_rechecks_each_binding() {
    pending_guard_case(false);
}

/// P3-191, D-20(2b): opposite unknown guards cannot establish ambiguity when either
/// concrete Boolean binding has exactly one winner.
#[test]
fn p3_191_opposite_unknown_guards_defer_ambiguity_and_recheck_each_binding() {
    pending_guard_case(true);
}

/// P3-191 control: the new pending rule must preserve concrete guard filtering.
#[test]
fn p3_191_concrete_guard_bindings_keep_their_distinct_winners() {
    for opposite in [false, true] {
        for order in [["Yes", "No", "Yes", "No"], ["No", "Yes", "No", "Yes"]] {
            program(&guarded_inner(opposite), |s, scope| {
                let yes = resolve(s, scope, "T").unwrap();
                let no = resolve(s, scope, if opposite { "B" } else { "I" }).unwrap();
                assert_ne!(yes, no);
                for name in order {
                    assert_eq!(
                        resolve(s, scope, name).unwrap(),
                        if name == "Yes" { yes } else { no }
                    );
                }
            });
        }
    }
}

/// P3-046, D-17: an unrelated third pack of unknown length cannot hide the
/// established mismatch between the first two packs. This is a concrete caller,
/// so the failure is hard; the pending operand is not itself evidence of failure.
#[test]
fn p3_046_known_zip_mismatch_is_not_hidden_by_a_third_pending_pack() {
    let source = "module Tuple[...Items] {}
        module Triple[type A, type B, type C] {}
        module Outer[...As] {
            public module Middle[...Bs] {
                public module Inner[...Cs] {
                    public alias Result = Tuple[Triple[As, Bs, Cs]...]
                }
            }
        }
        module Test {
            public alias Bad = Outer[Integer].Middle[Integer, Text].Inner.Result
            public alias Open = Outer[Integer].Middle[Text].Inner.Result
            public alias Bound = Outer[Integer].Middle[Text].Inner[Boolean].Result
            public alias Expected = Tuple[Triple[Integer, Text, Boolean]]
        }";
    for order in [["Bad", "Open", "Bound"], ["Bound", "Open", "Bad"]] {
        program(source, |s, scope| {
            let expected = scheduled(s, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = scheduled(s, scope, name);
                    match name {
                        "Bad" => assert_eq!(result.unwrap_err().code, "E_PACK_LENGTH_MISMATCH"),
                        "Open" => assert!(s.store.contains_dependent(result.unwrap())),
                        "Bound" => assert_eq!(result.unwrap(), expected),
                        _ => unreachable!(),
                    }
                }
            }
            assert_no_legacy(s);
        });
    }
}

const PENDING_INDEX: &str = "module Open[value xs:list[Integer], value i:Integer] {
        public alias Negative = xs[-1]
        public alias WrongReceiver = 3[i]
        public alias Valid = xs[i]
    }
    module Test {
        public alias Negative = Open.Negative
        public alias WrongReceiver = Open.WrongReceiver
        public alias Pending = Open.Valid
        public alias Bound = Open[[10, 20], 1].Valid
        public alias Expected = 20
    }";

fn scheduled_pending_index_case(failure: &str, code: &str) {
    for order in [[failure, "Pending", "Bound"], ["Bound", "Pending", failure]] {
        program(PENDING_INDEX, |s, scope| {
            let expected = scheduled(s, scope, "Expected").unwrap();
            for _ in 0..2 {
                for name in order {
                    let result = scheduled(s, scope, name);
                    match name {
                        "Pending" => assert!(s.store.contains_dependent(result.unwrap())),
                        "Bound" => assert_eq!(result.unwrap(), expected),
                        _ => assert_eq!(result.unwrap_err().code, code),
                    }
                }
            }
            assert_no_legacy(s);
        });
    }
}

/// P3-089, D-17: negative indexing fails independently of a pending list length.
#[test]
fn p3_089_pending_list_does_not_hide_a_known_negative_index() {
    scheduled_pending_index_case("Negative", "E_CONSTANT_INVALID_VALUE");
}

/// P3-089, D-17: an Integer receiver cannot become indexable when the index binds.
#[test]
fn p3_089_pending_index_does_not_hide_a_known_non_list_receiver() {
    scheduled_pending_index_case("WrongReceiver", "E_CONSTANT_OPERAND_TYPE");
}

/// P3-089 control: a genuinely unresolved valid operation must still defer.
#[test]
fn p3_089_valid_pending_index_rechecks_after_binding() {
    program(PENDING_INDEX, |s, scope| {
        let expected = resolve(s, scope, "Expected").unwrap();
        for _ in 0..2 {
            let pending = resolve(s, scope, "Pending").unwrap();
            assert!(s.store.contains_dependent(pending));
            assert_eq!(resolve(s, scope, "Bound").unwrap(), expected);
        }
    });
}

/// P3-088, D-17: an already determined failure is soft when its decisive input is
/// substituted, but a closed negative index cannot borrow the element's evidence.
#[test]
fn p3_088_known_index_failure_uses_its_cause_not_certainty_for_hardness() {
    for (expression, dependent) in [("[10, 20][I]", true), ("[I][-1]", false)] {
        let source = format!(
            "module Choose[value I:Integer] {{public alias Result = Integer}}
            specialize[value I:Integer] module Choose[I] requires supports({expression}) {{public alias Result = Text}}
            module Test {{public alias A = Choose[-1].Result; public alias Expected = Integer}}"
        );
        program(&source, |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            for _ in 0..2 {
                let result = resolve(s, scope, "A");
                if dependent {
                    assert_eq!(result.unwrap(), expected);
                } else {
                    assert_eq!(result.unwrap_err().code, "E_CONSTANT_INVALID_VALUE");
                }
            }
        });
    }
}

/// P3-130/P3-163, D-22(b): nominal mismatch is decidable without evaluating the
/// intent predicate. Scalar and already-formed captured constants have the same code.
#[test]
fn p3_130_p3_163_scalar_and_captured_intent_mismatch_is_constraint_failure() {
    let source = "module Types {public intent Small:Integer requires $ <= 10}
        module Uses[value N:Types.Small] {}
        module Forward[...Xs] {public alias Result = Uses[Xs...]}
        module Test {public alias Direct = Uses[5]; public alias Captured = Forward[5].Result}";
    for order in [["Direct", "Captured"], ["Captured", "Direct"]] {
        program(source, |s, scope| {
            for _ in 0..2 {
                for name in order {
                    assert_eq!(resolve(s, scope, name).unwrap_err().code, "E_CONSTRAINT");
                }
            }
        });
    }
}

/// P3-130/P3-163, D-22(b): the candidate's captured value fails nominal admission;
/// this is not an unsupported service and does not run the intent's value predicate.
#[test]
fn p3_130_p3_163_intent_constrained_candidate_is_nonviable() {
    program(
        "module Types {public intent Small:Integer requires $ <= 10}
        module Pick[value N:Integer] {public alias Result = Integer}
        specialize[value N:Types.Small] module Pick[N] {public alias Result = Text}
        module Test {public alias A = Pick[5].Result; public alias Expected = Integer}",
        |s, scope| {
            let expected = resolve(s, scope, "Expected").unwrap();
            for _ in 0..2 {
                assert_eq!(resolve(s, scope, "A").unwrap(), expected);
            }
        },
    );
}

/// P3-124, D-15(3): equivalent but non-identical family signatures both register;
/// when both are viable they tie at selection, independent of declaration order.
#[test]
fn p3_124_equivalent_family_signatures_are_ambiguous_in_both_orders() {
    let candidates = [
        "specialize[module N[type T]] module Pick[N] {}",
        "specialize[module N[type T = Integer]] module Pick[N] {}",
    ];
    for order in [[0, 1], [1, 0]] {
        let source = format!(
            "module Box[type T] {{}} module Pick[...Args]; {} {} module Test {{public alias A = Pick[Box]}}",
            candidates[order[0]], candidates[order[1]]
        );
        program(&source, |s, scope| {
            for _ in 0..2 {
                assert_eq!(
                    resolve(s, scope, "A").unwrap_err().code,
                    "E_SPECIALIZATION_AMBIGUOUS"
                );
            }
        });
    }
}

/// P3-124, D-15(3) contrast: alpha-identical signatures with the same normalized
/// guard are duplicates, while different guards permit both declarations.
#[test]
fn p3_124_family_duplicate_registration_distinguishes_guard_identity() {
    for (guard, duplicate) in [("true", true), ("false", false)] {
        let source = format!(
            "module Box[type T] {{}} module Pick[...Args] {{}}
            specialize[module N[type T]] module Pick[N] requires evaluate(true) {{public alias Result = Text}}
            specialize[module M[type U]] module Pick[M] requires evaluate({guard}) {{public alias Result = Boolean}}
            module Test {{public alias A = Pick[Box].Result; public alias Expected = Text}}"
        );
        program(&source, |s, scope| {
            for _ in 0..2 {
                let actual = resolve(s, scope, "A");
                if duplicate {
                    assert_eq!(actual.unwrap_err().code, "E_DUPLICATE_SPECIALIZATION");
                } else {
                    assert_eq!(actual.unwrap(), resolve(s, scope, "Expected").unwrap());
                }
            }
        });
    }
}

/// P3-175, D-15(4): Integer, Boolean and Text constraints participate in distinct
/// candidate registration and admission, with no declaration-order tiebreak.
#[test]
fn p3_175_typed_value_candidates_register_and_select_in_both_orders() {
    let candidates = [
        "specialize[value N:Integer] module Pick[N] {public alias Result = Integer}",
        "specialize[value B:Boolean] module Pick[B] {public alias Result = Boolean}",
        "specialize[value T:Text] module Pick[T] {public alias Result = Text}",
    ];
    for order in [[0, 1, 2], [2, 1, 0]] {
        let source = format!(
            "module Pick[...Args]; {} {} {}
            module Test {{public alias A = Pick[42].Result; public alias B = Pick[true].Result;
                public alias C = Pick[\"42\"].Result; public alias I = Integer;
                public alias T = Text; public alias Bool = Boolean}}",
            candidates[order[0]], candidates[order[1]], candidates[order[2]]
        );
        for queries in [
            [("A", "I"), ("B", "Bool"), ("C", "T")],
            [("C", "T"), ("B", "Bool"), ("A", "I")],
        ] {
            program(&source, |s, scope| {
                for _ in 0..2 {
                    for (actual, expected) in queries {
                        assert_eq!(
                            scheduled(s, scope, actual).unwrap(),
                            scheduled(s, scope, expected).unwrap()
                        );
                    }
                }
                assert_no_legacy(s);
            });
        }
    }
}
