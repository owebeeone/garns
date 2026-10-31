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

fn rejection_work(count: usize) -> [u64; 5] {
    let mut source = String::from("module F[value N:Integer] {}\n");
    for value in 0..count {
        source.push_str(&format!("specialize module F[{value}] {{}}\n"));
    }
    source.push_str("module Choose[value N:Integer] {public alias R=Integer}\n\
        specialize[value N:Integer] module Choose[N] requires supports(F[N].Missing) {public alias R=Text}\n\
        module Test {public alias A=Choose[-1].R; public alias B=Choose[-1].R; public alias I=Integer}");
    let mut result = [0; 5];
    program(&source, |s, scope| {
        assert_eq!(
            resolve(s, scope, "A").unwrap(),
            resolve(s, scope, "I").unwrap()
        );
        let counters = &s.store.counters;
        result = [
            counters.pattern_steps,
            counters.selection_candidates,
            counters.selection_causes,
            counters.selection_paths,
            counters.selection_projections,
        ];
        assert_eq!(counters.selection_candidates, count as u64 + 1);
        let records = counters.selection_records;
        resolve(s, scope, "B").unwrap();
        resolve(s, scope, "A").unwrap();
        let counters = &s.store.counters;
        assert_eq!(
            counters.selection_records, records,
            "warm selection must reuse its record"
        );
        assert_eq!(counters.selection_candidates, result[1]);
        assert_eq!(
            counters.pattern_steps, result[0],
            "projection must not rematch candidates"
        );
    });
    result
}

#[test]
fn p3_004_rejection_record_construction_and_projection_have_linear_work() {
    let small = rejection_work(64);
    let large = rejection_work(256);
    eprintln!("64/256 candidates: matching/records/causes/paths/projection = {small:?}/{large:?}");
    for (name, (small, large)) in [
        "matching",
        "candidate records",
        "causes",
        "paths",
        "projection",
    ]
    .into_iter()
    .zip(small.into_iter().zip(large))
    {
        assert!(small > 0, "{name} was not exercised");
        assert!(
            large as f64 <= small as f64 * 4.5,
            "{name} grew from {small} to {large} for four times as many candidates"
        );
    }
}
