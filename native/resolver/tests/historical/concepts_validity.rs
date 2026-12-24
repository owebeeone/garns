{
    &[
        // PromotedValidityTests.test_closed_invalid_operands_are_hard
        Case {
            id: 752,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(1+"x") {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 753,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(not 1) {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 754,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(1 and 2) {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 755,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(1<"x") {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // PromotedValidityTests.test_dependent_invalid_expression_falls_back
        Case {
            id: 756,
            files: &[
                ("/virtual/concepts.garns", r#"module P {public alias enabled=(1);} module F[module M] {} specialize[module M] module F[M] requires supports(M.enabled+"x") {} export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 757,
            files: &[
                ("/virtual/concepts.garns", r#"module P {public alias enabled=(1);} module F[module M] {} specialize[module M] module F[M] requires supports(not M.enabled) {} export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 758,
            files: &[
                ("/virtual/concepts.garns", r#"module P {public alias enabled=(1);} module F[module M] {} specialize[module M] module F[M] requires supports(M.enabled and true) {} export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 759,
            files: &[
                ("/virtual/concepts.garns", r#"module P {public alias enabled=(1);} module F[module M] {} specialize[module M] module F[M] requires supports(M.enabled<"x") {} export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // PromotedValidityTests.test_division_probe_does_not_compute
        Case {
            id: 760,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(1/0) {} export create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 761,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires evaluate(1/0) {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_UNSUPPORTED"],
        },
        // PromotedValidityTests.test_nested_list_dependent_mismatch_still_falls_back
        Case {
            id: 762,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module P {public alias enabled=(1);} module F[module M] {} specialize[module M] module F[M] requires supports([[M.enabled],["x"]]) {} export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // PromotedValidityTests.test_nested_list_pending_types_refine_after_binding
        Case {
            id: 763,
            files: &[
                ("/virtual/constant-arguments.garns", "module F[module M] requires supports([[M.enabled],[1]]) {} "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 764,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module P {public alias enabled=(1);} module F[module M] requires supports([[M.enabled],[1]]) {}  export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 765,
            files: &[
                ("/virtual/constant-arguments.garns", "module F[module M] requires supports([[1],[M.enabled]]) {} "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 766,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module P {public alias enabled=(1);} module F[module M] requires supports([[1],[M.enabled]]) {}  export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 767,
            files: &[
                ("/virtual/constant-arguments.garns", "module F[module M] requires supports([[M.enabled],[\"s\"]]) {} "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 768,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module P {public alias enabled=("s");} module F[module M] requires supports([[M.enabled],["s"]]) {}  export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 769,
            files: &[
                ("/virtual/constant-arguments.garns", "module F[module M] requires supports([[\"s\"],[M.enabled]]) {} "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 770,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module P {public alias enabled=("s");} module F[module M] requires supports([["s"],[M.enabled]]) {}  export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // PromotedValidityTests.test_type_entities_are_not_primitive_values
        Case {
            id: 771,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(Integer+1) {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 772,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(not Boolean) {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 773,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(Text+"x") {} export create F[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 774,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(Integer) {} export create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 775,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(Boolean) {} export create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 776,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(Text) {} export create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 777,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(1+1) {} export create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 778,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports(not false) {} export create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 779,
            files: &[
                ("/virtual/concepts.garns", r#"module F[type T] requires supports("a"+"b") {} export create F[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 780,
            files: &[
                ("/virtual/concepts.garns", r#"module P {public predicate Check(x:Integer)=true} module F[module M] requires supports(M.Check(1) and true) {} export create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
    ]
}
