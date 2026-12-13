//! Stage 3 slice 1: causal selection follows the authoritative matching decisions.
mod support;
use support::{program, resolve};

#[test]
fn p3_004_selection_outcomes_do_not_depend_on_candidate_order() {
    let general = "specialize[module X, module Y] module Pick[X, Y] { public alias R = Text }\n";
    let exact = "specialize module Pick[Present, Present] { public alias R = Boolean }\n";
    for candidates in [[general, exact], [exact, general]] {
        let source = format!(
            "module Present {{}} module Other {{}}\n\
             module Pick[module X, module Y] {{ public alias R = Integer }}\n{}\
             module Test {{ public alias A=Pick[Present, Present].R; \
             public alias B=Boolean; public alias C=Pick[Other, Present].R; public alias D=Text }}",
            candidates.concat()
        );
        program(&source, |s, scope| {
            for (actual, expected) in [("A", "B"), ("C", "D")] {
                assert_eq!(
                    resolve(s, scope, actual).unwrap(),
                    resolve(s, scope, expected).unwrap()
                );
            }
        });
    }
    let left = "specialize[module Y] module Pick[Present, Y] {}\n";
    let right = "specialize[module X] module Pick[X, Present] {}\n";
    for candidates in [[left, right], [right, left]] {
        let source = format!(
            "module Present {{}} module Pick[module X, module Y] {{}}\n{}\
             module Test {{ public alias A=Pick[Present, Present] }}",
            candidates.concat()
        );
        program(&source, |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_SPECIALIZATION_AMBIGUOUS"
            );
        });
    }
    program(
        "module Plain[type T] {public alias R=Integer}\n\
         module Missing[type T]; specialize module Missing[Text] {}\n\
         module Test {public alias A=Plain[Text].R; public alias I=Integer; public alias B=Missing[Integer]}",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "I").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "B").unwrap_err().code,
                "E_NO_SPECIALIZATION"
            );
        },
    );
}

#[test]
fn p3_005_one_semantic_selection_preserves_each_callers_failure_boundary() {
    let source = "module Sel[type X, type Y] {}\n\
        specialize[type Y] module Sel[Integer,Y] {}\n\
        specialize[type Y] module Sel[Text,Y] {}\n\
        module Choose[type M] {public alias R=Integer}\n\
        specialize[type M] module Choose[M] requires supports(Sel[M,Integer].Key) {public alias R=Text}\n\
        module Test {public alias Soft=Choose[Boolean].R; public alias Hard=Sel[Boolean,Integer].Key; public alias I=Integer}";
    for order in [["Soft", "Hard"], ["Hard", "Soft"]] {
        program(source, |s, scope| {
            let integer = resolve(s, scope, "I").unwrap();
            for _ in 0..2 {
                for name in order {
                    if name == "Soft" {
                        assert_eq!(resolve(s, scope, name).unwrap(), integer);
                    } else {
                        let error = resolve(s, scope, name).unwrap_err();
                        assert_eq!(error.code, "E_MEMBER");
                        assert_eq!(error.line, 6);
                        assert!(error.message.contains("Key"));
                    }
                }
            }
        });
    }
}

#[test]
fn p3_006_unused_argument_and_inapplicable_candidate_do_not_supply_a_cause() {
    let first = "specialize[module Head, ...Tail] module Selected[Head,Tail...] {}\n";
    let second = "specialize[value Head:Integer, ...Tail] module Selected[Head,Tail...] {}\n";
    for candidates in [vec![first], vec![first, second], vec![second, first]] {
        let source = format!(
            "module One {{}} module Two {{}} module Selected[...Xs] {{}}\n{}\
             module Choose[module M] {{public alias R=Integer}}\n\
             specialize[module M] module Choose[M] requires supports(Selected[Integer,M].Key) {{public alias R=Text}}\n\
             module Test {{public alias A=Choose[One].R; public alias B=Choose[Two].R}}",
            candidates.concat()
        );
        for order in [["A", "B"], ["B", "A"]] {
            program(&source, |s, scope| {
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(s, scope, name).unwrap_err();
                        assert_eq!(error.code, "E_MEMBER");
                        assert_eq!(error.message, "Selected has no member Key");
                    }
                }
            });
        }
    }
}

#[test]
fn p3_006_dominated_candidates_do_not_lend_their_guard_dependence_to_the_winner() {
    let general =
        "specialize[type T,value N:Integer] module Sel[T,N] requires evaluate(N == 1) {}\n";
    let exact = "specialize[value N:Integer] module Sel[Integer,N] {}\n";
    for candidates in [vec![exact], vec![general, exact], vec![exact, general]] {
        let source = format!(
            "module Sel[type T,value N:Integer] {{}}\n{}\
             module Choose[value N:Integer] {{public alias R=Integer}}\n\
             specialize[value N:Integer] module Choose[N] requires supports(Sel[Integer,N].Key) {{public alias R=Text}}\n\
             module Test {{public alias A=Choose[0].R;public alias B=Choose[1].R}}",
            candidates.concat()
        );
        for order in [["A", "B"], ["B", "A"]] {
            program(&source, |s, scope| {
                for _ in 0..2 {
                    for name in order {
                        let error = resolve(s, scope, name).unwrap_err();
                        assert_eq!(error.code, "E_MEMBER");
                        assert_eq!(error.message, "Sel has no member Key");
                    }
                }
            });
        }
    }
}

fn rejection_work(count: usize) -> u64 {
    let mut source = String::from("module F[value N:Integer] {}\n");
    for value in 0..count {
        source.push_str(&format!("specialize module F[{value}] {{}}\n"));
    }
    source.push_str("module Choose[value N:Integer] {public alias R=Integer}\n\
        specialize[value N:Integer] module Choose[N] requires supports(F[N].Missing) {public alias R=Text}\n\
        module Test {public alias A=Choose[-1].R; public alias B=Choose[-1].R; public alias I=Integer}");
    let mut cold = 0;
    program(&source, |s, scope| {
        assert_eq!(
            resolve(s, scope, "A").unwrap(),
            resolve(s, scope, "I").unwrap()
        );
        cold = s.metrics().0.work.matcher_steps;
        assert!(cold > 0, "cold selection must exercise the matcher");
        let b = resolve(s, scope, "B").unwrap();
        assert_eq!(resolve(s, scope, "A").unwrap(), b);
        assert_eq!(
            s.metrics().0.work.matcher_steps,
            cold,
            "projection must not rematch candidates"
        );
    });
    cold
}

// The registry checks the full selection_records/rejection_work script.
// Sample the cold prefix separately so warm projection cannot hide rematching.
#[test]
fn p3_004_rejection_records_preserve_the_warm_result() {
    let small = rejection_work(64);
    let large = rejection_work(256);
    assert!(
        large * 10 <= small * 45,
        "cold matcher steps grew from {small} to {large}"
    );
}
