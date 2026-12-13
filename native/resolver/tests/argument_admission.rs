//! D-14/D-21/D-22 admission boundaries: the inspected property, not the
//! diagnostic code alone, determines which caller can reject a candidate.
mod support;

use support::{program, resolve};

/// P3-003/P3-013: changing a family's value does not change a signature fixed by
/// its formal. This mismatch is independent of the substituted family identity.
#[test]
fn fixed_family_signature_mismatch_stays_hard_in_a_probe() {
    let source = "module Pair[type A, type B] {}
        module Need[module F[type T]] {}
        module Choose[module F[type A, type B]] { public alias R = Integer }
        specialize[module F[type A, type B]] module Choose[F]
            requires supports(Need[F]) { public alias R = Text }
        module Test { public alias A = Choose[Pair].R; public alias I = Integer }";
    program(source, |s, scope| {
        for _ in 0..2 {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_FAMILY_SIGNATURE"
            );
            resolve(s, scope, "I").unwrap();
        }
    });
}

/// P3-013/P3-127: supplied-member kind and constant-type mismatch are structural
/// non-matches, with the same result for scalar and already formed captured inputs.
#[test]
fn structural_member_kind_and_type_mismatches_are_constraints() {
    let source = "module TypeContract[public type T] {}
        module ValueContract[public value N:Integer] {}
        module WrongKind { public module T {} }
        module WrongType { public alias N = (\"x\") }
        module TypeNeed[module M:TypeContract.Surface] {}
        module ValueNeed[module M:ValueContract.Surface] {}
        module ForwardType[...Xs] { public alias R = TypeNeed[Xs...] }
        module ForwardValue[...Xs] { public alias R = ValueNeed[Xs...] }
        module Test {
            public alias A = TypeNeed[WrongKind]
            public alias B = ForwardType[WrongKind].R
            public alias C = ValueNeed[WrongType]
            public alias D = ForwardValue[WrongType].R
        }";
    program(source, |s, scope| {
        for _ in 0..2 {
            for name in ["D", "A", "C", "B"] {
                assert_eq!(
                    resolve(s, scope, name).unwrap_err().code,
                    "E_CONSTRAINT",
                    "{name}"
                );
            }
        }
    });
}

/// P3-013/P3-127: structural admission observes which members the supplied module
/// exposes. A dynamically supplied module may reject; a closed member declaration
/// cannot borrow evidence from an unused template parameter.
#[test]
fn structural_constraint_evidence_tracks_members_not_unused_arguments() {
    for (argument, dependent) in [("M", true), ("Holder[M]", false)] {
        let source = format!(
            "module Required {{ public type T = Integer }}
            module Wrong {{ public type T = Text }}
            module Holder[module Unused] {{ public type T = Text }}
            module Need[module M:Required.Surface] {{}}
            module Choose[module M] {{ public alias R = Integer }}
            specialize[module M] module Choose[M]
                requires supports(Need[{argument}]) {{ public alias R = Text }}
            module Test {{ public alias A = Choose[Wrong].R; public alias I = Integer }}"
        );
        program(&source, |s, scope| {
            let integer = resolve(s, scope, "I").unwrap();
            for _ in 0..2 {
                let result = resolve(s, scope, "A");
                if dependent {
                    assert_eq!(result.unwrap(), integer);
                } else {
                    assert_eq!(result.unwrap_err().code, "E_CONSTRAINT");
                }
            }
        });
    }
}

/// P3-127: the family signature belongs to a member of the substituted module.
/// Direct family admission still reads Type (the fixed-signature test above);
/// structural admission must project through the holder's member selection.
#[test]
fn structural_family_signature_failure_tracks_the_supplied_module() {
    let source = "module Interface[public module Factory[type T]] {}
        module Other[public module Factory[type A, type B]] {}
        module Pair[type A, type B] {}
        module Need[module M:Interface.Surface] {}
        module Choose[module M] { public alias R = Integer }
        specialize[module M] module Choose[M]
            requires supports(Need[M]) { public alias R = Text }
        module Test { public alias A = Choose[Other[Pair]].R; public alias I = Integer }";
    program(source, |s, scope| {
        let integer = resolve(s, scope, "I").unwrap();
        for _ in 0..2 {
            assert_eq!(resolve(s, scope, "A").unwrap(), integer);
        }
    });
}

/// P3-130/P3-163 and D-9: an Integer formal's payload cannot decide nominal intent
/// membership. The direct candidate-admission non-match is tested separately in
/// g6au_decisions; an enclosing probe must not borrow the payload's token here.
#[test]
fn fixed_scalar_type_cannot_soften_an_intent_mismatch() {
    let source = "module Types { public intent Small:Integer requires $ <= 10 }
        module Uses[value N:Types.Small] {}
        module Choose[value N:Integer] { public alias R = Integer }
        specialize[value N:Integer] module Choose[N]
            requires supports(Uses[N]) { public alias R = Text }
        module Test { public alias A = Choose[5].R; public alias I = Integer }";
    program(source, |s, scope| {
        for _ in 0..2 {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_CONSTRAINT");
            resolve(s, scope, "I").unwrap();
        }
    });
}

/// D-22's nominal rule also applies when the intent has no predicate. Transparency
/// for type comparison must not manufacture membership in a named intent.
#[test]
fn an_intent_without_a_predicate_still_requires_nominal_membership() {
    let source = "module Types { public intent Small:Integer }
        module Uses[value N:Types.Small] {}
        module Test { public alias A = Uses[5] }";
    program(source, |s, scope| {
        assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_CONSTRAINT");
    });
}
