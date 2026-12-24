{
    &[
        // NativeStaticPathTests.test_alias_as_rejects_call_index_and_application
        Case {
            id: 1335,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module A[type T]{}
alias A() as B"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        Case {
            id: 1336,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module A[type T]{}
alias A[0] as B"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        Case {
            id: 1337,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module A[type T]{}
alias A[Integer] as B"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        // NativeStaticPathTests.test_field_binding_labels_reject_all_nonstatic_suffixes
        Case {
            id: 1338,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module M {
record R{x:Integer}
operation P(){effects{new R{x() =1}}}}"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        Case {
            id: 1339,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module M {
record R{x:Integer}
operation P(){effects{new R{x[0] =1}}}}"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        Case {
            id: 1340,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module M {
record R{x:Integer}
operation P(){effects{new R{x[Integer] =1}}}}"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        // NativeStaticPathTests.test_keys_dependencies_and_configuration_slots
        Case {
            id: 1341,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module M{record R{x:Integer} resource Rows of R{identity(x()) supplied}}"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        Case {
            id: 1342,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module M{record R{x:Integer} source S of R{key(x[0])}}"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH", "E_COLLECTION_KEY"],
        },
        Case {
            id: 1343,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module M{record R{x:Integer} source S of R{key(x)} query Read(){depends{S[Integer]} select{S}}}"#),
            ],
            route: Reject,
            codes: &["E_DEPENDS_ROOT", "E_STATIC_PATH"],
        },
        Case {
            id: 1344,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"world App{} create App as app build mainBuild{world app()}"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        Case {
            id: 1345,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module M{} create M as app deployment mainDeployment{binding app[0] with read}"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH", "E_CONFIGURATION_KIND"],
        },
        Case {
            id: 1346,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module A{} module B{shared inherit A()}"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
        // NativeStaticPathTests.test_plain_dotted_labels_and_alias_controls
        Case {
            id: 1347,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module M{record Address{x:Integer} record R{address:Address} operation P(){effects{new R{address.x=1}}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1348,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module A{} alias A as B create B as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1349,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module Box[type T]{public type Item=T} alias Applied=Box[Integer]; create Applied as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        // NativeStaticPathTests.test_shape_errors_are_hard_even_in_unused_generic_specializations
        Case {
            id: 1350,
            files: &[
                ("/virtual/static-shape-synthetic.garns", r#"module P{} module F[module M]{} specialize[module M] module F[M]{alias M() as Invalid} create F[P] as selected"#),
            ],
            route: Reject,
            codes: &["E_STATIC_PATH"],
        },
    ]
}
