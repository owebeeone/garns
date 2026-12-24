{
    &[
        // CandidateConceptTests.test_independent_list_conflicts_remain_hard_for_all_permutations
        Case {
            id: 724,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports([M.enabled, 1, "x"]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 725,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports([M.enabled, "x", 1]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 726,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports([1, M.enabled, "x"]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 727,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports([1, "x", M.enabled]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 728,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports(["x", M.enabled, 1]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 729,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports(["x", 1, M.enabled]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // CandidateConceptTests.test_independent_operand_admission_remains_hard_in_both_orders
        Case {
            id: 730,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports(M.enabled / true) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 731,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports(true / M.enabled) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 732,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports(M.enabled and 1) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 733,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public alias enabled = ("s");} module F[module M] {} specialize[module M] module F[M] requires supports(1 and M.enabled) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // CandidateConceptTests.test_missing_dependent_lookup_does_not_hide_independent_siblings
        Case {
            id: 734,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports(M.Missing + Unknown) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 735,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports(Unknown + M.Missing) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 736,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports([M.Missing, Unknown]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 737,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports([Unknown, M.Missing]) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 738,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports(M.Missing and (1 + "x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 739,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {} module F[module M] {} specialize[module M] module F[M] requires supports((1 + "x") and M.Missing) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
    ]
}
