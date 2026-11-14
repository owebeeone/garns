//! Outcome-one closeout uses the strict source scheduler, including every
//! nested dependency. Expected semantics come from the recorded obligations.
mod support;

use garns_resolver::cst::after_token;
use garns_resolver::declarations::model::{Diagnostic, ScopeId};
use garns_resolver::templates::{Session, TermId};

fn query(s: &mut Session<'_>, scope: ScopeId, name: &str) -> Result<TermId, Diagnostic> {
    let view = s.core.symbol(s.core.names(scope).get(name).unwrap());
    let rhs = after_token(view.origin.node().unwrap(), "=").unwrap();
    s.resolve_scheduled(rhs, view.members().unwrap(), s.store.empty_environment())
        .map(|term| s.store.unalias(term))
}

#[derive(Clone, Copy)]
enum Expected<'a> {
    Same(&'a str),
    Error(&'a str),
}

fn cases(source: &str, cases: &[(&str, Expected<'_>)]) {
    for reverse in [false, true] {
        support::program(source, |s, scope| {
            let mut order = cases.to_vec();
            if reverse {
                order.reverse();
            }
            for _ in 0..2 {
                for &(name, expected) in &order {
                    let actual = query(s, scope, name);
                    match expected {
                        Expected::Same(other) => assert_eq!(
                            actual.unwrap_or_else(|e| panic!("{name}: {e:?}")),
                            query(s, scope, other).unwrap(),
                            "{name} differs from {other}",
                        ),
                        Expected::Error(code) => {
                            assert_eq!(actual.unwrap_err().code, code, "{name}");
                        }
                    }
                }
            }
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        });
    }
}

#[test]
fn family_result_contracts_use_the_completed_formal_defaults() {
    cases(
        "module Shape[type T] {public type Item=T}
         module Good[type X] {public type Item=X}
         module Wrong[type X] {public type Item=Text}
         module Takes[module M[type V=Integer]:Shape[V].Surface] {public alias Result=M[]}
         module Test {public alias A=Takes[Good].Result;public alias Expected=Good[Integer];
             public alias Bad=Takes[Wrong].Result}",
        &[
            ("A", Expected::Same("Expected")),
            ("Bad", Expected::Error("E_FAMILY_RESULT_SURFACE")),
        ],
    );
}

#[test]
fn family_result_contracts_bind_a_variadic_pack() {
    cases(
        "module Tuple[...Xs] {} module Shape[...Xs] {public type Items=Tuple[Xs...]}
         module Good[...Ys] {public type Items=Tuple[Ys...]}
         module Takes[module M[...Zs]:Shape[Zs...].Surface] {public alias Result=M[Integer,Text]}
         module Test {public alias A=Takes[Good].Result;public alias Expected=Good[Integer,Text]}",
        &[("A", Expected::Same("Expected"))],
    );
}

#[test]
fn omitted_family_defaults_in_alias_patterns_use_the_formal_contract() {
    cases(
        "module Base {} module Other {} module P[module X=Other] {}
         alias Build[module F[module X=Base]]=F[]
         module Pick[module M] {public alias Result=Integer}
         specialize module Pick[Build[P]] {public alias Result=Text}
         module Test {public alias Yes=Pick[P[Base]].Result;public alias No=Pick[P[Other]].Result;
             public alias ExpectedYes=Text;public alias ExpectedNo=Integer}",
        &[
            ("Yes", Expected::Same("ExpectedYes")),
            ("No", Expected::Same("ExpectedNo")),
        ],
    );
}

#[test]
fn equivalent_typed_patterns_stay_duplicates_after_alpha_renaming() {
    cases(
        "module Pick[...Xs];
         specialize[value A:Integer,value B:Text] module Pick[A,B] {}
         specialize[value Y:Text,value X:Integer] module Pick[X,Y] {}
         module Test {public alias Bad=Pick[1,\"x\"]}",
        &[("Bad", Expected::Error("E_DUPLICATE_SPECIALIZATION"))],
    );
}

#[test]
fn family_contract_mismatch_precedes_an_unrequested_broken_member() {
    cases(
        "module Shape[type T] {public type First=T;public type Later=Integer}
         module Wrong[...Xs] {public type First=Text;public type Later=Missing}
         module Absent[...Xs] {public type Later=Integer}
         module Takes[module M[...Xs]:Shape[Integer].Surface] {public alias Result=M[]}
         module Test {public alias Bad=Takes[Wrong].Result;public alias MissingMember=Takes[Absent].Result}",
        &[("Bad", Expected::Error("E_FAMILY_RESULT_SURFACE")),
          ("MissingMember", Expected::Error("E_FAMILY_RESULT_SURFACE"))],
    );
}

#[test]
fn family_contract_defaults_bind_earlier_parameters_in_order() {
    cases(
        "module Shape[type A,type B] {public type First=A;public type Second=B}
         module Good[type X,type Y] {public type First=X;public type Second=Y}
         module Takes[module M[type A=Integer,type B=A]:Shape[A,B].Surface] {
             public alias Result=M[Text]
         }
         module Test {public alias A=Takes[Good].Result;public alias Expected=Good[Text,Text]}",
        &[("A", Expected::Same("Expected"))],
    );
}

#[test]
fn omitted_fixed_defaults_before_an_empty_pack_form_an_alias_pattern() {
    cases(
        "module Base {} module Other {} module P[module X=Other,...Xs] {}
         alias Build[module F[module X=Base,...Xs]]=F[]
         module Pick[module X] {public alias Result=Integer}
         specialize module Pick[Build[P]] {public alias Result=Text}
         module Test {public alias A=Pick[P[Base]].Result;public alias Expected=Text}",
        &[("A", Expected::Same("Expected"))],
    );
}

#[test]
fn pending_expansions_keep_written_segments_and_independent_errors() {
    support::program(
        "module Tuple[...Xs] {} module Open[...Xs] {
             public alias Result=Tuple[Integer,Xs...,Text]
             public alias Bad=Tuple[Xs...,[1][-1]]
         } module Test {public alias A=Open.Result;public alias Bad=Open.Bad}",
        |s, scope| {
            use garns_resolver::templates::{Segment, Term};
            for _ in 0..2 {
                let value = query(s, scope, "A").unwrap();
                let Term::PendingApplication { segments, .. } = s.store.term(value) else {
                    panic!("expected a structured pending application");
                };
                assert_eq!(segments.len(), 3);
                assert!(matches!(segments[0], Segment::Known(p) if s.store.len(p) == 1));
                assert!(matches!(segments[1], Segment::Pending(_)));
                assert!(matches!(segments[2], Segment::Known(p) if s.store.len(p) == 1));
                assert_eq!(
                    query(s, scope, "Bad").unwrap_err().code,
                    "E_CONSTANT_INVALID_VALUE"
                );
            }
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
}

#[test]
fn family_contract_reuse_shares_semantics_without_sharing_contexts() {
    support::program(
        "module Shape[type T] {public type Item=T}
         module Good[type X] {public type Item=X}
         module Takes[type Wanted,type Unused,module M[type V=Integer]:Shape[Wanted].Surface] {
             public alias Result=M[]
         }
         module Test {public alias A=Takes[Integer,Integer,Good].Result;
             public alias B=Takes[Integer,Text,Good].Result;
             public alias Bad=Takes[Text,Text,Good].Result}",
        |s, scope| {
            let first = query(s, scope, "A").unwrap();
            let members = s.store.counters.constraint_members;
            assert!(members > 0);
            assert_eq!(query(s, scope, "B").unwrap(), first);
            assert_eq!(
                s.store.counters.constraint_members, members,
                "shared contract was traversed again"
            );
            assert_eq!(
                query(s, scope, "Bad").unwrap_err().code,
                "E_FAMILY_RESULT_SURFACE"
            );
            assert_eq!(query(s, scope, "A").unwrap(), first);
            assert!(s.route_audit.root.is_empty(), "{:?}", s.route_audit);
            assert!(s.route_audit.in_task.is_empty(), "{:?}", s.route_audit);
        },
    );
}
