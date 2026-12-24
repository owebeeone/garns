{
    &[
        // NativeTypeRoleTests.test_forwarded_and_default_type_bindings_preserve_optional
        Case {
            id: 1062,
            files: &[
                ("/virtual/native-types-synthetic.garns", r#"module M[type T]{record R{xs:list[optional T]}} create M[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1063,
            files: &[
                ("/virtual/native-types-synthetic.garns", r#"module M[type T=list[optional Text]]{record R{xs:T}} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // NativeTypeRoleTests.test_nested_optional_application_and_prefix
        Case {
            id: 1064,
            files: &[
                ("/virtual/native-types-synthetic.garns", r#"module M{record R{xs:optional[list[optional Text]]}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // NativeTypeRoleTests.test_prefix_optional_inside_application_actual
        Case {
            id: 1065,
            files: &[
                ("/virtual/native-types-synthetic.garns", r#"module M{record R{xs:list[optional Text]}}"#),
            ],
            route: Complete,
            codes: &[],
        },
    ]
}
