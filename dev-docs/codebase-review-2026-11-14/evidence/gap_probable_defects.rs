//! Review gap check (not part of the lane): executes three defects that the
//! first review round found by reading only (BM-4, F5, alias admission key).
//! Every test asserts the outcome the documented rules require, so a FAILED
//! test here is a reproduced defect. Tests named `*_control_*` are expected to
//! pass and show that the neighbouring shape works.
//!
//! Rules relied on (lane dev-docs):
//! - BM-4: VariadicTemplates-ImplementationPlan-DRAFT.md D3 item 4 (several
//!   expansions and written arguments concatenate in order) and D2 (fixed
//!   formals bind first, positionally); VariadicTemplates-DRAFT.md "Forwarding
//!   and expansion" (an empty expansion inserts zero arguments).
//! - F5: RustResolver-CausalContract.md line 7 and VariadicTemplates-DRAFT.md
//!   329-331 (a dependent mismatch must not hide an independent invalid later
//!   element); RustResolver-DecisionRequests.md D-24 and D-25 (member aliases
//!   are transparent to evidence; concrete failures remain hard).
//! - Alias admission: RustResolver-CausalContract.md T-L105 (transparent
//!   aliases preserve module/type categories); E_INTERNAL is not a language
//!   outcome, and results must not depend on query order.
mod support;

use garns_resolver::resolved_graph::{RootRequest, resolve_program};
use garns_resolver::templates::{Session, Term, TermId};
use garns_syntax::Parser;
use garns_values::Constant;

fn value(value: &Constant) -> String {
    match value {
        Constant::Integer(value) => value.to_string(),
        Constant::Boolean(value) => value.to_string(),
        Constant::Text(value) => serde_json::to_string(value.as_str()).unwrap(),
        Constant::List(value) => format!(
            "[{}]",
            value
                .items()
                .iter()
                .map(self::value)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Same text view as the old template_goldens runner (b836420).
fn result(session: &Session<'_>, term: TermId) -> String {
    let term = session.store.unalias(term);
    match session.store.term(term) {
        Term::Declared { reference, .. } => result(session, *reference),
        Term::Nominal { symbol, .. } | Term::Bound { symbol, .. } | Term::Family { symbol, .. } => {
            session.core.symbol(*symbol).name.clone()
        }
        Term::FamilyView { family, .. } => result(session, *family),
        Term::Application {
            family, arguments, ..
        } => {
            let mut values = Vec::new();
            for term in session.store.elements(*arguments) {
                if let Term::Pack(pack) = *session.store.term(term) {
                    values.extend(
                        session
                            .store
                            .elements(pack)
                            .map(|term| result(session, term)),
                    );
                } else {
                    values.push(result(session, term));
                }
            }
            format!("{}[{}]", result(session, *family), values.join(", "))
        }
        Term::Constant { .. } => value(session.constant_value(term).unwrap()),
        other => format!("<unrenderable {other:?}>"),
    }
}

/// Evaluates the named queries in the given order, twice (cold then warm), in
/// one session, and returns every (query, outcome) observation.
fn observe(source: &str, order: &[&str]) -> Vec<(String, String)> {
    let (send, receive) = std::sync::mpsc::channel();
    let order: Vec<String> = order.iter().map(|name| (*name).to_owned()).collect();
    support::program(source, move |session, scope| {
        let mut seen = Vec::new();
        for _ in 0..2 {
            for name in &order {
                let outcome = match support::resolve(session, scope, name) {
                    Ok(term) => result(session, term),
                    Err(error) => format!("error {} ({})", error.code, error.message),
                };
                seen.push((name.clone(), outcome));
            }
        }
        send.send(seen).unwrap();
    });
    receive.recv().unwrap()
}

/// `expected` gives each query's required outcome; an `error CODE` expectation
/// matches on the code. Checked in the written order, the reverse order, and
/// with each query alone in a fresh session.
fn check(label: &str, source: &str, expected: &[(&str, &str)]) {
    let names: Vec<&str> = expected.iter().map(|(name, _)| *name).collect();
    let mut reversed = names.clone();
    reversed.reverse();
    let mut orders = vec![("declared", names.clone()), ("reversed", reversed)];
    for name in &names {
        orders.push(("alone", vec![*name]));
    }
    let mut wrong = Vec::new();
    for (kind, order) in orders {
        for (name, outcome) in observe(source, &order) {
            let want = expected.iter().find(|(query, _)| *query == name).unwrap().1;
            let matches = if want.starts_with("error ") {
                outcome == want || outcome.starts_with(&format!("{want} ("))
            } else {
                outcome == want
            };
            println!(
                "GAP {label} order={kind}:{} {name} = {outcome}{}",
                order.join(","),
                if matches { "" } else { "   <-- WRONG, rule requires: " }.to_owned()
                    + if matches { "" } else { want }
            );
            if !matches {
                wrong.push(format!(
                    "order={kind}:{} {name}: expected `{want}`, actual `{outcome}`",
                    order.join(",")
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{label}:\n  {}", wrong.join("\n  "));
}

/// The production entry (`resolve_program`), not the test-support session.
fn graph_state(source: &str, selector: &[&str]) -> String {
    let parser = Parser::embedded().unwrap();
    let files = vec![("main.garns".to_owned(), source.to_owned())];
    let requests = vec![RootRequest {
        file: "main.garns".to_owned(),
        selector: selector.iter().map(|name| (*name).to_owned()).collect(),
    }];
    match resolve_program(&parser, &files, &requests, 4096) {
        Ok(graph) => {
            let codes: Vec<_> = graph
                .diagnostics()
                .iter()
                .map(|diagnostic| diagnostic.code.to_string())
                .collect();
            format!("state={} diagnostics={codes:?}", graph.state())
        }
        Err(error) => format!("entry error {}", error.code()),
    }
}

// ---------------------------------------------------------------- BM-4

#[test]
fn bm4_one_element_expansion_then_written_argument_binds_two_fixed_formals() {
    check(
        "bm4-one",
        "module Pair[type A, type B] {}
        module F[...Xs] { public alias R = Pair[Xs..., Integer] }
        module Test { public alias one = F[Text].R; public alias Good = Integer }",
        &[("one", "Pair[Text, Integer]"), ("Good", "Integer")],
    );
}

#[test]
fn bm4_empty_expansion_then_two_written_arguments_binds_two_fixed_formals() {
    check(
        "bm4-zero",
        "module Pair[type A, type B] {}
        module F[...Xs] { public alias R = Pair[Xs..., Integer, Text] }
        module Test { public alias zero = F[].R; public alias Good = Integer }",
        &[("zero", "Pair[Integer, Text]"), ("Good", "Integer")],
    );
}

#[test]
fn bm4_written_expansion_written_binds_three_fixed_formals() {
    check(
        "bm4-middle",
        "module Triple[type A, type B, type C] {}
        module F[...Xs] { public alias R = Triple[Boolean, Xs..., Integer] }
        module Test { public alias mid = F[Text].R; public alias Good = Integer }",
        &[("mid", "Triple[Boolean, Text, Integer]"), ("Good", "Integer")],
    );
}

#[test]
fn bm4_value_formals_after_an_expansion() {
    check(
        "bm4-value",
        "module Pair[value A:Integer, value B:Integer] {}
        module F[...Xs] { public alias R = Pair[Xs..., 7] }
        module Test { public alias val = F[3].R; public alias Good = Integer }",
        &[("val", "Pair[3, 7]"), ("Good", "Integer")],
    );
}

#[test]
fn bm4_fixed_formal_then_pack_receiver_after_an_empty_expansion() {
    check(
        "bm4-fixed-then-pack",
        "module Lead[type A, ...Rest] {}
        module F[...Xs] { public alias R = Lead[Xs..., Integer, Text] }
        module Test { public alias ftp = F[].R; public alias Good = Integer }",
        &[("ftp", "Lead[Integer, Text]"), ("Good", "Integer")],
    );
}

#[test]
fn bm4_control_neighbouring_shapes_that_do_not_hit_the_cursor_hole() {
    check(
        "bm4-control-pack-slot",
        "module Tuple[...Items] {}
        module F[...Xs] { public alias R = Tuple[Xs..., Integer] }
        module Test { public alias ctl = F[Text].R }",
        &[("ctl", "Tuple[Text, Integer]")],
    );
    check(
        "bm4-control-written-first",
        "module Pair[type A, type B] {}
        module F[...Xs] { public alias R = Pair[Integer, Xs...] }
        module Test { public alias ctl = F[Text].R }",
        &[("ctl", "Pair[Integer, Text]")],
    );
    check(
        "bm4-control-expansion-only",
        "module Pair[type A, type B] {}
        module F[...Xs] { public alias R = Pair[Xs...] }
        module Test { public alias ctl = F[Text, Integer].R }",
        &[("ctl", "Pair[Text, Integer]")],
    );
}

#[test]
fn bm4_through_the_production_graph_entry() {
    let control = graph_state(
        "module Pair[type A, type B] { public alias Second = B }
        module F[...Xs] { public alias R = Pair[Integer, Xs...].Second }
        module Test { public alias one = F[Text].R }",
        &["Test", "one"],
    );
    let subject = graph_state(
        "module Pair[type A, type B] { public alias Second = B }
        module F[...Xs] { public alias R = Pair[Xs..., Integer].Second }
        module Test { public alias one = F[Text].R }",
        &["Test", "one"],
    );
    println!("GAP bm4-graph control(Pair[Integer, Xs...]) {control}");
    println!("GAP bm4-graph subject(Pair[Xs..., Integer]) {subject}");
    assert_eq!(control, "state=complete diagnostics=[]");
    assert_eq!(subject, control);
}

// ---------------------------------------------------------------- F5

const F5_PRELUDE: &str = "module Empty {}
module Bag[...Items] {}
module Pick[...Xs] {public alias Result=Text}
";

fn f5(alias: &str, probe: &str) -> String {
    format!(
        "{F5_PRELUDE}module Outer[...As] {{public module Inner[...Bs] {{
public alias {alias}
}}}}
specialize[...Xs] module Pick[Xs...] requires supports({probe}) {{public alias Result=Integer}}
module Test {{public alias A=Pick[Empty].Result; public alias Good=Text}}"
    )
}

/// The alias's own pack Cs is the candidate's input (soft); the enclosing
/// instance's Bs is written as the closed `Empty` in the probe (hard).
#[test]
fn f5_alias_template_dependent_failure_first_must_not_hide_the_fixed_failure() {
    check(
        "f5-alias-template-dependent-first",
        &f5(
            "Broken[...Cs]=Bag[Cs.Missing..., Bs.AlsoMissing...]",
            "Outer[Empty].Inner[Empty].Broken[Xs...]",
        ),
        &[("A", "error E_MEMBER"), ("Good", "Text")],
    );
}

#[test]
fn f5_control_alias_template_fixed_failure_first_is_hard() {
    check(
        "f5-alias-template-fixed-first",
        &f5(
            "Broken[...Cs]=Bag[Bs.AlsoMissing..., Cs.Missing...]",
            "Outer[Empty].Inner[Empty].Broken[Xs...]",
        ),
        &[("A", "error E_MEMBER"), ("Good", "Text")],
    );
}

#[test]
fn f5_control_alias_template_fixed_failure_alone_is_hard() {
    check(
        "f5-alias-template-only-fixed",
        &f5(
            "Broken[...Cs]=Bag[Cs..., Bs.AlsoMissing...]",
            "Outer[Empty].Inner[Empty].Broken[Xs...]",
        ),
        &[("A", "error E_MEMBER"), ("Good", "Text")],
    );
}

#[test]
fn f5_control_alias_template_two_dependent_failures_reject_the_candidate() {
    check(
        "f5-alias-template-both-dependent",
        &f5(
            "Broken[...Cs]=Bag[Cs.Missing..., Cs.AlsoMissing...]",
            "Outer[Empty].Inner[Empty].Broken[Xs...]",
        ),
        &[("A", "Text"), ("Good", "Text")],
    );
}

/// The reviewer's shape: a member alias over two enclosing packs, probed with
/// only As supplied by the candidate.
#[test]
fn f5_member_alias_only_as_supplied_dependent_failure_first() {
    check(
        "f5-member-alias-As-supplied-dependent-first",
        &f5(
            "Broken=Bag[As.Missing..., Bs.AlsoMissing...]",
            "Outer[Xs...].Inner[Empty].Broken",
        ),
        &[("A", "error E_MEMBER"), ("Good", "Text")],
    );
}

#[test]
fn f5_control_member_alias_only_as_supplied_fixed_failure_first() {
    check(
        "f5-member-alias-As-supplied-fixed-first",
        &f5(
            "Broken=Bag[Bs.AlsoMissing..., As.Missing...]",
            "Outer[Xs...].Inner[Empty].Broken",
        ),
        &[("A", "error E_MEMBER"), ("Good", "Text")],
    );
}

#[test]
fn f5_member_alias_only_bs_supplied_dependent_failure_first() {
    check(
        "f5-member-alias-Bs-supplied-dependent-first",
        &f5(
            "Broken=Bag[Bs.AlsoMissing..., As.Missing...]",
            "Outer[Empty].Inner[Xs...].Broken",
        ),
        &[("A", "error E_MEMBER"), ("Good", "Text")],
    );
}

#[test]
fn f5_control_member_alias_only_bs_supplied_fixed_failure_first() {
    check(
        "f5-member-alias-Bs-supplied-fixed-first",
        &f5(
            "Broken=Bag[As.Missing..., Bs.AlsoMissing...]",
            "Outer[Empty].Inner[Xs...].Broken",
        ),
        &[("A", "error E_MEMBER"), ("Good", "Text")],
    );
}

/// The same failure pair written inline (no alias) is hard in both argument
/// orders; scheduler_review_regressions.rs:33-65 already pins this.
#[test]
fn f5_control_inline_fixed_sibling_is_hard_in_both_argument_orders() {
    for arguments in [
        "Xs.Missing..., Empty.AlsoMissing",
        "Empty.AlsoMissing, Xs.Missing...",
    ] {
        check(
            "f5-inline-control",
            &format!(
                "{F5_PRELUDE}specialize[...Xs] module Pick[Xs...] requires supports(Bag[{arguments}]) {{public alias Result=Integer}}
module Test {{public alias A=Pick[Empty].Result; public alias Good=Text}}"
            ),
            &[("A", "error E_MEMBER"), ("Good", "Text")],
        );
    }
}

/// Two callers share one alias declaration; each owns a different failure's
/// input, so each has one failure that is fixed for it.
#[test]
fn f5_two_callers_of_one_alias_each_keep_their_own_fixed_failure() {
    check(
        "f5-two-callers-shared-alias",
        &format!(
            "{F5_PRELUDE}module Outer[...As] {{public module Inner[...Bs] {{
public alias Broken=Bag[As.Missing..., Bs.AlsoMissing...]
}}}}
module PickB[...Xs] {{public alias Result=Text}}
specialize[...Xs] module Pick[Xs...] requires supports(Outer[Xs...].Inner[Empty].Broken) {{public alias Result=Integer}}
specialize[...Xs] module PickB[Xs...] requires supports(Outer[Empty].Inner[Xs...].Broken) {{public alias Result=Integer}}
module Test {{public alias A=Pick[Empty].Result; public alias B=PickB[Empty].Result; public alias Good=Text}}"
        ),
        &[
            ("A", "error E_MEMBER"),
            ("B", "error E_MEMBER"),
            ("Good", "Text"),
        ],
    );
}

// ------------------------------------------------- alias admission key

const AA_PRELUDE: &str = "module Required { public type T = Integer }
module Good { public type T = Integer }
module Wrong { public type T = Text }
module Holder[type V] { public type T = V }
module Names {
    public alias G = Good; public alias W = Wrong
    public alias Id[module M] = M; public alias H[type V] = Holder[V]
}
module Need[module M:Required.Surface] { public alias R = Integer }
module Fwd[module X] { public alias R = Need[X].R }
module FwdP[...Xs] { public alias R = Need[Xs...].R }
";

#[test]
fn aa_control_direct_module_argument_to_a_surface_constrained_formal() {
    check(
        "aa-direct",
        &format!(
            "{AA_PRELUDE}module Test {{
            public alias direct = Need[Good].R
            public alias bad_direct = Need[Wrong].R
            public alias applied_direct = Need[Holder[Integer]].R
        }}"
        ),
        &[
            ("direct", "Integer"),
            ("bad_direct", "error E_CONSTRAINT"),
            ("applied_direct", "Integer"),
        ],
    );
}

#[test]
fn aa_alias_argument_to_a_surface_constrained_formal() {
    check(
        "aa-alias",
        &format!(
            "{AA_PRELUDE}module Test {{
            public alias through = Need[Names.G].R
            public alias bad_through = Need[Names.W].R
        }}"
        ),
        &[("through", "Integer"), ("bad_through", "error E_CONSTRAINT")],
    );
}

/// The alias and the direct spelling name the same module; the answer must
/// not depend on which one was asked first.
#[test]
fn aa_alias_argument_answer_does_not_depend_on_query_order() {
    check(
        "aa-alias-vs-direct-order",
        &format!(
            "{AA_PRELUDE}module Test {{
            public alias direct = Need[Good].R
            public alias through = Need[Names.G].R
            public alias bad_direct = Need[Wrong].R
            public alias bad_through = Need[Names.W].R
        }}"
        ),
        &[
            ("direct", "Integer"),
            ("through", "Integer"),
            ("bad_direct", "error E_CONSTRAINT"),
            ("bad_through", "error E_CONSTRAINT"),
        ],
    );
}

#[test]
fn aa_alias_template_argument_to_a_surface_constrained_formal() {
    check(
        "aa-alias-template",
        &format!(
            "{AA_PRELUDE}module Test {{
            public alias tmpl = Need[Names.Id[Good]].R
            public alias tmpl_bad = Need[Names.Id[Wrong]].R
            public alias applied = Need[Names.H[Integer]].R
            public alias applied_bad = Need[Names.H[Text]].R
        }}"
        ),
        &[
            ("tmpl", "Integer"),
            ("tmpl_bad", "error E_CONSTRAINT"),
            ("applied", "Integer"),
            ("applied_bad", "error E_CONSTRAINT"),
        ],
    );
}

#[test]
fn aa_control_alias_forwarded_through_a_formal_or_a_pack() {
    check(
        "aa-forwarded",
        &format!(
            "{AA_PRELUDE}module Test {{
            public alias fwd = Fwd[Names.G].R
            public alias fwd_pack = FwdP[Names.G].R
            public alias fwd_bad = Fwd[Names.W].R
            public alias fwd_pack_bad = FwdP[Names.W].R
        }}"
        ),
        &[
            ("fwd", "Integer"),
            ("fwd_pack", "Integer"),
            ("fwd_bad", "error E_CONSTRAINT"),
            ("fwd_pack_bad", "error E_CONSTRAINT"),
        ],
    );
}

/// A closed alias argument inside a requires-probe: the requirement holds, so
/// the specialization must be selected.
#[test]
fn aa_closed_alias_argument_inside_a_probe() {
    check(
        "aa-probe",
        &format!(
            "{AA_PRELUDE}module Choose[module M] {{ public alias R = Integer }}
        specialize[module M] module Choose[M] requires supports(Need[Names.G]) {{ public alias R = Text }}
        module Test {{ public alias A = Choose[Good].R }}"
        ),
        &[("A", "Text")],
    );
}

#[test]
fn aa_alias_argument_to_a_signature_constrained_formal_matches_the_direct_answer() {
    // An empty module does not provide `next`, so the direct answer is E_CONSTRAINT.
    check(
        "aa-signature",
        "module Sigs { public signature S { function next() : Text } }
        module Impl {}
        module Names { public alias I = Impl }
        module Need[module M:Sigs.S] { public alias R = Integer }
        module Test {
            public alias direct = Need[Impl].R
            public alias through = Need[Names.I].R
        }",
        &[
            ("direct", "error E_CONSTRAINT"),
            ("through", "error E_CONSTRAINT"),
        ],
    );
}

#[test]
fn aa_alias_argument_to_a_record_constrained_formal_matches_the_direct_answer() {
    // The direct spelling answers Integer at this commit; the alias must agree.
    check(
        "aa-record",
        "module Shapes { public record P { x: Integer } public record Q { x: Integer } }
        module Names { public alias Qa = Shapes.Q }
        module Need[type T:Shapes.P] { public alias R = Integer }
        module Test {
            public alias direct = Need[Shapes.Q].R
            public alias through = Need[Names.Qa].R
        }",
        &[("direct", "Integer"), ("through", "Integer")],
    );
}

#[test]
fn aa_through_the_production_graph_entry() {
    let source = format!(
        "{AA_PRELUDE}module Test {{
        public alias direct = Need[Good].R
        public alias through = Need[Names.G].R
    }}"
    );
    let control = graph_state(&source, &["Test", "direct"]);
    let subject = graph_state(&source, &["Test", "through"]);
    println!("GAP aa-graph control(Need[Good].R) {control}");
    println!("GAP aa-graph subject(Need[Names.G].R) {subject}");
    assert_eq!(control, "state=complete diagnostics=[]");
    assert_eq!(subject, control);
}
