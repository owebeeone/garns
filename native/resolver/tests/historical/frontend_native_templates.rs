{
    &[
        // NativeTemplateTests.test_applied_type_and_boolean_list
        Case {
            id: 897,
            files: &[
                ("/virtual/native-templates.garns", r#"module Box[type T] {} export create Box[list[Integer]] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 898,
            files: &[
                ("/virtual/native-templates.garns", r#"module Box[value Bs:list[Boolean]] {} export create Box[[true,false]] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // NativeTemplateTests.test_default_captured_concepts_and_transparent_alias
        Case {
            id: 899,
            files: &[
                ("/virtual/native-templates.garns", r#"module Box[type T] {} alias Applied=Box[Integer]; export create Applied as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 900,
            files: &[
                ("/virtual/native-templates.garns", r#"concept Positive[value N:Integer=1] = evaluate(N > 0) module M[value B:Boolean]{} export create M[Positive] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 901,
            files: &[
                ("/virtual/native-templates.garns", r#"module Outer[value N:Integer] { concept C[value M:Integer=N] = evaluate(M == N) public create Inner[C] as child } module Inner[value B:Boolean] {} export create Outer[2] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        // NativeTemplateTests.test_independent_error_survives_dependent_support_failure
        Case {
            id: 902,
            files: &[
                ("/virtual/native-templates.garns", r#"module Empty {} concept Check[module M] = supports(M.Missing) module Box[module M] requires evaluate(Check[M]) {} export create Box[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 903,
            files: &[
                ("/virtual/native-templates.garns", r#"module Empty {} concept Check[module M] = supports(M.Missing+Unknown) module Box[module M] requires evaluate(Check[M]) {} export create Box[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 904,
            files: &[
                ("/virtual/native-templates.garns", r#"module Empty {} concept Check[module M] = supports(Unknown+M.Missing) module Box[module M] requires evaluate(Check[M]) {} export create Box[Empty] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // NativeTemplateTests.test_local_and_family_guard_eligibility
        Case {
            id: 905,
            files: &[
                ("/virtual/native-templates.garns", r#"module F[value N:Integer] requires evaluate(N > 0) {} specialize module F[0] {} export create F[0] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 906,
            files: &[
                ("/virtual/native-templates.garns", r#"module F[value N:Integer] requires evaluate(N > 0) {} export create F[0] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 907,
            files: &[
                ("/virtual/native-templates.garns", r#"module F[value N:Integer] requires all evaluate(N > 0) {} specialize module F[0] {} export create F[0] as x"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // NativeTemplateTests.test_named_concept_forwarding_and_selection
        Case {
            id: 908,
            files: &[
                ("/virtual/native-templates.garns", r#"concept Positive[value N:Integer] = evaluate(N > 0) module M[value N:Integer] requires evaluate(Positive[N]) {} export create M[2] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 909,
            files: &[
                ("/virtual/native-templates.garns", r#"concept C[value N:Integer] = evaluate(false) specialize concept C[1] = evaluate(true) module M requires evaluate(C[1]) {} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 910,
            files: &[
                ("/virtual/native-templates.garns", r#"concept C[type T] = evaluate(false) specialize[type T] concept C[list[T]] = evaluate(true) module M requires evaluate(C[list[Integer]]) {} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // NativeTemplateTests.test_type_context_admits_types_and_rejects_runtime_forms
        Case {
            id: 911,
            files: &[
                ("/virtual/native-templates.garns", r#"module M { type One=Integer type Choice=Integer | Text type Maybe=optional[Integer] record Shape { item:Integer } }"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 912,
            files: &[
                ("/virtual/native-templates.garns", r#"module M[type T] {} export create M[{}] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 913,
            files: &[
                ("/virtual/native-templates.garns", r#"module M {record R {field:1}}"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        Case {
            id: 914,
            files: &[
                ("/virtual/native-templates.garns", r#"module M {record R {field:true}}"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        Case {
            id: 915,
            files: &[
                ("/virtual/native-templates.garns", r#"module M {record R {field:"text"}}"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        Case {
            id: 916,
            files: &[
                ("/virtual/native-templates.garns", r#"module M {record R {field:1+2}}"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        Case {
            id: 917,
            files: &[
                ("/virtual/native-templates.garns", r#"module M {record R {field:length("text")}}"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT_FORM"],
        },
        Case {
            id: 918,
            files: &[
                ("/virtual/native-templates.garns", r#"module M {record R {field:[1][0]}}"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
    ]
}
