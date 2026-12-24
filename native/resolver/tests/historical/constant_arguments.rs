{
    &[
        // ConstantArgumentTests.test_expected_types_defaults_and_dependent_constraints
        Case {
            id: 781,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[value V:list[Integer]] {} export create M[[]] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 782,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[value V:list[Integer] = []] {} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 783,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[value V:list[list[Integer]]] {} export create M[[[],[]]] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 784,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[type T,value V:T] {} export create M[Integer,1] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 785,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[type T,value V:T] {} export create M[Text,"x"] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 786,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[type T,value V:list[T]] {} export create M[Integer,[]] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 787,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[type T,value V:T=1] {} export create M[Integer] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 788,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Inner[value V:Integer] {} module Outer[value N:Integer] {create Inner[N+1] as nested} export create Outer[2] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 789,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Outer[type T] {module Inner[value V:list[T]] {} create Inner[[]] as nested} export create Outer[Integer] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConstantArgumentTests.test_generic_bracket_arguments_still_parse_unambiguously
        Case {
            id: 790,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[type T] {} export create M[list[Text]] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ConstantArgumentTests.test_integer_and_string_constant_expressions
        Case {
            id: 791,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[value V:Integer] {} export create M[1+2*3] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 792,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[value V:Text] {} export create M["crm"+"_sales"] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ConstantArgumentTests.test_reference_intent_and_record_use_shared_binding_owner
        Case {
            id: 793,
            files: &[
                ("/virtual/constant-declarations.garns", r#"module Data {public intent B[value N:Integer]:Integer requires $>=N public record R[type T] {id:T} public record Row {item:R[B[1+2]]}} create Data as data"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ConstantArgumentTests.test_shared_core_is_called_by_both_consumers
        Case {
            id: 794,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[value V:Integer=1] {} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ConstantArgumentTests.test_shared_pattern_and_ordering_owners
        Case {
            id: 795,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[type T] {} specialize module M[Text] {} export create M[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ConstantArgumentTests.test_typed_source_errors_in_both_consumers
        Case {
            id: 796,
            files: &[
                ("/virtual/constant-errors.garns", r#"module M[value V:list[Integer]] {} export create M[[1]+[2]] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 797,
            files: &[
                ("/virtual/constant-errors.garns", r#"module M[value V:list[Integer]] {} export create M[[1]+1] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 798,
            files: &[
                ("/virtual/constant-errors.garns", r#"module M[value V:list[Integer]] {} export create M[[1,"x"]] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
    ]
}
