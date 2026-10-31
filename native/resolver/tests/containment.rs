//! Stage 2's temporary containment is retired by Stage 3 slice 1. These cases retain
//! the closed-input controls and now require the final selection outcomes rather
//! than accepting an unsupported result. Rows P3-011 and P3-001.
mod support;
use garns_resolver::templates::TermId;
use support::{program, resolve};

const MODULE_HEAD: &str = "specialize[module Head, ...Tail] module Selected[Head, Tail...] {}\n";
const VALUE_HEAD: &str =
    "specialize[value Head:Integer, ...Tail] module Selected[Head, Tail...] {}\n";
/// The review's F1 program (ConvergenceReview-2026-11-01.md 59-74) with the given
/// `Selected` candidates, in order, and the given second argument of the guard's
/// `Selected[Integer, _]`.
fn f1_source(candidates: &[&str], second: &str) -> String {
    format!(
        "module Present {{}}\nmodule Selected[...Xs] {{}}\n{}\
         module Choose[module M] {{public alias Result = Integer}}\n\
         specialize[module M] module Choose[M]\n    requires supports(Selected[Integer, {second}].Key)\n    {{public alias Result = Text}}\n\
         module Test {{\n    public alias A = Choose[Present].Result\n    public alias B = Integer\n}}\n",
        candidates.concat()
    )
}

/// (code, message, line, column) of `Test.<name>`'s diagnostic, cold then warm.
fn failures(source: &str, name: &str) -> [(String, String, usize, usize); 2] {
    let mut outcomes = Vec::new();
    program(source, |s, scope| {
        for _ in 0..2 {
            let diagnostic = resolve(s, scope, name).expect_err("must not resolve");
            outcomes.push((
                diagnostic.code.to_owned(),
                diagnostic.message.clone(),
                diagnostic.line,
                diagnostic.column,
            ));
        }
        assert!(
            resolve(s, scope, "B").is_ok(),
            "an unrelated alias still resolves"
        );
    });
    outcomes.try_into().unwrap()
}

type Outcome = Result<TermId, (String, String, usize, usize)>;

/// Source text from lines, each ended by a newline.
fn lines(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// Each `Test.<name>`'s outcome, in order. Every name is resolved cold, then warm, and
/// both resolutions must agree.
fn outcomes(source: &str, names: &[&str]) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    program(source, |s, scope| {
        for name in names {
            let [cold, warm] = [0, 1].map(|_| {
                resolve(s, scope, name).map_err(|diagnostic| {
                    (
                        diagnostic.code.to_owned(),
                        diagnostic.message.clone(),
                        diagnostic.line,
                        diagnostic.column,
                    )
                })
            });
            assert_eq!(cold, warm, "{name}: the warm resolution differs");
            outcomes.push(cold);
        }
    });
    outcomes
}

fn failure(code: &str, message: &str, line: usize, column: usize) -> Outcome {
    Err((code.to_owned(), message.to_owned(), line, column))
}

/// Row P3-011: the two-candidate F1 variant and its candidate-order permutation no longer
/// resolve; both orders and warm repeats give one hard result. The single-candidate
/// variant keeps its hard `E_MEMBER` at the authored member access.
#[test]
fn p3_011_two_inapplicable_candidates_never_turn_f1_into_a_success() {
    let [single, warm] = failures(&f1_source(&[MODULE_HEAD], "M"), "A");
    assert_eq!(single, warm);
    assert_eq!(
        (single.0.as_str(), single.1.as_str(), single.2),
        ("E_MEMBER", "Selected has no member Key", 6)
    );
    let [after, after_warm] = failures(&f1_source(&[MODULE_HEAD, VALUE_HEAD], "M"), "A");
    let [before, before_warm] = failures(&f1_source(&[VALUE_HEAD, MODULE_HEAD], "M"), "A");
    assert_eq!(after, after_warm);
    assert_eq!(before, before_warm);
    assert_eq!(after, before, "candidate order changed the outcome");
    let outcome = (after.0.as_str(), after.1.as_str());
    assert_eq!(outcome, ("E_MEMBER", "Selected has no member Key"));
    assert_eq!(after.2, 7);
}

/// P3-001 contrast: a supplied argument decides fallback, so the missing member
/// rejects the enclosing candidate and selects its primary.
#[test]
fn p3_001_a_dependent_fallback_rejects_without_losing_the_primary() {
    let source = "module Present {}\nmodule Absent {}\nmodule Selected[...Xs] {}\n\
         specialize[...Tail] module Selected[Present, Tail...] {public alias Key = Integer}\n\
         specialize[value Head:Integer, ...Tail] module Selected[Head, Tail...] {}\n\
         module Choose[module M] {public alias Result = Integer}\n\
         specialize[module M] module Choose[M] requires supports(Selected[M].Key) {public alias Result = Text}\n\
         module Test {\n    public alias A = Choose[Absent].Result\n    public alias B = Integer\n}\n";
    program(source, |s, scope| {
        let integer = resolve(s, scope, "B").unwrap();
        for _ in 0..2 {
            assert_eq!(resolve(s, scope, "A").unwrap(), integer);
        }
    });
}

/// Row P3-011, Stages 2-4 review Code P2-1: a primary fallback among several candidates
/// whose receiver and supplied arguments are closed in every facet is not contained, so
/// its independent hard errors keep their `c46fa30` code, message and position (programs
/// P14, P18b and P09 of the review, P09 in both candidate orders), cold and warm.
#[test]
fn p3_011_closed_input_fallbacks_keep_their_c46fa30_diagnostics() {
    let sel = [
        "module Sel[type X, type Y] {}",
        "specialize[type Y] module Sel[Integer, Y] {public alias Key = Y}",
        "specialize[type Y] module Sel[Text, Y] {public alias Key = Y}",
    ];
    let test = [
        "module Test {",
        "    public alias A = Choose[Integer].Result",
        "    public alias I = Integer",
        "    public alias T = Text",
        "}",
    ];
    let p14 = [
        "module Choose[type M] {public alias Result = Integer}",
        "specialize[type M] module Choose[M] requires supports(Sel[Boolean, Integer].Key) {public alias Result = Text}",
    ];
    let p14 = lines(&[&sel[..], &p14[..], &test[..]].concat());
    assert_eq!(
        outcomes(&p14, &["A"]),
        [failure("E_MEMBER", "Sel has no member Key", 5, 76)]
    );
    let p18b = [
        "module Need[module X] requires supports(X.Key) {}",
        "module Choose[type M] {public alias Result = Integer}",
        "specialize[type M] module Choose[M] requires supports(Need[Sel[Boolean, Integer]]) {public alias Result = Text}",
    ];
    let p18b = lines(&[&sel[..], &p18b[..], &test[..]].concat());
    assert_eq!(
        outcomes(&p18b, &["A"]),
        [failure(
            "E_TEMPLATE_REQUIREMENT",
            "template requirement is false for Need",
            6,
            59
        )]
    );
    for candidates in [[MODULE_HEAD, VALUE_HEAD], [VALUE_HEAD, MODULE_HEAD]] {
        assert_eq!(
            outcomes(&f1_source(&candidates, "Text"), &["A"]),
            [failure("E_MEMBER", "Selected has no member Key", 7, 46)],
            "P09 with candidates {candidates:?}"
        );
    }
}

/// Former containment case R1: primary fallback supplies Key. Both the member and
/// application probes now keep the guarded specialization, including cold/warm calls.
#[test]
fn p3_001_r1_fallback_restores_member_and_application_probes() {
    let r1 = lines(&[
        "module Present {}",
        "module Holder[module X] {}",
        "module Selected[module Item] {public alias Key = Integer}",
        "specialize[module X] module Selected[Holder[X]] {}",
        "specialize[module X] module Selected[Holder[Holder[X]]] {}",
        "module Choose[module M] {public alias Result = Integer}",
        "specialize[module M] module Choose[M] requires supports(Selected[M].Key) {public alias Result = Text}",
        "module Test {public alias A = Choose[Present].Result; public alias B = Text; public alias I = Integer; public alias D = Selected[Present].Key}",
    ]);
    let [a, b, i, d]: [Outcome; 4] = outcomes(&r1, &["A", "B", "I", "D"]).try_into().unwrap();
    assert_eq!(a, b);
    assert!(b.is_ok() && i.is_ok() && b != i);
    assert_eq!(
        d, i,
        "direct resolution of Selected[Present].Key is unchanged"
    );
    let no_member = r1.replace("supports(Selected[M].Key)", "supports(Selected[M])");
    let [a, b]: [Outcome; 2] = outcomes(&no_member, &["A", "B"]).try_into().unwrap();
    assert_eq!(a, b);
    let one = r1.replace(
        "specialize[module X] module Selected[Holder[Holder[X]]] {}\n",
        "",
    );
    let [a, b]: [Outcome; 2] = outcomes(&one, &["A", "B"]).try_into().unwrap();
    assert_eq!(a, b, "one candidate keeps the single-candidate route: Text");
}

/// Former containment case 451: every Probe result is Text, while the direct
/// missing-member query remains hard. The Python reference at 521a8b0 confirms all
/// three cases: supports checks validity, including a false-valued concept result.
#[test]
fn p3_001_program_451_restores_each_selection_in_both_query_orders() {
    let source = lines(&[
        "concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(true) module F[type T] requires supports(C[T]) {} world App {public create F[Integer] as primary public create F[Text] as exact public create F[list[Integer]] as partial} create App as app build mainBuild {world app}",
        "module Probe[type T] {public alias R = Integer}",
        "specialize[type T] module Probe[T] requires supports(F[T]) {public alias R = Text}",
        "module Test {public alias A = Probe[Integer].R; public alias E = Probe[Text].R; public alias L = Probe[list[Integer]].R; public alias M = F[Integer].Missing; public alias I = Integer; public alias T = Text}",
    ]);
    for names in [["M", "A", "E", "L", "T"], ["L", "E", "A", "M", "T"]] {
        let results = outcomes(&source, &names);
        assert!(results[4].is_ok());
        for (name, result) in names.into_iter().zip(results.iter()) {
            if name == "M" {
                assert_eq!(
                    result,
                    &failure("E_MEMBER", "F has no member Missing", 4, 149)
                );
            } else {
                assert_eq!(result, &results[4]);
            }
        }
    }
}
