{
    &[
        // ConceptBoundariesTests.test_a8_true_or_skips_rhs_but_needed_bad_declaration_remains_hard
        Case {
            id: 668,
            files: &[
                ("/virtual/concept-boundaries.garns", r#" concept C[type T] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(true) or evaluate(1+"x" == 0) module F[type T] requires evaluate(C[T]) {} export create F[list[Integer]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 669,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept Named[type T] = evaluate(1+"x" == 0) alias Alias[type T] = Named[T];  concept C[type T] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(true) or evaluate(Named[T]) module F[type T] requires evaluate(C[T]) {} export create F[list[Integer]] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 670,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept Named[type T] = evaluate(1+"x" == 0) alias Alias[type T] = Named[T];  concept C[type T] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(true) or evaluate(Alias[T]) module F[type T] requires evaluate(C[T]) {} export create F[list[Integer]] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // ConceptBoundariesTests.test_b1_accessibility_and_missing_member_reject_only_dependent_probe
        Case {
            id: 671,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public type Key=Integer} module Hidden {private type Key=Integer} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(M.Key) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 672,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public type Key=Integer} module Hidden {private type Key=Integer} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(M.Key) {} export create F[Hidden] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 673,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public type Key=Integer} module Hidden {private type Key=Integer} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(M.Key) {} export create F[Empty] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 674,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C = supports(Unknown.Key)"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // ConceptBoundariesTests.test_b2_b3_substituted_application_kinds_arity_and_entity_alias_parity
        Case {
            id: 675,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public module Inner[type T] {} public alias Make[type T] = Inner[T];} module F[module M] {} specialize[module M] module F[M] requires supports(M.Inner[Integer]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 676,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public module Inner[type T] {} public alias Make[type T] = Inner[T];} module F[module M] {} specialize[module M] module F[M] requires supports(M.Inner[Integer,Integer]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 677,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public module Inner[type T] {} public alias Make[type T] = Inner[T];} module F[module M] {} specialize[module M] module F[M] requires supports(M.Make[Integer]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 678,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public module Inner[type T] {} public alias Make[type T] = Inner[T];} module F[module M] {} specialize[module M] module F[M] requires supports(M.Make[Integer,Integer]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 679,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Inner[module M] {} alias Alias[module M] = Inner[M]; module Provider {public type Item=Integer} module F[module M] {} specialize[module M] module F[M] requires supports(Inner[M.Item]) {} export create F[Provider] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 680,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Inner[module M] {} alias Alias[module M] = Inner[M]; module Provider {public type Item=Integer} module F[module M] {} specialize[module M] module F[M] requires supports(Alias[M.Item]) {} export create F[Provider] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 681,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A[type T] {} concept C = supports(A[Integer,Integer])"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 682,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public module Inner[type T] {} public alias Make[type T] = Inner[T];} module F[module M] requires supports(M.Inner[Integer]) and supports(M.Make[Integer]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptBoundariesTests.test_b4_calls_check_types_and_named_signature_bindings
        Case {
            id: 683,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.Check(y="ok",x=1)) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 684,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.Check(y=1,x="bad")) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 685,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.Check(wrong=1,y="ok")) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptBoundariesTests.test_b5_independent_bad_definitions_and_alias_constants_stay_hard
        Case {
            id: 686,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"alias Bad=1+"x"; module F[type T] {} specialize[type T] module F[T] requires supports(1+"x") {} export create F[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE", "E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 687,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"alias Bad=1+"x"; module F[type T] {} specialize[type T] module F[T] requires supports(Bad) {} export create F[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 688,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"alias Bad=1+"x"; module F[type T] {} specialize[type T] module F[T] requires evaluate(Bad == 1) {} export create F[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 689,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module F[type T] {} specialize[type T] module F[T] requires supports(Missing) {} export create F[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // ConceptBoundariesTests.test_b5_template_argument_validation_finishes_independent_siblings
        Case {
            id: 690,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Target[type T,type U] {} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing,Unknown]) {} export create F[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 691,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Target[type T,type U] {} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[Unknown,M.Missing]) {} export create F[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 692,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Target[type T,value V:T = 1+"x"] {} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing]) {} export create F[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 693,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Target[type T] {} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing,Unknown]) {} export create F[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY", "E_NAME"],
        },
        Case {
            id: 694,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Target[type T,type U] {} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing,Integer]) {} export create F[Empty] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 695,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Target[type T] {} module Empty {} module F[module M] {} specialize[module M] module F[M] requires supports(Target[M.Missing,Integer]) {} export create F[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        // ConceptBoundariesTests.test_b6_nested_no_viable_selection_is_local_substitution_failure
        Case {
            id: 696,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Inner[type T]; specialize module Inner[Text] {} alias Alias[type T] = Inner[T]; module Outer[type T] {} specialize[type T] module Outer[T] requires supports(Inner[T]) {} export create Outer[Integer] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 697,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Inner[type T]; specialize module Inner[Text] {} alias Alias[type T] = Inner[T]; module Outer[type T] {} specialize[type T] module Outer[T] requires supports(Alias[T]) {} export create Outer[Integer] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptBoundariesTests.test_b7_nested_ambiguity_and_selected_body_are_hard
        Case {
            id: 698,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Inner[type T]; specialize module Inner[Integer] requires evaluate(true) {} specialize module Inner[Integer] requires evaluate(1 < 2) {} module Outer[type T] {} specialize[type T] module Outer[T] requires supports(Inner[T]) {} export create Outer[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        Case {
            id: 699,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Broken[type T] {public type Item=T.Missing} alias Alias[type T] = Broken[T]; module Outer[type T] {} specialize[type T] module Outer[T] requires supports(Broken[T]) {} export create Outer[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 700,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Broken[type T] {public type Item=T.Missing} alias Alias[type T] = Broken[T]; module Outer[type T] {} specialize[type T] module Outer[T] requires supports(Alias[T]) {} export create Outer[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // ConceptBoundariesTests.test_b8_cycles_limits_and_unsupported_operations_never_fallback
        Case {
            id: 701,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C[value N:Integer] = evaluate(C[N]) module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(C[N]) {} export create F[1] as x"#),
            ],
            route: Reject,
            codes: &["E_CONCEPT_CYCLE"],
        },
        Case {
            id: 702,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C[value N:Integer] = evaluate(D[N]) concept D[value N:Integer] = evaluate(C[N]) module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(C[N]) {} export create F[1] as x"#),
            ],
            route: Reject,
            codes: &["E_CONCEPT_CYCLE"],
        },
        Case {
            id: 703,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C[value N:Integer] = evaluate(C[N+1]) module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(C[N]) {} export create F[1] as x"#),
            ],
            route: Reject,
            codes: &["E_CONCEPT_LIMIT"],
        },
        Case {
            id: 704,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C[value N:Integer] = evaluate(N / 2 == 0) module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(C[N]) {} export create F[1] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
        // ConceptBoundariesTests.test_b9_rejected_probes_restore_caches_observers_and_allocations
        Case {
            id: 705,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module Valid[type T] {public type Item=T public create Child[T] as child} module Child[type T] {} module F[type T] {} specialize[type T] module F[T] requires supports(Valid[T]) and evaluate(false) {} export create F[Integer] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptBoundariesTests.test_d1_inline_named_alias_parity_for_pending_success_and_failure
        Case {
            id: 706,
            files: &[
                ("/virtual/concept-boundaries.garns", "concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires supports(M.Key) {} "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 707,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires supports(M.Key) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 708,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires supports(M.Key) {} export create F[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 709,
            files: &[
                ("/virtual/concept-boundaries.garns", "concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires evaluate(E[M]) {} "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 710,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires evaluate(E[M]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 711,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires evaluate(E[M]) {} export create F[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 712,
            files: &[
                ("/virtual/concept-boundaries.garns", "concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires evaluate(Alias[M]) {} "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 713,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires evaluate(Alias[M]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 714,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept E[module M] = supports(M.Key) alias Alias[module M] = E[M]; module A {public type Key=Integer} module Empty {} module F[module M] requires evaluate(Alias[M]) {} export create F[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptBoundariesTests.test_d2_d3_concept_primary_full_and_partial_share_selection
        Case {
            id: 715,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(false) module F[type T] requires evaluate(C[T]) {} export create F[Integer] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 716,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(false) module F[type T] requires evaluate(C[T]) {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 717,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C[type T] = evaluate(true) specialize concept C[Text] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(false) module F[type T] requires evaluate(C[T]) {} export create F[list[Integer]] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptBoundariesTests.test_d4_captured_defaults_and_concept_composition
        Case {
            id: 718,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"module A[type T=Integer] {} module B[module M=A] requires supports(M) {} export create B as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 719,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept Positive[value N:Integer] = evaluate(N > 0) concept Default[value N:Integer=2] = evaluate(Positive[N]) module Outer[value N:Integer] {public concept Inner[value V:Integer=N] = evaluate(V == N) and evaluate(Default)} module F[module M] requires evaluate(M.Inner) {} export create F[Outer[3]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptBoundariesTests.test_d5_finite_recursive_concept_specialization_terminates
        Case {
            id: 720,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept Count[value N:Integer] = evaluate(Count[N-1]) specialize concept Count[0] = evaluate(true) module F[value N:Integer] requires evaluate(Count[N]) {} export create F[4] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptBoundariesTests.test_d7_canonical_concept_identity_and_per_use_provenance
        Case {
            id: 721,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept C[value N:Integer] = evaluate(N == 2) module F[value B:Boolean] {} export create F[C[2]] as one export create F[C[1+1]] as two"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptBoundariesTests.test_losing_alias_candidate_does_not_publish_its_concept_target
        Case {
            id: 722,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept Broad[type T] = evaluate(true) concept Narrow[type T] = evaluate(true) alias A[type T] = Broad[T]; specialize[type T] alias A[T] requires evaluate(true) = Broad[T]; specialize[type T] alias A[list[T]] = Narrow[T]; module F[type T] requires evaluate(A[T]) {} export create F[list[Integer]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptBoundariesTests.test_selected_guards_publish_receiver_specific_compiletime_evidence
        Case {
            id: 723,
            files: &[
                ("/virtual/concept-boundaries.garns", r#"concept Enabled[module M] = evaluate(M.enabled) module Flags[public value enabled:Boolean] {} module F[module M] requires evaluate(Enabled[M]) {} module Pick[module M] {} specialize[module M] module Pick[M] requires supports(M.enabled) and evaluate(false) {} export create F[Flags[true]] as yes export create Pick[Flags[false]] as no"#),
            ],
            route: Open,
            codes: &[],
        },
    ]
}
