//! Authored-program tests through the native CST and production declaration core.
mod support;
use garns_resolver::declarations::Core;
use garns_resolver::templates::*;
use garns_syntax::Parser;
use support::{program, reference, resolve};

#[test]
fn zipped_source_expansion_forms_exactly_two_elements() {
    program(
        include_str!("data/templates/expansions.garns"),
        |s, scope| {
            resolve(s, scope, "zip").unwrap();
            assert_eq!(s.store.counters.expansion_elements, 2);
        },
    );
}

#[test]
fn expansion_elements_do_not_receive_scalar_auto_application() {
    program(
        "module Store[type T = Integer] {}\nmodule Uses[module M] {}\nmodule Forward[...Xs] { public alias Result = Uses[Xs...] }\nmodule Test { public alias Direct = Uses[Store]; public alias Good = Forward[Store[]].Result; public alias Bad = Forward[Store].Result }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "Direct").unwrap(),
                resolve(s, scope, "Good").unwrap()
            );
            let failure = resolve(s, scope, "Bad").unwrap_err();
            assert_eq!(failure.code, "E_ARGUMENT_KIND");
            assert!(failure.message.contains("F[]"));
        },
    );
}

#[test]
fn alias_queries_keep_authored_references_and_binding_consumes_their_targets() {
    program(
        "module Box[type T] { public alias Item = T }\nmodule Test { public alias I = Integer; public alias One = (1); public alias F = Box; public alias Identity[type T] = T; public alias A = I; public alias B = Identity[Text]; public alias C = One; public alias D = Box[I].Item; public alias E = Integer; public alias G = F[Text].Item; public alias H = Text }",
        |s, scope| {
            for name in ["A", "B", "C"] {
                let raw = reference(s, scope, name).unwrap();
                assert!(matches!(s.store.term(raw), Term::Alias { .. }));
                assert_ne!(raw, s.store.unalias(raw));
            }
            assert_eq!(
                resolve(s, scope, "D").unwrap(),
                resolve(s, scope, "E").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "G").unwrap(),
                resolve(s, scope, "H").unwrap()
            );
            let one = reference(s, scope, "C").unwrap();
            assert_eq!(
                s.constant_value(one),
                Some(&garns_values::Constant::integer(1))
            );
        },
    );
}

#[test]
fn declared_type_references_preserve_names_while_matching_underlying_types() {
    program(
        "module Types { public type Named = Integer; public type Wrapped[type T] = list[T] }\nmodule Box[type T] {}\nmodule Pick[type A, type B];\nspecialize[type X] module Pick[X, X] { public alias Result = Boolean }\nmodule Test { public alias A = Types.Named; public alias B = Integer; public alias C = Types.Wrapped[Types.Named]; public alias D = list[Integer]; public alias E = Box[Types.Named]; public alias F = Box[Integer]; public alias G = Pick[Types.Named, Integer].Result; public alias H = Boolean }",
        |s, scope| {
            for (a, b) in [("A", "B"), ("C", "D"), ("E", "F")] {
                let a = resolve(s, scope, a).unwrap();
                let b = resolve(s, scope, b).unwrap();
                assert_ne!(a, b);
                assert!(s.store.equivalent(a, b));
            }
            assert_eq!(
                resolve(s, scope, "G").unwrap(),
                resolve(s, scope, "H").unwrap()
            );
        },
    );
}

#[test]
fn duplicate_guard_renaming_uses_pattern_order_instead_of_formal_declaration_order() {
    program(
        "module Pick[type A, type B] {}\nspecialize[type X, type Y] module Pick[X, Y] requires supports(X.Item) {}\nspecialize[type V, type U] module Pick[U, V] requires supports(U.Item) {}\nmodule Test { public alias A = Integer }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_DUPLICATE_SPECIALIZATION"
            );
        },
    );
    program(
        "module Pick[type A, type B] {}\nspecialize[type X, type Y] module Pick[X, Y] requires supports(X.Item) {}\nspecialize[type V, type U] module Pick[U, V] requires supports(V.Item) {}\nmodule Test { public alias A = Integer }",
        |s, scope| {
            resolve(s, scope, "A").unwrap();
        },
    );
}

#[test]
fn module_surface_admission_checks_public_members_and_family_signatures() {
    program(
        "module Interface[public module Factory[type T]] {}\nmodule Carrier[public module Factory[type X]] {}\nmodule Other[public module Factory[type X, type Y]] {}\nmodule Box[type T] {}\nmodule Wrong[type T, type U] {}\nmodule Empty {}\nmodule Need[module D:Interface.Surface] {}\nmodule Test { public alias A = Need[Carrier[Box]]; public alias B = Need[Other[Wrong]]; public alias C = Need[Empty] }",
        |s, scope| {
            resolve(s, scope, "A").unwrap();
            assert_eq!(
                resolve(s, scope, "B").unwrap_err().code,
                "E_FAMILY_SIGNATURE"
            );
            assert_eq!(resolve(s, scope, "C").unwrap_err().code, "E_CONSTRAINT");
        },
    );
    program(
        "module Required { public type Item = Integer }\nmodule Good { public type Item = Integer }\nmodule Wrong { public type Item = Text }\nmodule Hidden { private type Item = Integer }\nmodule Need[module M:Required.Surface] {}\nmodule Forward[...Xs] { public alias Result = Need[Xs...] }\nmodule Test { public alias A = Forward[Good].Result; public alias B = Forward[Wrong].Result; public alias C = Forward[Hidden].Result }",
        |s, scope| {
            resolve(s, scope, "A").unwrap();
            assert_eq!(resolve(s, scope, "B").unwrap_err().code, "E_CONSTRAINT");
            assert_eq!(resolve(s, scope, "C").unwrap_err().code, "E_CONSTRAINT");
        },
    );
}

#[test]
fn family_result_surfaces_bind_the_formals_completed_arguments_including_packs() {
    program(
        "module Shape[type T] { public type Item = T }\nmodule Good[type X] { public type Item = X }\nmodule Wrong[type X] { public type Item = Text }\nmodule Takes[module M[type V = Integer]:Shape[V].Surface] { public alias Result = M[] }\nmodule Test { public alias A = Takes[Good].Result; public alias B = Good[Integer]; public alias C = Takes[Wrong].Result }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap_err().code,
                "E_FAMILY_RESULT_SURFACE"
            );
        },
    );
    program(
        "module Tuple[...Xs] {}\nmodule Shape[...Xs] { public type Items = Tuple[Xs...] }\nmodule Good[...Ys] { public type Items = Tuple[Ys...] }\nmodule Takes[module M[...Zs]:Shape[Zs...].Surface] { public alias Result = M[Integer, Text] }\nmodule Test { public alias A = Takes[Good].Result; public alias B = Good[Integer, Text] }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
        },
    );
}

#[test]
fn surface_formals_bind_in_order_and_selected_values_keep_their_identity() {
    program(
        "module Interface[public type Item, public value N:Item] {}\nmodule Carrier[public type Item, public value N:Item] {}\nmodule Need[module D:Interface.Surface] {}\nmodule Exact[module D:Interface[Integer, 1].Surface] {}\nmodule Test { public alias A = Need[Carrier[Integer, 2]]; public alias B = Exact[Carrier[Integer, 1]]; public alias C = Exact[Carrier[Integer, 2]] }",
        |s, scope| {
            resolve(s, scope, "A").unwrap();
            resolve(s, scope, "B").unwrap();
            assert_eq!(resolve(s, scope, "C").unwrap_err().code, "E_CONSTRAINT");
        },
    );
}

#[test]
fn structural_surface_work_scales_with_members_and_reuses_completed_proofs() {
    fn work(n: usize) -> (u64, u64) {
        let mut source = String::from("module Required {");
        for i in 0..n {
            source.push_str(&format!("public type T{i} = Integer;"));
        }
        source.push_str("} module Good {");
        for i in 0..n {
            source.push_str(&format!("public type T{i} = Integer;"));
        }
        source.push_str("} module Need[module M:Required.Surface] {} module Test { public alias A = Need[Good]; public alias B = Need[Good] }");
        let mut counts = (0, 0);
        program(&source, |s, scope| {
            resolve(s, scope, "A").unwrap();
            counts = (
                s.store.counters.constraint_pairs,
                s.store.counters.constraint_members,
            );
            resolve(s, scope, "B").unwrap();
            assert_eq!(
                counts,
                (
                    s.store.counters.constraint_pairs,
                    s.store.counters.constraint_members
                )
            );
        });
        counts
    }
    let a = work(256);
    let b = work(1024);
    assert_eq!(a, (1, 256));
    assert_eq!(b, (1, 1024));
}

#[test]
fn explicit_value_conditions_control_primary_and_candidate_requirements() {
    program(
        "module Pick[value N:Integer] requires evaluate(N < 0) { public alias Result = Integer }\nspecialize[value K:Integer] module Pick[K] requires evaluate(K > 0) { public alias Result = Text }\nmodule All[value N:Integer] requires all evaluate(N > 0) {}\nspecialize module All[0] {}\nmodule Test { public alias A = Pick[1].Result; public alias B = Text; public alias C = Pick[-1].Result; public alias D = Integer; public alias E = Pick[0].Result; public alias F = All[0] }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "E").unwrap_err().code,
                "E_NO_SPECIALIZATION"
            );
            let family = resolve(s, scope, "F").unwrap_err();
            assert_eq!(family.code, "E_TEMPLATE_REQUIREMENT");
            assert!(family.message.starts_with("family requirement"));
        },
    );
}

#[test]
fn concepts_evaluate_specializations_defaults_and_recursive_value_arguments() {
    program(
        "concept Countdown[value N:Integer] = evaluate(Countdown[N - 1])\nspecialize concept Countdown[0] = evaluate(true)\nconcept Enabled[value N:Integer = 1] = evaluate(N > 0)\nmodule Need[value B:Boolean] requires evaluate(B) {}\nmodule Test { public alias A = Countdown[8]; public alias B = (true); public alias C = Need[Enabled]; public alias D = Need[true] }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
        },
    );
    program(
        "concept Loop[value N:Integer] = evaluate(Loop[N])\nmodule Test { public alias A = Loop[1]; public alias B = Integer }",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_CONCEPT_CYCLE");
            resolve(s, scope, "B").unwrap();
        },
    );
}

#[test]
fn condition_modes_are_validated_before_short_circuiting() {
    program(
        "module Good[type T] requires evaluate(true) or evaluate(1 / 0 == 0) {}\nmodule Bad[type T] requires evaluate(true) or true {}\nmodule Test { public alias A = Good[Integer]; public alias B = Bad[Integer] }",
        |s, scope| {
            resolve(s, scope, "A").unwrap();
            let error = resolve(s, scope, "B").unwrap_err();
            assert_eq!(error.code, "E_CONSTANT_INVALID_VALUE");
            assert!(error.message.contains("explicit supports"));
        },
    );
}

#[test]
fn reference_support_probes_distinguish_dependent_lookup_from_definition_errors() {
    program(
        "module Good { public type Key = Integer }\nmodule Missing {}\nmodule Broken { public type Key = Unknown }\nmodule Choose[module M] { public alias Result = Integer }\nspecialize[module M] module Choose[M] requires supports(M.Key) { public alias Result = Text }\nmodule Test { public alias A = Choose[Good].Result; public alias B = Text; public alias C = Choose[Missing].Result; public alias D = Integer; public alias E = Choose[Broken].Result }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
            let error = resolve(s, scope, "E").unwrap_err();
            assert_eq!(error.code, "E_NAME");
            assert!(error.message.contains("Unknown"));
        },
    );
}

#[test]
fn equal_receiver_terms_do_not_share_per_use_substitution_evidence() {
    program(
        "module Known {}\nmodule Dependent[module M] { public alias Result = Integer }\nspecialize[module M] module Dependent[M] requires supports(M.Key) { public alias Result = Text }\nmodule Independent[module M] {}\nspecialize[module M] module Independent[M] requires supports(Known.Key) {}\nmodule Test { public alias A = Dependent[Known].Result; public alias B = Independent[Known] }",
        |s, scope| {
            resolve(s, scope, "A").unwrap();
            assert_eq!(resolve(s, scope, "B").unwrap_err().code, "E_MEMBER");
            resolve(s, scope, "A").unwrap();
        },
    );
}

#[test]
fn expression_support_probes_check_types_without_computing_values() {
    program(
        "module Good[type T] requires supports(1 / 0) and supports([]) {}\nmodule Entity[type T] requires supports(Integer + 1) {}\nmodule Mixed[type T] requires supports(1 + \"x\") {}\nmodule Compute[type T] requires evaluate(1 / 0 == 0) {}\nmodule Test { public alias A = Good[Text]; public alias B = Entity[Text]; public alias C = Mixed[Text]; public alias D = Compute[Text] }",
        |s, scope| {
            resolve(s, scope, "A").unwrap();
            assert_eq!(
                resolve(s, scope, "B").unwrap_err().code,
                "E_CONSTANT_OPERAND_TYPE"
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap_err().code,
                "E_CONSTANT_OPERAND_TYPE"
            );
            assert_eq!(
                resolve(s, scope, "D").unwrap_err().code,
                "E_CONSTANT_UNSUPPORTED"
            );
        },
    );
}

#[test]
fn validity_refines_nested_lists_and_rejects_only_causally_dependent_type_errors() {
    program(
        "module Provider[public value enabled:Integer] {}\nmodule Choose[module M] { public alias Result = Integer }\nspecialize[module M] module Choose[M] requires supports([[M.enabled], [\"x\"]]) { public alias Result = Text }\nmodule Refine[module M] requires supports([[], [M.enabled]]) {}\nmodule Test { public alias A = Choose[Provider[1]].Result; public alias B = Integer; public alias C = Refine[Provider[1]] }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            resolve(s, scope, "C").unwrap();
        },
    );
}

#[test]
fn validity_checks_independent_siblings_after_a_dependent_lookup_failure() {
    for operand in [
        "[M.Missing, 1 + \"x\"]",
        "[1 + \"x\", M.Missing]",
        "[[M.Missing], [1], [\"x\"]]",
    ] {
        let source = format!(
            "module Empty {{}} module Choose[module M] {{}} specialize[module M] module Choose[M] requires supports({operand}) {{}} module Test {{ public alias A = Choose[Empty] }}"
        );
        program(&source, |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_CONSTANT_OPERAND_TYPE"
            );
        });
    }
}

#[test]
fn validity_work_is_linear_in_a_large_flat_list_operand() {
    fn work(n: usize) -> u64 {
        let items = std::iter::repeat_n("1", n).collect::<Vec<_>>().join(",");
        let source = format!(
            "module Check[type T] requires supports([{items}]) {{}} module Test {{ public alias A = Check[Text] }}"
        );
        let mut count = 0;
        program(&source, |s, scope| {
            resolve(s, scope, "A").unwrap();
            count = s.store.counters.validity_nodes;
        });
        count
    }
    let a = work(256);
    let b = work(1024);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}

#[test]
fn family_constraint_proof_uses_exact_tokens_instead_of_resolved_alias_identity() {
    program(
        "module Types { public alias Count = Integer }\nmodule Exact[value N:Integer] {}\nmodule Different[value N:Types.Count] {}\nmodule Takes[module F[value N:Integer]] { public alias Result = F[1] }\nmodule Test { public alias A = Takes[Exact].Result; public alias B = Exact[1]; public alias C = Takes[Different].Result }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            let error = resolve(s, scope, "C").unwrap_err();
            assert_eq!(error.code, "E_FAMILY_SIGNATURE");
            assert!(error.message.contains("constraint"));
        },
    );
}

#[test]
fn source_constants_use_exact_arithmetic_typed_empty_lists_and_h6_indexing() {
    program(
        "module Values[public value N:Integer, public value Items:list[Integer]] {}\nmodule Test { public alias A = Values[1 + 2 * 3, [10, 20]].N; public alias B = 7; public alias C = Values[0, [10, 20]].Items[1]; public alias D = 20; public alias E = Values[0, []].Items }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
            let e = resolve(s, scope, "E").unwrap();
            let garns_values::Constant::List(list) = s.constant_value(e).unwrap() else {
                panic!()
            };
            assert!(list.items().is_empty());
        },
    );
}

#[test]
fn value_formation_and_defaults_see_the_earlier_fixed_bindings() {
    program(
        "module Values[public type T, public value Items:list[T], public value N:Integer = 4, public value Next:Integer = N + 1] {}\nmodule Test { public alias A = Values[Integer, []].Items; public alias B = Values[Integer, [], 9].Next; public alias C = 10 }",
        |s, scope| {
            let a = resolve(s, scope, "A").unwrap();
            assert!(matches!(
                s.constant_value(a),
                Some(garns_values::Constant::List(_))
            ));
            assert_eq!(
                resolve(s, scope, "B").unwrap(),
                resolve(s, scope, "C").unwrap()
            );
        },
    );
}

#[test]
fn an_empty_list_default_gets_its_type_after_the_earlier_type_formal_is_bound() {
    program(
        "module Values[public type T, public value Items:list[T] = []] {}\nmodule Test { public alias A = Values[Integer].Items; public alias B = Values[Text].Items }",
        |s, scope| {
            let a = resolve(s, scope, "A").unwrap();
            let b = resolve(s, scope, "B").unwrap();
            assert_ne!(a, b);
            assert_eq!(
                s.constant_value(a).unwrap().type_identity(),
                garns_values::ConstantType::INTEGER.list()
            );
            assert_eq!(
                s.constant_value(b).unwrap().type_identity(),
                garns_values::ConstantType::TEXT.list()
            );
        },
    );
}

#[test]
fn a_pack_capture_cannot_infer_an_empty_list_type_from_a_later_consumer() {
    program(
        "module Pack[...Args] {}\nmodule Test { public alias A = Pack[[]] }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_PACK_ELEMENT_UNTYPED"
            );
        },
    );
}

#[test]
fn captured_value_admission_matches_scalar_admission_without_reforming() {
    program(
        "module Uses[value N:Integer] {}\nmodule Forward[...Args] { public alias Result = Uses[Args...] }\nmodule Test { public alias A = Uses[true]; public alias B = Forward[true].Result }",
        |s, scope| {
            let a = resolve(s, scope, "A").unwrap_err();
            let b = resolve(s, scope, "B").unwrap_err();
            assert_eq!(a.code, "E_CONSTANT_OPERAND_TYPE");
            assert_eq!(a.code, b.code);
            assert_eq!(a.message, b.message);
        },
    );
}

#[test]
fn value_specialization_patterns_evaluate_literals_and_replay_nondeduced_expressions() {
    program(
        "module Choose[value N:Integer, value M:Integer] { public alias Result = Integer }\nspecialize[value X:Integer] module Choose[X, X + 1] { public alias Result = Text }\nmodule Test { public alias A = Choose[1, 2].Result; public alias B = Text; public alias C = Choose[1, 3].Result; public alias D = Integer }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
        },
    );
    program(
        "module Pick[value N:Integer];\nspecialize module Pick[1 + 1] { public alias Result = Text }\nmodule Test { public alias A = Pick[2].Result; public alias B = Text }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
        },
    );
}

#[test]
fn value_patterns_complete_the_expected_list_type_from_earlier_patterns() {
    program(
        "module Pick[type T, value Items:list[T]] { public alias Result = Integer }\nspecialize[type X] module Pick[X, []] { public alias Result = Text }\nmodule Test { public alias A = Pick[Integer, []].Result; public alias B = Text; public alias C = Pick[Integer, [1]].Result; public alias D = Integer }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
        },
    );
}

#[test]
fn module_surfaces_keep_their_identity_flag_and_expose_only_public_members() {
    program(
        "module Contract { public type Visible = Integer; private type Hidden = Text }\nmodule Test { public alias A = Contract.Surface; public alias B = Contract; public alias C = Contract.Surface.Visible; public alias D = Integer; public alias E = Contract.Surface.Hidden }",
        |s, scope| {
            let a = resolve(s, scope, "A").unwrap();
            let b = resolve(s, scope, "B").unwrap();
            assert_ne!(a, b);
            assert!(matches!(s.store.term(a), Term::Surface(inner) if *inner == b));
            let c = resolve(s, scope, "C").unwrap();
            let d = resolve(s, scope, "D").unwrap();
            assert_ne!(c, d);
            assert!(s.store.equivalent(c, d));
            assert_eq!(resolve(s, scope, "E").unwrap_err().code, "E_MEMBER");
        },
    );
    program(
        "module Family[type T] {}\nspecialize module Family[Integer] {}\nmodule Test { public alias A = Family.Surface; public alias B = Family[Integer].Surface }",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_FAMILY_SURFACE");
            resolve(s, scope, "B").unwrap();
        },
    );
}

#[test]
fn a_value_receiver_rejects_expansions_before_any_pack_length_is_known() {
    program(
        "module Open[value xs:list[Integer], ...Args] { public alias Result = xs[Args...] }\nmodule Test { public alias A = Open.Result }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_PACK_EXPANSION_CONTEXT"
            );
        },
    );
}

#[test]
fn source_pack_indexing_builtins_and_elementwise_indexing_share_identities() {
    program(
        "module Box[type T] { public alias Item = T }\nmodule Index[...Args] { public alias First = Args...[0]; public alias Wrapped = Box[Args]...[1].Item; public alias Size = pack_length[Args...]; public alias Last = pack_element[pack_length[Args...] - 1, Args...] }\nmodule Test { public alias A = Index[Integer, Text].First; public alias B = Integer; public alias C = Index[Integer, Text].Wrapped; public alias D = Text; public alias E = Index[Integer, Text].Size; public alias F = 2; public alias G = Index[Integer, Text].Last }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "E").unwrap(),
                resolve(s, scope, "F").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "G").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
        },
    );
}

#[test]
fn pack_indexing_preserves_an_unapplied_family_and_its_explicit_empty_application() {
    program(
        "module Store[type T = Integer] {}\nmodule Index[...Args] { public alias First = Args...[0]; public alias Second = pack_element[1, Args...] }\nmodule Test { public alias A = Index[Store, Store[]].First; public alias B = Store; public alias C = Index[Store, Store[]].Second; public alias D = Store[] }",
        |s, scope| {
            let a = resolve(s, scope, "A").unwrap();
            let c = resolve(s, scope, "C").unwrap();
            assert_eq!(a, resolve(s, scope, "B").unwrap());
            assert_eq!(c, resolve(s, scope, "D").unwrap());
            assert_ne!(a, c);
        },
    );
}

#[test]
fn pack_index_errors_and_pending_lengths_are_positioned() {
    program(
        "module Index[...Args] { public alias Empty = Args...[0]; public alias Negative = Args...[-1]; public alias Wrong = pack_element[true, Args...]; public alias Far = pack_element[2, Args...] }\nmodule Test { public alias A = Index[].Empty; public alias B = Index[Integer].Negative; public alias C = Index[Integer].Wrong; public alias D = Index[Integer].Far; public alias Open = Index.Empty }",
        |s, scope| {
            for name in ["A", "B", "C", "D"] {
                let error = resolve(s, scope, name).unwrap_err();
                assert_eq!(error.code, "E_PACK_INDEX");
                assert_eq!(error.file, "/p/main.garns");
                assert!(error.column > 1);
            }
            let open = resolve(s, scope, "Open").unwrap();
            assert!(matches!(s.store.term(open), Term::PendingPackIndex { .. }));
        },
    );
}

#[test]
fn pack_builtin_shadowing_uses_normal_lexical_binding() {
    program(
        "module pack_length[...Args] {}\nmodule Test { public alias A = pack_length[Integer] }",
        |s, scope| {
            let a = resolve(s, scope, "A").unwrap();
            assert!(matches!(
                s.store.term(a),
                Term::Application {
                    category: Category::Module,
                    ..
                }
            ));
        },
    );
    program(
        "module Test { public alias A = pack_length[]; public alias B = 0 }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
        },
    );
}

#[test]
fn consecutive_indices_only_expand_the_new_segment_of_the_reference() {
    program(
        "module Owner { public module Maker[type T] { public alias Item = T } }\nmodule Outer[...A] { public module Inner[...B] { public alias Result = A...[0].Maker[B]...[1].Item } }\nmodule Test { public alias A = Outer[Owner].Inner[Text, Integer].Result; public alias B = Integer }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
        },
    );
}

#[test]
fn indexing_a_long_elementwise_pattern_forms_only_one_element() {
    fn work(n: usize) -> u64 {
        let items = vec!["Integer"; n].join(",");
        let source = format!(
            "module Box[type T] {{}}\nmodule Index[...Args] {{ public alias Item = Box[Args]...[{}] }}\nmodule Test {{ public alias A = Index[{items}].Item }}",
            n - 1
        );
        let mut elements = 0;
        program(&source, |s, scope| {
            resolve(s, scope, "A").unwrap();
            assert_eq!(s.store.counters.expansion_elements, 1);
            elements = s.store.counters.pack_elements;
        });
        elements
    }
    let a = work(256);
    let b = work(1024);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}

#[test]
fn recursive_peeling_with_pack_element_does_not_copy_the_remaining_sequence() {
    fn work(n: usize) -> u64 {
        let source = format!(
            "module Count[...Xs];\nspecialize module Count[] {{ public alias Result = 0 }}\nspecialize[type H, ...Tail] module Count[H, Tail...] {{ public alias Result = Count[Tail...].Result + pack_element[0, 1, Tail...] }}\nmodule Test {{ public alias A = Count[{}].Result }}",
            vec!["Integer"; n].join(",")
        );
        let mut elements = 0;
        program(&source, |s, scope| {
            let a = resolve(s, scope, "A").unwrap();
            assert_eq!(
                s.constant_value(a),
                Some(&garns_values::Constant::integer(n))
            );
            elements = s.store.counters.pack_elements;
        });
        elements
    }
    let a = work(64);
    let b = work(256);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}

#[test]
fn nongeneric_nested_modules_keep_the_enclosing_instance_bindings() {
    program(
        "module Outer[type T] { public module Child { public alias Result = T } }\nmodule Test { public alias A = Outer[Integer].Child.Result; public alias B = Integer; public alias C = Outer[Text].Child[].Result; public alias D = Text }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
        },
    );
}

#[test]
fn pending_pack_expansion_is_retained_for_rechecking_after_binding() {
    program(
        "module Tuple[...Items] {}\nmodule Box[type T] {}\nmodule Open[...Xs] { public alias Result = Tuple[Box[Xs]...] }\nmodule Test { public alias A = Open.Result }",
        |s, scope| {
            let a = resolve(s, scope, "A").unwrap();
            let Term::PendingApplication { segments, .. } = s.store.term(a) else {
                panic!("{:?}", s.store.term(a))
            };
            assert!(matches!(segments.as_slice(), [Segment::Pending(_)]));
        },
    );
}

#[test]
fn visibility_is_checked_for_each_request_even_after_internal_memoization() {
    program(
        "module Secret { private type Hidden = Integer; public alias Exposed = Secret.Hidden }\nmodule Test { public alias A = Secret.Exposed; public alias B = Secret.Hidden }",
        |s, scope| {
            resolve(s, scope, "A").unwrap();
            assert_eq!(resolve(s, scope, "B").unwrap_err().code, "E_VISIBILITY");
        },
    );
}

#[test]
fn imported_aliases_resolve_to_the_exported_family_identity() {
    let capture = garns_resolver::templates::capture::test_name();
    garns_resolver::stack::run(8192, || {
        let parser = Parser::embedded().unwrap();
        let sources = [("/p/a.garns", "export module Box[type T] { public alias Item = T }"),
            ("/p/b.garns", "import \"a.garns\" as a select {Box}\nmodule Test { public alias A = a.Box[Integer].Item; public alias B = Box[Integer].Item }")];
        garns_resolver::templates::capture::install(&capture, &sources, 4096);
        let documents: Vec<_> = sources
            .into_iter().map(|(path, source)| (path.to_owned(), parser.parse(source).unwrap_or_else(|_| panic!("invalid test program: {source}")).0)).collect();
        let mut core = Core::new(&parser, &documents).unwrap();
        core.link_all();
        assert!(core.diagnostics().is_empty());
        let file = core.file_scopes().nth(1).unwrap().1;
        let scope = core.symbol(core.lookup("Test", file).unwrap()).members().unwrap();
        let mut s = Session::new(core, 4096).unwrap();
        assert_eq!(resolve(&mut s, scope, "A").unwrap(), resolve(&mut s, scope, "B").unwrap());
    }).unwrap();
}

#[test]
fn deduced_arguments_share_admission_and_missing_candidate_defaults_form_in_order() {
    program(
        "module Pick[...Args] { public alias Result = Boolean }\nspecialize[value N:Integer] module Pick[N] { public alias Result = Integer }\nmodule Test { public alias A = Pick[1].Result; public alias B = Integer; public alias C = Pick[\"text\"].Result; public alias D = Boolean }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
        },
    );
    program(
        "module Pick[type T];\nspecialize[type X, value K:Integer = 1, value Next:Integer = K + 1] module Pick[X] { public alias Result = Next }\nmodule Test { public alias A = Pick[Text].Result; public alias B = (2) }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
        },
    );
}

#[test]
fn dependent_applications_defer_selection_until_the_enclosing_formals_are_bound() {
    program(
        "module Only[type T];\nspecialize module Only[Text] { public alias Result = Integer }\nmodule Open[type X] { public alias Result = Only[X].Result }\nmodule Test { public alias A = Open.Result; public alias B = Open[Text].Result; public alias C = Integer; public alias D = Open[Boolean].Result }",
        |s, scope| {
            let open = resolve(s, scope, "A").unwrap();
            assert!(matches!(s.store.term(open), Term::Member { .. }));
            assert_eq!(
                resolve(s, scope, "B").unwrap(),
                resolve(s, scope, "C").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "D").unwrap_err().code,
                "E_NO_SPECIALIZATION"
            );
        },
    );
}

#[test]
fn nested_specializations_register_in_the_selected_bodys_lexical_scope() {
    program(
        "module Outer[type T];\nspecialize[type X] module Outer[list[X]] { public module Inner[...Ys]; specialize module Inner[] { public alias Result = X } specialize[type H, ...Tail] module Inner[H, Tail...] { public alias Result = Inner[Tail...].Result } }\nmodule Test { public alias A = Outer[list[Integer]].Inner[Text, Boolean].Result; public alias B = Integer; public alias C = Outer[list[Text]].Inner[].Result; public alias D = Text }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
            assert_eq!(
                resolve(s, scope, "C").unwrap(),
                resolve(s, scope, "D").unwrap()
            );
        },
    );
}

#[test]
fn discovering_many_nested_specializations_has_linear_work_counts() {
    fn work(n: usize) -> u64 {
        let mut source = String::from("module Outer[value N:Integer];\n");
        for i in 0..n {
            source.push_str(&format!("specialize module Outer[{i}] {{ public module Inner[type T]; specialize module Inner[Text] {{ public alias Result = Integer }} }}\n"));
        }
        source.push_str("module Test { public alias A = Outer[0].Inner[Text].Result }");
        let mut count = 0;
        program(&source, |s, scope| {
            resolve(s, scope, "A").unwrap();
            count = s.core.counters().specialization_nodes.get();
        });
        count
    }
    let a = work(64);
    let b = work(256);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}

#[test]
fn source_pack_peeling_does_not_compare_tail_elements() {
    program(include_str!("data/templates/peeling.garns"), |s, scope| {
        resolve(s, scope, "many").unwrap();
        assert_eq!(s.store.pack_comparisons(), 0);
    });
}

#[test]
fn source_specialization_ordering_and_ambiguity_follow_sequence_subsumption() {
    program(
        "module Choose[...Xs];\nspecialize[type T, ...R] module Choose[T, R...] { public alias Result = Text }\nspecialize[...R] module Choose[Integer, R...] { public alias Result = Integer }\nmodule Test { public alias A = Choose[Integer, Boolean].Result; public alias B = Integer }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
        },
    );
    program(
        "module Choose[...Xs];\nspecialize[type T, type U] module Choose[T, U] { public alias Result = Text }\nspecialize[...R] module Choose[Integer, R...] { public alias Result = Integer }\nmodule Test { public alias A = Choose[Integer, Boolean].Result }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap_err().code,
                "E_SPECIALIZATION_AMBIGUOUS"
            );
        },
    );
}

#[test]
fn the_primary_public_formal_is_visible_in_a_selected_specialization() {
    program(
        "module Provider[public type Item] {}\nspecialize[type T] module Provider[list[T]] {}\nmodule Test { public alias A = Provider[list[Text]].Item; public alias B = list[Text] }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
        },
    );
}

#[test]
fn unused_specialization_formals_and_equivalent_patterns_are_declaration_errors() {
    program(
        "module Pick[type T] {}\nspecialize[module X] module Pick[X.Item] {}\nmodule Test { public alias A = Integer }",
        |s, scope| {
            let first = resolve(s, scope, "A").unwrap_err();
            assert_eq!(first.code, "E_UNBOUND_SPECIALIZATION_PARAMETER");
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, first.code);
        },
    );
    program(
        "module Pick[type T] {}\nspecialize[type A] module Pick[list[A]] {}\nspecialize[type B] module Pick[list[B]] {}\nmodule Test { public alias A = Integer }",
        |s, scope| {
            let diagnostic = resolve(s, scope, "A").unwrap_err();
            assert_eq!(diagnostic.code, "E_DUPLICATE_SPECIALIZATION");
            assert_eq!(diagnostic.related.len(), 2);
        },
    );
}

#[test]
fn dependent_paths_replay_after_deduction_and_order_under_alpha_unification() {
    program(
        "module Owner { public type Item = Integer }\nmodule Choose[module M, type T, type V];\nspecialize[module X, type V] module Choose[X, X.Item, V] { public alias Result = Text }\nspecialize[module Y] module Choose[Y, Y.Item, Integer] { public alias Result = Boolean }\nmodule Test { public alias A = Choose[Owner, Integer, Integer].Result; public alias B = Boolean }",
        |s, scope| {
            assert_eq!(
                resolve(s, scope, "A").unwrap(),
                resolve(s, scope, "B").unwrap()
            );
        },
    );
}

#[test]
fn resource_and_cycle_failures_do_not_leave_active_frames_or_poison_other_queries() {
    program(
        "module Chain[type T] { public alias Item = Chain[list[T]].Item }\nmodule Test { public alias A = Chain[Integer].Item; public alias B = Integer }",
        |s, scope| {
            s.store.max_depth = 16;
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_ALIAS_LIMIT");
            resolve(s, scope, "B").unwrap();
        },
    );
    program(
        "module Test { public type X = Y; public type Y = X; public alias A = X; public alias B = Integer }",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_ALIAS_CYCLE");
            resolve(s, scope, "B").unwrap();
        },
    );
}

#[test]
fn a_selected_body_error_never_falls_back_to_the_primary_body() {
    program(
        "module Choice[type T] { public alias Result = Integer }\nspecialize module Choice[Text] { public alias Result = Missing }\nmodule Test { public alias A = Choice[Text].Result; public alias B = Choice[Integer].Result }",
        |s, scope| {
            assert_eq!(resolve(s, scope, "A").unwrap_err().code, "E_NAME");
            resolve(s, scope, "B").unwrap();
        },
    );
}

#[test]
fn specialization_registration_and_search_scale_linearly_in_the_number_of_candidates() {
    fn work(n: usize) -> (u64, u64) {
        let mut source = String::from("module Choice[module M];\n");
        for i in 0..n {
            source.push_str(&format!("module M{i} {{}}\nspecialize module Choice[M{i}] {{ public alias Result = Integer }}\n"));
        }
        source.push_str(&format!(
            "module Test {{ public alias A = Choice[M{}].Result }}",
            n - 1
        ));
        let mut result = (0, 0);
        program(&source, |s, scope| {
            resolve(s, scope, "A").unwrap();
            result = (
                s.store.counters.normalization_steps,
                s.store.counters.pattern_steps,
            );
        });
        result
    }
    let a = work(64);
    let b = work(256);
    assert_eq!(b, (4 * a.0, 4 * a.1));
}

#[test]
fn many_defaults_referencing_the_first_formal_do_not_rescan_the_prefix_chain() {
    fn work(n: usize) -> u64 {
        let mut source = String::from("module Many[type T0 = Integer");
        for i in 1..n {
            source.push_str(&format!(", type T{i} = T0"));
        }
        source.push_str(&format!(
            "] {{ public alias Result = T{} }}\nmodule Test {{ public alias A = Many[].Result }}",
            n - 1
        ));
        let mut result = 0;
        program(&source, |s, scope| {
            let before = s.core.counters().lookups.get();
            resolve(s, scope, "A").unwrap();
            result = s.core.counters().lookups.get() - before;
        });
        result
    }
    let a = work(256);
    let b = work(1024);
    assert!(b * 10 <= a * 45, "{a} -> {b}");
}
