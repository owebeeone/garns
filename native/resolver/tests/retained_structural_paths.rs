//! Structural support through written arguments, captured modules and packs.
mod support;

use garns_resolver::templates::{Session, Term};
use support::{program, resolve};

/// Alias, expected alias or pending status, and expected error code on failure.
type Check = (&'static str, &'static str, &'static str);

// DR-12, OW-35 through OW-37. The failed head depends on the inherited
// Holder.V alone. Preserve the independent T read immediately after No.
const INHERITED_HEAD: Check = ("No", "T", "E_NO_SPECIALIZATION");

const SUM: &str = "module Sum[...Xs];
    specialize module Sum[] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Sum[H, T...] { public alias Result = H + Sum[T...].Result }";
const COUNT: &str = "module Count[...Xs];
    specialize module Count[] { public alias Result = 0 }
    specialize[type H, ...Tail] module Count[H, Tail...] { public alias Result = Count[Tail...].Result + 1 }";
const TUPLE: &str = "module Tuple[...Items] {}";
const LEN: &str = "
    module Len[module X];
    specialize module Len[Tuple[]] { public alias Result = 0 }
    specialize[value H:Integer, ...T] module Len[Tuple[H, T...]] { public alias Result = Len[Tuple[T...]].Result + 1 }";

fn programs() -> Vec<(&'static str, String, Vec<Check>)> {
    vec![
        (
            "captured and written elements in a pack support child",
            format!("{SUM}
            module One[value K] {{ public alias Result = Text }}
            specialize[value K] module One[K] requires supports(Sum[K]) {{ public alias Result = Integer }}
            module Many[value K] {{ public alias Result = Text }}
            specialize[value K] module Many[K] requires supports(Sum[K, 2, 3]) {{ public alias Result = Integer }}
            module Written[value K] {{ public alias Result = Text }}
            specialize[value K] module Written[K] requires supports(Sum[\"w\", K]) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias OneGood = One[2].Result; public alias OneBad = One[\"x\"].Result;
                public alias ManyGood = Many[2].Result; public alias ManyBad = Many[true].Result;
                public alias WrittenBad = Written[1].Result }}"),
            vec![
                ("OneGood", "I", ""),
                ("OneBad", "T", ""),
                ("ManyGood", "I", ""),
                ("ManyBad", "T", ""),
                ("WrittenBad", "", "E_NO_SPECIALIZATION"),
            ],
        ),
        (
            "empty, one and many type elements in a support child",
            format!("{COUNT}
            module Zero[type X] {{ public alias Result = Text }}
            specialize[type X] module Zero[X] requires supports(Count[]) {{ public alias Result = Count[].Result }}
            module Mixed[type X] {{ public alias Result = Text }}
            specialize[type X] module Mixed[X] requires supports(Count[X, Integer, X]) {{ public alias Result = Count[X, Integer, X].Result }}
            module Test {{ public alias Z = Zero[Text].Result; public alias E0 = 0;
                public alias M = Mixed[Boolean].Result; public alias E3 = 3 }}"),
            vec![("Z", "E0", ""), ("M", "E3", "")],
        ),
        (
            "pending captured element in a pack support child",
            format!("{SUM}
            module Holder[value V] {{
                public module P[value K] {{ public alias Result = Text }}
                specialize[value K] module P[K] requires supports(Sum[V, K]) {{ public alias Result = Integer }}
                public alias Result = P[1].Result
            }}
            module Test {{ public alias Open = Holder.Result; public alias Yes = Holder[2].Result;
                public alias No = Holder[\"x\"].Result; public alias I = Integer; public alias T = Text }}"),
            vec![
                ("Open", "PENDING", ""),
                ("Yes", "I", ""),
                INHERITED_HEAD,
            ],
        ),
        (
            "concept body over a pack support child",
            format!("{SUM}
            concept SumOk[value N] = supports(Sum[N, 1])
            module Test {{ public alias Good = SumOk[2]; public alias Bad = SumOk[\"x\"];
                public alias Yes = true; public alias No = false }}"),
            vec![("Good", "Yes", ""), ("Bad", "No", "")],
        ),
        (
            "nested constructor captures",
            format!("{TUPLE}
            module Pair[module X, module Y] {{ public alias Result = Text }}
            specialize[...A, type T, ...B] module Pair[Tuple[A...], Tuple[T, B...]] {{ public alias Result = T }}
            module Test {{ public alias T = Text; public alias I = Integer; public alias B = Boolean;
                public alias EmptyBoth = Pair[Tuple[], Tuple[Boolean]].Result;
                public alias Many = Pair[Tuple[Integer, Text], Tuple[Integer, Text, Boolean]].Result;
                public alias NoT = Pair[Tuple[Integer], Tuple[]].Result }}"),
            vec![
                ("EmptyBoth", "B", ""),
                ("Many", "I", ""),
                ("NoT", "T", ""),
            ],
        ),
        (
            "written versus captured nested elements, admission and ambiguity",
            format!("{TUPLE}
            module Box[module X] {{ public alias Result = Text }}
            specialize[...R] module Box[Tuple[Integer, R...]] {{ public alias Result = Integer }}
            specialize[value N:Integer] module Box[Tuple[N]] {{ public alias Result = N }}
            module Amb[module X] {{ public alias Result = Text }}
            specialize[type A] module Amb[Tuple[A, Integer]] {{ public alias Result = A }}
            specialize[type B] module Amb[Tuple[Integer, B]] {{ public alias Result = B }}
            module Test {{ public alias T = Text; public alias I = Integer; public alias Seven = 7;
                public alias Written = Box[Tuple[Integer, Text]].Result;
                public alias Captured = Box[Tuple[7]].Result;
                public alias CapturedBad = Box[Tuple[\"x\"]].Result;
                public alias Neither = Box[Tuple[Text]].Result;
                public alias Ambiguous = Amb[Tuple[Integer, Integer]].Result;
                public alias Left = Amb[Tuple[Text, Integer]].Result }}"),
            vec![
                ("Written", "I", ""),
                ("Captured", "Seven", ""),
                ("CapturedBad", "T", ""),
                ("Neither", "T", ""),
                ("Ambiguous", "", "E_SPECIALIZATION_AMBIGUOUS"),
                ("Left", "T", ""),
            ],
        ),
        (
            "nested constructor callee of a support guard with a captured module",
            format!("{TUPLE}{LEN}
            module Use[module M] {{ public alias Result = Text }}
            specialize[module M] module Use[M] requires supports(Len[M]) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Good = Use[Tuple[1, 2]].Result; public alias Empty = Use[Tuple[]].Result;
                public alias Bad = Use[Tuple[\"x\"]].Result; public alias Tail = Use[Tuple[1, \"x\"]].Result;
                public alias Other = Use[Integer].Result }}"),
            vec![
                ("Good", "I", ""),
                ("Empty", "I", ""),
                ("Bad", "T", ""),
                ("Tail", "I", ""),
                ("Other", "", "E_ARGUMENT_KIND"),
            ],
        ),
        (
            "captured constructor module beside a scalar guard",
            format!("{TUPLE}
            module Chk[module X];
            specialize module Chk[Tuple[1, 2]] {{ public alias Result = Integer }}
            module Use[module M, value K] {{ public alias Result = Text }}
            specialize[module M, value K] module Use[M, K] requires supports(Chk[M]) and evaluate(K > 0) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Both = Use[Tuple[1, 2], 1].Result; public alias Zero = Use[Tuple[1, 2], 0].Result;
                public alias Other = Use[Tuple[3], 1].Result }}"),
            vec![
                ("Both", "I", ""),
                ("Zero", "T", ""),
                ("Other", "T", ""),
            ],
        ),
        (
            "written constructor argument of a support guard is retained",
            format!("{TUPLE}{LEN}
            module Use[value K] {{ public alias Result = Text }}
            specialize[value K] module Use[K] requires supports(Len[Tuple[K, 2]]) {{ public alias Result = Integer }}
            module Test {{ public alias I = Integer; public alias T = Text;
                public alias Good = Use[1].Result; public alias Bad = Use[\"x\"].Result }}"),
            vec![("Good", "I", ""), ("Bad", "T", "")],
        ),
    ]
}

fn check(
    session: &mut Session<'_>,
    scope: garns_resolver::declarations::model::ScopeId,
    item: Check,
    label: &str,
) {
    let (alias, expected, code) = item;
    let actual = resolve(session, scope, alias);
    if item == INHERITED_HEAD {
        let error = actual.unwrap_err();
        assert_eq!(
            (error.code, error.file.as_str(), error.line, error.column),
            (code, "/p/main.garns", 6, 70)
        );
        assert!(error.related.is_empty());
        let text = resolve(session, scope, expected).unwrap();
        assert!(
            matches!(session.store.term(text), Term::Nominal { symbol, .. }
            if session.core.symbol(*symbol).name == "Text")
        );
        return;
    }
    let outcome = match (&actual, expected) {
        (Err(error), "") => error.code == code,
        (Ok(term), "PENDING") => session.store.contains_dependent(*term),
        (Ok(term), want) if !want.is_empty() && want != "PENDING" => {
            resolve(session, scope, want).ok() == Some(*term)
        }
        _ => false,
    };
    assert!(
        outcome,
        "{label}: {alias}: {:?}",
        actual.map_err(|e| e.code)
    );
}

#[test]
fn structural_forms_select_or_reject_as_expected() {
    for (label, source, checks) in programs() {
        program(&source, |s, scope| {
            for &item in &checks {
                check(s, scope, item, label);
            }
        });
    }
}

/// Both cold orders agree and a warm pass adds no scheduler entries.
#[test]
fn caller_order_and_warm_repeats_reuse_completed_structural_work() {
    for (label, source, checks) in programs() {
        for reverse in [false, true] {
            program(&source, |s, scope| {
                let mut order = checks.clone();
                if reverse {
                    order.reverse();
                }
                for &item in &order {
                    check(s, scope, item, label);
                }
                let cold = s.route_audit.scheduler.clone();
                let cold_tasks = s.metrics().1.unique_tasks;
                assert!(cold_tasks > 0, "{label}: cold");
                for &item in &order {
                    check(s, scope, item, label);
                }
                assert_eq!(s.metrics().1.unique_tasks, cold_tasks, "{label}: warm");
                assert_eq!(cold, s.route_audit.scheduler, "{label}: warm");
            });
        }
    }
}

fn check_result(source: &str, alias: &str, expected: &str) {
    program(source, |s, scope| {
        let want = resolve(s, scope, expected).unwrap();
        assert_eq!(resolve(s, scope, alias).unwrap(), want, "{alias}");
    });
}

fn written_support(size: usize) {
    let items = vec!["Integer"; size - 1].join(", ");
    check_result(
        &format!("{COUNT}
        module Use[type K] {{ public alias Result = Text }}
        specialize[type K] module Use[K] requires supports(Count[K, {items}]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[Text].Result; public alias I = Integer }}"),
        "A",
        "I",
    )
}

fn nested_tail(size: usize) {
    let items = (1..=size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    check_result(
        &format!(
            "{TUPLE}{LEN}
        module Test {{ public alias A = Len[Tuple[{items}]].Result; public alias N = {size} }}"
        ),
        "A",
        "N",
    )
}

fn captured_module_support(size: usize) {
    let items = (1..=size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ");
    check_result(
        &format!("{TUPLE}{LEN}
        module Use[module M] {{ public alias Result = Text }}
        specialize[module M] module Use[M] requires supports(Len[M]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Use[Tuple[{items}]].Result; public alias I = Integer }}"),
        "A",
        "I",
    )
}

/// Full-size conformance generator `structural_paths/written_support`
#[test]
fn written_pack_elements_can_follow_a_capture_in_a_guard() {
    written_support(8);
    written_support(32);
}

/// Full-size conformance generator `structural_paths/captured_module_support`
#[test]
fn captured_constructor_elements_reach_a_support_guard() {
    captured_module_support(8);
    captured_module_support(32);
}

/// Full-size conformance generator `structural_paths/nested_tail`
#[test]
fn nested_constructor_patterns_recurse_on_the_tail() {
    nested_tail(8);
    nested_tail(32);
}

fn numbers(size: usize) -> String {
    (1..=size)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The parents share a constructor child with an explicit pattern.
fn fanout_source(size: usize) -> String {
    fanout_source_with(size, false)
}

/// With `reject`, the shared alias differs from the child pattern in its last
/// element, so every parent's support guard fails and its candidate rejects.
fn fanout_source_with(size: usize, reject: bool) -> String {
    let mut source = format!(
        "{TUPLE}
        module Chk[module X];
        specialize module Chk[Tuple[{}]] {{ public alias Result = Integer }}\n",
        numbers(size)
    );
    let mut aliases = String::new();
    for j in 0..size {
        source += &format!("module F{j}[module M] {{ public alias Result = Text }}
            specialize[module M] module F{j}[M] requires supports(Chk[M]) {{ public alias Result = Integer }}\n");
        aliases += &format!("public alias A{j} = F{j}[TT].Result; ");
    }
    let actual = if reject {
        format!("{}, 0", numbers(size - 1))
    } else {
        numbers(size)
    };
    source += &format!(
        "module Test {{ public alias TT = Tuple[{actual}]; public alias I = Integer; public alias T = Text; {aliases} }}"
    );
    source
}

fn fanout(size: usize) {
    fanout_with(size, false)
}

fn fanout_with(size: usize, reject: bool) {
    let source = fanout_source_with(size, reject);
    program(&source, |s, scope| {
        let want = resolve(s, scope, if reject { "T" } else { "I" }).unwrap();
        for j in 0..size {
            assert_eq!(resolve(s, scope, &format!("A{j}")).unwrap(), want);
        }
    });
}

/// Nested support guards over one captured module.
fn chain_source(size: usize) -> String {
    let mut source = format!(
        "{TUPLE}
        module C0[module X];
        specialize module C0[Tuple[{}]] {{ public alias Result = Integer }}\n",
        numbers(size)
    );
    for k in 1..=size {
        source += &format!("module C{k}[module M] {{ public alias Result = Text }}
            specialize[module M] module C{k}[M] requires supports(C{}[M]) {{ public alias Result = Integer }}\n", k - 1);
    }
    source += &format!(
        "module Test {{ public alias A = C{size}[Tuple[{}]].Result; public alias I = Integer }}",
        numbers(size)
    );
    source
}

fn chain(size: usize) {
    check_result(&chain_source(size), "A", "I")
}

/// Support recursion over expansions: each level's guard composes the tail's
/// cause, and each level adds a distinct head-element witness.
fn walk_source(size: usize) -> String {
    format!("module Walk[...Xs];
        specialize module Walk[] {{ public alias Result = Integer }}
        specialize[value H:Integer, ...T] module Walk[H, T...] requires supports(Walk[T...]) {{ public alias Result = Integer }}
        module Test {{ public alias A = Walk[{}].Result; public alias I = Integer }}", numbers(size))
}

fn walk(size: usize) {
    check_result(&walk_source(size), "A", "I")
}

#[test]
fn fanout_chain_and_walk_resolve_the_expected_result() {
    for (label, source, aliases) in [
        (
            "fan-out",
            fanout_source(12),
            (0..12).map(|j| format!("A{j}")).collect::<Vec<_>>(),
        ),
        ("chain", chain_source(12), vec!["A".to_owned()]),
        ("walk", walk_source(12), vec!["A".to_owned()]),
    ] {
        program(&source, |s, scope| {
            let want = resolve(s, scope, "I").unwrap();
            for alias in &aliases {
                assert_eq!(resolve(s, scope, alias).unwrap(), want, "{label}: {alias}");
            }
        });
    }
}

/// Full-size conformance generator `structural_paths/fanout`
#[test]
fn parents_accept_a_shared_child() {
    fanout(8);
    fanout(32);
}

/// Full-size conformance generator `structural_paths/fanout:reject`
#[test]
fn parents_reject_a_shared_child_with_a_mismatched_last_element() {
    fanout_with(8, true);
    fanout_with(32, true);
}

/// Full-size conformance generator `structural_paths/chain`
#[test]
fn a_chain_of_guards_accepts_the_captured_module() {
    chain(8);
    chain(32);
}

/// Full-size conformance generator `structural_paths/walk`
#[test]
fn support_guards_recurse_over_expansions() {
    walk(8);
    walk(32);
}
