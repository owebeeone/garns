//! Stage 2 containment of review finding F1 (continuation instructions, revision 2;
//! ledger row P3-011). Until Stage 3 records rejection decisions, a primary fallback
//! among several candidates whose inputs carry evidence has no representable
//! explanation. It must then be a hard result: the final `E_MEMBER` of row P3-001 or the
//! explicit unsupported service (seam T-S01), never a silent success and never a hard
//! error the program does not have. A fallback whose receiver and supplied arguments are
//! closed in every facet keeps its `c46fa30` explanation (Stages 2-4 review, Code P2-1).
mod support;
use garns_resolver::templates::TermId;
use support::{program, resolve};

const MODULE_HEAD: &str = "specialize[module Head, ...Tail] module Selected[Head, Tail...] {}\n";
const VALUE_HEAD: &str =
    "specialize[value Head:Integer, ...Tail] module Selected[Head, Tail...] {}\n";
const UNSUPPORTED: (&str, &str) = (
    "E_CONSTANT_UNSUPPORTED",
    "multiple selected candidates need selection-use recipes",
);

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

fn unsupported(line: usize, column: usize) -> Outcome {
    failure(UNSUPPORTED.0, UNSUPPORTED.1, line, column)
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
    assert!(
        outcome == UNSUPPORTED
            || (outcome == ("E_MEMBER", "Selected has no member Key") && after.2 == 7),
        "{after:?}"
    );
}

/// Row P3-011 contrast: when a supplied argument does decide the fallback, containment
/// reports the unsupported service rather than a hard error the program lacks. Stage 3
/// may replace it with the correct soft rejection, which selects `Choose`'s primary.
#[test]
fn p3_011_a_dependent_fallback_is_unsupported_never_a_wrong_hard_error() {
    let source = "module Present {}\nmodule Absent {}\nmodule Selected[...Xs] {}\n\
         specialize[...Tail] module Selected[Present, Tail...] {public alias Key = Integer}\n\
         specialize[value Head:Integer, ...Tail] module Selected[Head, Tail...] {}\n\
         module Choose[module M] {public alias Result = Integer}\n\
         specialize[module M] module Choose[M] requires supports(Selected[M].Key) {public alias Result = Text}\n\
         module Test {\n    public alias A = Choose[Absent].Result\n    public alias B = Integer\n}\n";
    program(source, |s, scope| {
        let integer = resolve(s, scope, "B").unwrap();
        for _ in 0..2 {
            match resolve(s, scope, "A") {
                Ok(term) => assert_eq!(term, integer, "a soft rejection selects the primary"),
                Err(diagnostic) => assert_eq!(
                    (diagnostic.code, diagnostic.message.as_str()),
                    UNSUPPORTED,
                    "{diagnostic:?}"
                ),
            }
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

/// Seam T-S01, rows P3-011 and P3-001 (Stages 2-4 review, State P3-1): program R1, an
/// existing-language primary fallback among two candidates whose supplied argument
/// carries evidence, is contained with or without the member access, cold and warm.
/// `c46fa30` resolved `Test.A` to `Text`; the held-back
/// `reproductions::p3_001_r1_existing_language_fallback_resolves_text` keeps that
/// outcome for Stage 3. Direct resolution and the single-candidate control are unchanged.
#[test]
fn t_s01_p3_011_p3_001_r1_fallback_is_contained() {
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
    assert_eq!(a, unsupported(7, 65));
    assert!(b.is_ok() && i.is_ok() && b != i);
    assert_eq!(
        d, i,
        "direct resolution of Selected[Present].Key is unchanged"
    );
    let no_member = r1.replace("supports(Selected[M].Key)", "supports(Selected[M])");
    assert_eq!(outcomes(&no_member, &["A"]), [unsupported(7, 65)]);
    let one = r1.replace(
        "specialize[module X] module Selected[Holder[Holder[X]]] {}\n",
        "",
    );
    let [a, b]: [Outcome; 2] = outcomes(&one, &["A", "B"]).try_into().unwrap();
    assert_eq!(a, b, "one candidate keeps the single-candidate route: Text");
}

/// Seam T-S01, rows P3-011 and P3-001 (Stages 2-4 review, State P3-1): context-free batch
/// program 451, whose primary `F` requires `supports(C[T])` of a concept with two
/// specializations, with the reviewer's probe aliases. The primary fallback of `C[T]` is
/// contained for `F[Integer].Missing` outside any probe and inside `Probe[Integer]`, in
/// both resolution orders, cold and warm. `c46fa30` gave `E_MEMBER` "F has no member
/// Missing" and `Text`; the held-back
/// `reproductions::p3_001_program_451_direct_missing_member_stays_e_member` keeps the
/// former for Stage 3. `Probe[Text]` and `Probe[list[Integer]]` select a specialization
/// among two candidates, which `c46fa30` already reported as unsupported.
#[test]
fn t_s01_p3_011_p3_001_program_451_fallback_is_contained() {
    let source = lines(&[
        "concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(true) module F[type T] requires supports(C[T]) {} world App {public create F[Integer] as primary public create F[Text] as exact public create F[list[Integer]] as partial} create App as app build mainBuild {world app}",
        "module Probe[type T] {public alias R = Integer}",
        "specialize[type T] module Probe[T] requires supports(F[T]) {public alias R = Text}",
        "module Test {public alias A = Probe[Integer].R; public alias E = Probe[Text].R; public alias L = Probe[list[Integer]].R; public alias M = F[Integer].Missing; public alias I = Integer; public alias T = Text}",
    ]);
    let contained = vec![unsupported(1, 172); 4];
    assert_eq!(outcomes(&source, &["M", "A", "E", "L"]), contained);
    assert_eq!(outcomes(&source, &["L", "E", "A", "M"]), contained);
}
