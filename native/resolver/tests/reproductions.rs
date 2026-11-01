//! Reproductions of the defects in dev-docs/RustResolver-ConvergenceReview-2026-11-01.md
//! (F1, F2, F3). Each test asserts the required final behavior from the continuation
//! instructions (revision 2, Stage 1.1). Stage 3 slice 1 restores the required
//! selection outcomes and keeps these reproductions in the normal suite. The
//! P3-001 tests after F3 hold the `c46fa30` outcomes of valid programs that the Stages
//! 2-4 reviews (Code P3-1, State P3-1) found reaching the F1 containment (seam T-S01).
mod support;
use garns_resolver::templates::TermId;
use support::{program, resolve};

const F1_SECOND_CANDIDATE: &str =
    "specialize[value Head:Integer, ...Tail] module Selected[Head, Tail...] {}\n";

fn f1_source(second_candidate: bool, second_first: bool) -> String {
    let first = "specialize[module Head, ...Tail] module Selected[Head, Tail...] {}\n";
    let candidates = match (second_candidate, second_first) {
        // Preserve diagnostic coordinates while changing the candidate set.
        (false, _) => format!("{first}\n"),
        (true, false) => format!("{first}{F1_SECOND_CANDIDATE}"),
        (true, true) => format!("{F1_SECOND_CANDIDATE}{first}"),
    };
    format!(
        "module Present {{}}\nmodule Selected[...Xs] {{}}\n{candidates}\
         module Choose[module M] {{public alias Result = Integer}}\n\
         specialize[module M] module Choose[M]\n    requires supports(Selected[Integer, M].Key)\n    {{public alias Result = Text}}\n\
         module Test {{\n    public alias A = Choose[Present].Result\n    public alias B = Integer\n}}\n"
    )
}

/// (code, message, line, column) of the diagnostic `Test.A` produces, or None on success.
fn f1_outcome(source: &str) -> Option<(String, String, usize, usize)> {
    let mut outcome = None;
    program(source, |s, scope| {
        outcome = resolve(s, scope, "A")
            .err()
            .map(|d| (d.code.to_owned(), d.message.clone(), d.line, d.column));
    });
    outcome
}

/// Row P3-001 (F1): an independent missing-member error stays hard whether or not a
/// second, provably inapplicable candidate exists, and in either candidate order.
#[test]
fn f1_inapplicable_candidates_cannot_soften_an_independent_member_error() {
    let single = f1_outcome(&f1_source(false, false))
        .expect("the single-candidate variant must fail with E_MEMBER");
    assert_eq!(single.0, "E_MEMBER", "{single:?}");
    assert!(single.1.contains("Key"), "{single:?}");
    for (label, second_first) in [
        ("second candidate after", false),
        ("second candidate before", true),
    ] {
        let outcome = f1_outcome(&f1_source(true, second_first));
        assert_eq!(
            outcome.as_ref(),
            Some(&single),
            "{label}: an inapplicable candidate changed the hard E_MEMBER"
        );
    }
}

fn f2_source(per_group: usize) -> String {
    let mut formals: Vec<String> = (0..per_group)
        .map(|i| format!("type A{i}=Integer"))
        .collect();
    formals.extend((0..per_group).map(|i| format!("type B{i}=A{i}")));
    format!(
        "module Target[{}] {{}} \
         module Choose[type T] {{public alias Result=Integer}} \
         specialize[type T] module Choose[T] requires supports(Target[]) \
         {{public alias Result=Text}} \
         module Test {{public alias A=Choose[Integer].Result}}",
        formals.join(",")
    )
}

fn f2_causal_steps(per_group: usize) -> u64 {
    let mut steps = 0;
    program(&f2_source(per_group), |s, scope| {
        resolve(s, scope, "A").expect("the F2 program is valid and must resolve");
        steps = s.uses.environment_steps;
    });
    steps
}

/// Row P3-002 (F2): first lookups of distinct earlier defaults stay linear. A fourfold
/// increase may grow the work at most 4.5 times (plan R2, lines 79-82).
#[test]
fn f2_distinct_earlier_defaults_keep_causal_lookup_linear() {
    let small = f2_causal_steps(256);
    let large = f2_causal_steps(1_024);
    assert!(small > 0, "the probe must exercise causal lookup");
    assert!(
        large as f64 <= 4.5 * small as f64,
        "causal environment steps grew {large} / {small} = {:.1}x for 4x the formals",
        large as f64 / small as f64
    );
}

const F3_SOURCE: &str = "module Box[type T] {}\n\
module Selected[...Xs] {}\n\
specialize[module G[type T]] module Selected[G] {}\n\
module Choose[module F[type T]] {public alias Result = Integer}\n\
specialize[module F[type T]] module Choose[F]\n    requires supports(Selected[F].Key)\n    {public alias Result = Text}\n\
module Test {\n    public alias A = Choose[Box].Result\n    public alias B = Integer\n}\n";

/// Row P3-003 (F3): a family-signature decision fixed by the declared signature is type
/// evidence, not value evidence, so the missing member stays a hard error.
#[test]
fn f3_fixed_family_signature_keeps_the_missing_member_hard() {
    let outcome = f1_outcome(F3_SOURCE);
    let (code, message, _, _) = outcome.expect("Test.A must fail with a hard E_MEMBER");
    assert_eq!(code, "E_MEMBER");
    assert!(message.contains("Key"), "{message}");
}

type Outcome = Result<TermId, (String, String, usize, usize)>;

/// Source text from lines, each ended by a newline.
fn lines(lines: &[&str]) -> String {
    lines.iter().map(|line| format!("{line}\n")).collect()
}

/// Each `Test.<name>`'s outcome, in order, resolved cold and then warm; both must agree.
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

const SEL_TWO_CANDIDATES: [&str; 3] = [
    "module Sel[type X, type Y] {}",
    "specialize[type Y] module Sel[Integer, Y] {public alias Key = Y}",
    "specialize[type Y] module Sel[Text, Y] {public alias Key = Y}",
];

/// `Test` with `A` querying `Choose[<actual>]`, and `I` and `T` naming the results.
fn choose_test(actual: &str) -> String {
    lines(&[
        "module Test {",
        &format!("    public alias A = Choose[{actual}].Result"),
        "    public alias I = Integer",
        "    public alias T = Text",
        "}",
    ])
}

/// Row P3-001 (Stages 2-4 review, Code P3-1, program D3): the default-member idiom, a
/// primary that declares `Key` beside two specializations, keeps `Choose[Boolean]`'s
/// guarded specialization: `Text`, as at `c46fa30`.
#[test]
fn p3_001_d3_default_member_fallback_resolves_text() {
    let source = lines(&[
        "module Sel[type X] {public alias Key = Boolean}",
        "specialize module Sel[Integer] {public alias Key = Integer}",
        "specialize module Sel[Text] {public alias Key = Text}",
        "module Choose[type M] {public alias Result = Integer}",
        "specialize[type M] module Choose[M] requires supports(Sel[M].Key) {public alias Result = Text}",
    ]) + &choose_test("Boolean");
    let [a, t]: [Outcome; 2] = outcomes(&source, &["A", "T"]).try_into().unwrap();
    assert!(t.is_ok());
    assert_eq!(a, t);
}

/// Row P3-001 (Code P3-1, program P13A): `Sel[M, Integer]` falls back to its primary
/// because of `M` itself, so the missing `Key` rejects `Choose`'s candidate softly and
/// `Choose[Boolean]` keeps its primary: `Integer`, as at `c46fa30`.
#[test]
fn p3_001_p13a_dependent_fallback_rejects_softly() {
    let guard = [
        "module Choose[type M] {public alias Result = Integer}",
        "specialize[type M] module Choose[M] requires supports(Sel[M, Integer].Key) {public alias Result = Text}",
    ];
    let source = lines(&[&SEL_TWO_CANDIDATES[..], &guard[..]].concat()) + &choose_test("Boolean");
    let [a, i]: [Outcome; 2] = outcomes(&source, &["A", "I"]).try_into().unwrap();
    assert!(i.is_ok());
    assert_eq!(a, i);
}

/// Row P3-001 (Code P3-1, program P17b): after a dependent primary fallback of
/// `Sel[Boolean, M]`, the independent missing member `Box.Missing` stays a hard
/// `E_MEMBER` at its authored position, as at `c46fa30`.
#[test]
fn p3_001_p17b_later_independent_member_error_stays_hard() {
    let guard = [
        "module Box {}",
        "module Pair[module X, type Y] {}",
        "module Choose[type M] {public alias Result = Integer}",
        "specialize[type M] module Choose[M] requires supports(Pair[Sel[Boolean, M], Box.Missing]) {public alias Result = Text}",
    ];
    let source = lines(&[&SEL_TWO_CANDIDATES[..], &guard[..]].concat()) + &choose_test("Integer");
    let missing = ("E_MEMBER", "Box has no member Missing", 7, 80);
    let [a]: [Outcome; 1] = outcomes(&source, &["A"]).try_into().unwrap();
    let a = a.expect_err("an independent missing member is a hard error");
    assert_eq!((a.0.as_str(), a.1.as_str(), a.2, a.3), missing);
}

/// Row P3-001 (Stages 2-4 review, State P3-1, program R1): an existing-language primary
/// fallback among two candidates that supplies `Key` keeps `Choose[Present]`'s guarded
/// specialization: `Text`, as at `c46fa30`.
#[test]
fn p3_001_r1_existing_language_fallback_resolves_text() {
    let source = lines(&[
        "module Present {}",
        "module Holder[module X] {}",
        "module Selected[module Item] {public alias Key = Integer}",
        "specialize[module X] module Selected[Holder[X]] {}",
        "specialize[module X] module Selected[Holder[Holder[X]]] {}",
        "module Choose[module M] {public alias Result = Integer}",
        "specialize[module M] module Choose[M] requires supports(Selected[M].Key) {public alias Result = Text}",
        "module Test {public alias A = Choose[Present].Result; public alias B = Text; public alias D = Selected[Present].Key}",
    ]);
    let [a, b]: [Outcome; 2] = outcomes(&source, &["A", "B"]).try_into().unwrap();
    assert!(b.is_ok());
    assert_eq!(a, b);
}

/// Row P3-001 (State P3-1, context-free batch program 451 with the reviewer's probe
/// aliases): `F[Integer]` selects its primary, whose `requires supports(C[T])` holds, so
/// `F[Integer].Missing` outside any probe is `E_MEMBER` "F has no member Missing" and
/// `Probe[Integer]` keeps its guarded specialization, `Text`, as at `c46fa30`.
#[test]
fn p3_001_program_451_direct_missing_member_stays_e_member() {
    let source = lines(&[
        "concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(true) module F[type T] requires supports(C[T]) {} world App {public create F[Integer] as primary public create F[Text] as exact public create F[list[Integer]] as partial} create App as app build mainBuild {world app}",
        "module Probe[type T] {public alias R = Integer}",
        "specialize[type T] module Probe[T] requires supports(F[T]) {public alias R = Text}",
        "module Test {public alias A = Probe[Integer].R; public alias M = F[Integer].Missing; public alias T = Text}",
    ]);
    let [m, a, t]: [Outcome; 3] = outcomes(&source, &["M", "A", "T"]).try_into().unwrap();
    let m = m.expect_err("F has no member Missing");
    assert_eq!(
        (m.0.as_str(), m.1.as_str()),
        ("E_MEMBER", "F has no member Missing")
    );
    assert!(t.is_ok());
    assert_eq!(a, t);
}

/// P3-001, review P17: the independent wrong-kind sibling remains a hard error after
/// an unguarded primary fallback. The application anchor is kept, as at the baseline.
#[test]
fn p3_001_p17_later_independent_kind_error_stays_hard() {
    let guard = [
        "module Box {}",
        "module Pair[module X, type Y] {}",
        "module Choose[type M] {public alias Result = Integer}",
        "specialize[type M] module Choose[M] requires supports(Pair[Sel[Boolean, M], Box]) {public alias Result = Text}",
    ];
    let source = lines(&[&SEL_TWO_CANDIDATES[..], &guard[..]].concat()) + &choose_test("Integer");
    let [a]: [Outcome; 1] = outcomes(&source, &["A"]).try_into().unwrap();
    let a = a.expect_err("an independent kind mismatch is a hard error");
    assert_eq!((a.0.as_str(), a.2, a.3), ("E_ARGUMENT_KIND", 7, 59));
}
