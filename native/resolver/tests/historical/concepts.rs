{
    &[
        // ConceptsTests.test_concept_specialization_false_does_not_retry_primary
        Case {
            id: 390,
            files: &[
                ("/virtual/concepts.garns", r#"concept C[value N:Integer] = evaluate(true) specialize concept C[1] = evaluate(false) module F[value N:Integer] requires evaluate(C[N]) {} export create F[1] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 391,
            files: &[
                ("/virtual/concepts.garns", r#"concept C[value N:Integer] = evaluate(true) specialize concept C[1] = evaluate(true) module F[value N:Integer] requires evaluate(C[N]) {} export create F[1] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptsTests.test_cycles_and_closed_errors_are_hard
        Case {
            id: 392,
            files: &[
                ("/virtual/concepts.garns", r#"concept Loop = evaluate(Loop)"#),
            ],
            route: Reject,
            codes: &["E_CONCEPT_CYCLE"],
        },
        Case {
            id: 393,
            files: &[
                ("/virtual/concepts.garns", r#"concept Bad = supports(Missing)"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 394,
            files: &[
                ("/virtual/concepts.garns", r#"concept Bad = true"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_INVALID_VALUE"],
        },
        Case {
            id: 395,
            files: &[
                ("/virtual/concepts.garns", r#"concept Bad = evaluate(1)"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // ConceptsTests.test_false_local_requirement_and_family_requirement
        Case {
            id: 396,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] requires evaluate(N > 0) {} export create F[0] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 397,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] requires evaluate(N > 0) {} specialize module F[0] {} export create F[0] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 398,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] requires all evaluate(N > 0) {} specialize module F[0] {} export create F[0] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 399,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {} specialize module F[0] {} export create F[0] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptsTests.test_generic_conditions_are_pending_until_application
        Case {
            id: 400,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] requires evaluate(N > 0) {}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 401,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] requires evaluate(N > 0) {} export create F[0] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptsTests.test_guarded_full_duplicates_are_rejected_at_registration
        Case {
            id: 402,
            files: &[
                ("/virtual/concepts.garns", r#"module M[type T] {} specialize module M[Text] requires evaluate(true) {} specialize module M[Text] requires evaluate(true) {} export create M[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 403,
            files: &[
                ("/virtual/concepts.garns", r#"module M[type T] {} specialize module M[Text] requires evaluate(1 < 2) {} specialize module M[Text] requires evaluate(true) {} export create M[Integer] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 404,
            files: &[
                ("/virtual/concepts.garns", r#"module M[type T] {} specialize module M[Text] requires evaluate(1 < 2) {} specialize module M[Text] requires evaluate(true) {} export create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        // ConceptsTests.test_guarded_identical_patterns_filter_before_ordering
        Case {
            id: 405,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] {} specialize module F[1] requires evaluate(true) {} specialize module F[1] requires evaluate(false) {} export create F[1] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 406,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] {} specialize module F[1] requires evaluate(true) {} specialize module F[1] requires evaluate(1 < 2) {} export create F[1] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        // ConceptsTests.test_guarded_partial_duplicates_are_alpha_and_position_independent
        Case {
            id: 407,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] {}
specialize[value N:Integer] module F[N] requires evaluate(N > 0) {}

specialize[value Count:Integer] module F[Count] requires evaluate(Count > 0) {}
export create F[0] as x"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 408,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] {}
specialize[type T] module F[list[T]] requires supports(T.Key) {}

specialize[type U] module F[list[U]] requires supports(U.Key) {}
export create F[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 409,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T,type U] {} specialize[type T,type U] module F[list[T],list[U]] requires supports(T.Key) {} specialize[type Y,type X] module F[list[X],list[Y]] requires supports(X.Key) {} export create F[Integer,Text] as x"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        Case {
            id: 410,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] {} specialize[type T] module F[list[T]] requires supports(T.T) {} specialize[type U] module F[list[U]] requires supports(U.U) {} export create F[Integer] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptsTests.test_named_concept_and_boolean_argument
        Case {
            id: 411,
            files: &[
                ("/virtual/concepts.garns", r#"concept Positive[value N:Integer] = evaluate(N > 0) module M[value N:Integer] requires evaluate(Positive[N]) {} export create M[2] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 412,
            files: &[
                ("/virtual/concepts.garns", r#"concept Yes = evaluate(true) module M[value B:Boolean] {} export create M[Yes] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ConceptsTests.test_nongeneric_module_guards_have_positioned_outcomes_in_both_routes
        Case {
            id: 413,
            files: &[
                ("/virtual/concepts.garns", r#"module M requires evaluate(true) {}
export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 414,
            files: &[
                ("/virtual/concepts.garns", r#"module M requires evaluate(false) {}
export create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 415,
            files: &[
                ("/virtual/concepts.garns", r#"module M requires all evaluate(true) {}
export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 416,
            files: &[
                ("/virtual/concepts.garns", r#"module M requires all evaluate(false) {}
export create M as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptsTests.test_plan_c5_general_patterns_and_primary_fallback
        Case {
            id: 417,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(N > 0) {} specialize[value N:Integer] module F[N] requires evaluate(N < 0) {} export create F[1] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 418,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(N > 0) {} specialize[value N:Integer] module F[N] requires evaluate(N < 0) {} export create F[-1] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 419,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(N > 0) {} specialize[value N:Integer] module F[N] requires evaluate(N < 0) {} export create F[0] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 420,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] {} specialize[value N:Integer] module F[N] requires evaluate(N > 0) {} specialize[value N:Integer] module F[N] requires evaluate(N >= 0) {} export create F[1] as x"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        // ConceptsTests.test_primary_only_family_and_duplicate_clauses
        Case {
            id: 421,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] {} specialize module F[1] requires all evaluate(true) {}"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 422,
            files: &[
                ("/virtual/concepts.garns", r#"module F[value N:Integer] requires evaluate(true) requires evaluate(false) {}"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptsTests.test_supports_false_value_differs_from_evaluate_false
        Case {
            id: 423,
            files: &[
                ("/virtual/concepts.garns", r#"module A[public value enabled:Boolean] {} concept C[module M] = supports(M.enabled) module F[module M] requires evaluate(C[M]) {} export create F[A[false]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 424,
            files: &[
                ("/virtual/concepts.garns", r#"module A[public value enabled:Boolean] {} concept C[module M] = evaluate(M.enabled) module F[module M] requires evaluate(C[M]) {} export create F[A[false]] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptsTests.test_supports_missing_dependent_member_and_short_circuit
        Case {
            id: 425,
            files: &[
                ("/virtual/concepts.garns", r#"concept Has[module M] = supports(M.Key) module Yes {public type Key=Integer} module No {} module F[module M] requires evaluate(Has[M]) {} export create F[Yes] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 426,
            files: &[
                ("/virtual/concepts.garns", r#"concept Has[module M] = supports(M.Key) module Yes {public type Key=Integer} module No {} module F[module M] requires evaluate(Has[M]) {} export create F[No] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 427,
            files: &[
                ("/virtual/concepts.garns", r#"concept Has[module M] = supports(M.missing) and evaluate(M.missing) module No {} module F[module M] requires evaluate(Has[M]) {} export create F[No] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptsTests.test_supports_named_call_arguments_bind_by_name
        Case {
            id: 428,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(x=1,y="a")) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 429,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(y="a",x=1)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 430,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(1,y="a")) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 431,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(wrong=1,y="a")) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 432,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(x=1,x=2)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 433,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(1,x=2)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 434,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(x=1)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 435,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer,y:Text)=true} concept C[module M] = supports(M.Check(y=1,x="a")) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 436,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer)=true} concept C[module M] = supports(M.Check(x=1)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 437,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer)=true} concept C[module M] = supports(M.Check(wrong=1)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptsTests.test_supports_typechecks_calls_without_evaluating_runtime_body
        Case {
            id: 438,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer)=true} concept C[module M] = supports(M.Check(1)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 439,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer)=true} concept C[module M] = supports(M.Check("x")) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 440,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer)=true} concept C[module M] = supports(M.Check()) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 441,
            files: &[
                ("/virtual/concepts.garns", r#"module A {public predicate Check(x:Integer)=true} concept C[module M] = evaluate(M.Check(1)) module F[module M] requires evaluate(C[M]) {} export create F[A] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
    ]
}
