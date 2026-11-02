//! Pending source results recheck under concrete immutable bindings.
mod support;
use support::{program, resolve};

#[test]
fn unbound_outer_pack_is_pending_and_rechecks_when_bound() {
    let source = "module Holder[...Ys] {
        public module P[...Xs] {public alias Result=Text}
        specialize[type H,...Xs] module P[H,Xs...] requires evaluate(pack_length[Ys...] > 1) {public alias Result=Integer}
        public alias Result=P[Integer].Result
    }
    module Test {public alias Open=Holder.Result; public alias Empty=Holder[].Result;
        public alias One=Holder[1].Result; public alias Two=Holder[1,2].Result;
        public alias I=Integer; public alias T=Text}";
    for order in [
        ["Open", "Empty", "One", "Two"],
        ["Two", "One", "Empty", "Open"],
    ] {
        program(source, |s, scope| {
            let integer = resolve(s, scope, "I").unwrap();
            let text = resolve(s, scope, "T").unwrap();
            for _ in 0..2 {
                for name in order {
                    let actual =
                        resolve(s, scope, name).unwrap_or_else(|error| panic!("{name}: {error:?}"));
                    match name {
                        "Open" => assert!(s.store.contains_dependent(actual)),
                        "Two" => assert_eq!(actual, integer),
                        _ => assert_eq!(actual, text),
                    }
                }
            }
        });
    }
}

#[test]
fn pending_length_keeps_its_integer_type_and_known_prefix_elements_resolve() {
    program(
        "module P[...Xs] {
        public alias First=pack_element[0,7,Xs...]
        public alias Bad=pack_length[Xs...]+\"text\"
    }
    module Test {public alias First=P.First; public alias Bad=P.Bad; public alias Seven=7}",
        |s, scope| {
            let first = resolve(s, scope, "First").unwrap();
            let seven = resolve(s, scope, "Seven").unwrap();
            assert_eq!(s.constant_value(first), s.constant_value(seven));
            assert_eq!(
                resolve(s, scope, "Bad").unwrap_err().code,
                "E_CONSTANT_OPERAND_TYPE"
            );
        },
    );
}

#[test]
fn scalar_boolean_values_share_the_condition_schedule_and_validate_types() {
    let source = "module Choice[value Flag:Boolean] {public alias Result=Flag and true}
        module Test {public alias Yes=Choice[true].Result; public alias No=Choice[false].Result;
        public alias Stop=false and (1/0==0); public alias Or=true or (1/0==0);
        public alias Imp=false implies (1/0==0); public alias Bad=(true and true)==true;
        public alias T=true; public alias F=false}";
    for order in [
        ["Yes", "No", "Stop", "Or", "Imp"],
        ["Imp", "Or", "Stop", "No", "Yes"],
    ] {
        program(source, |s, scope| {
            let t = resolve(s, scope, "T").unwrap();
            let f = resolve(s, scope, "F").unwrap();
            for _ in 0..2 {
                for name in order {
                    assert_eq!(
                        resolve(s, scope, name).unwrap(),
                        if matches!(name, "No" | "Stop") { f } else { t }
                    );
                }
                assert_eq!(
                    resolve(s, scope, "Bad").unwrap_err().code,
                    "E_CONSTANT_OPERAND_TYPE"
                );
            }
            support::assert_scheduler_roots(s);
        });
    }
}

#[test]
fn pending_or_rejected_builtin_operands_do_not_hide_required_sibling_errors() {
    let source="module Empty {} module Pick[module X] {public alias Result=Text}
        specialize[module X] module Pick[X] requires supports(pack_length[X.Missing,1/0]) {public alias Result=Integer}
        module Test {public alias A=Pick[Empty].Result}";
    program(source, |s, scope| {
        for _ in 0..2 {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_CONSTANT_UNSUPPORTED"
            );
        }
    });
}
