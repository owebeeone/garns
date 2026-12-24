{
    &[
        // ExportInstanceTests.test_exported_instance_keeps_arity_and_duplicate_checks
        Case {
            id: 799,
            files: &[
                ("/virtual/test.garns", r#"module Box[type T] {} export create Box as selected"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 800,
            files: &[
                ("/virtual/test.garns", r#"module M {} export create M as selected export selected"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_EXPORT"],
        },
        // ExportInstanceTests.test_parameterized_instance_aliases_preserve_identity_and_substitution
        Case {
            id: 801,
            files: &[
                ("/virtual/base.garns", r#"module Box[type T] {public type Item=T} export create Box[Text] as words export create Box[Integer] as numbers"#),
                ("/virtual/middle.garns", r#"import "base.garns" as base select {export words as Renamed} export base.words as Again"#),
                ("/virtual/app.garns", r#"import "middle.garns" as middle select {Renamed, Again} import "base.garns" as base select {numbers} module Consumer {type A=Renamed.Item type B=Again.Item type C=numbers.Item}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ExportInstanceTests.test_separate_export_remains_supported
        Case {
            id: 802,
            files: &[
                ("/virtual/base.garns", r#"module M {public type Item=Text} create M as selected export selected"#),
                ("/virtual/app.garns", r#"import "base.garns" as p select {selected} module C {type T=selected.Item}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ExportInstanceTests.test_unexported_instance_and_private_members_stay_hidden
        Case {
            id: 803,
            files: &[
                ("/virtual/base.garns", r#"module M {} create M as hidden"#),
                ("/virtual/app.garns", r#"import "base.garns" as p select {hidden}"#),
            ],
            route: Reject,
            codes: &["E_NOT_EXPORTED"],
        },
        Case {
            id: 804,
            files: &[
                ("/virtual/base.garns", r#"module M {private type Secret=Text} export create M as selected"#),
                ("/virtual/app.garns", r#"import "base.garns" as p module C {type T=p.selected.Secret}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
    ]
}
