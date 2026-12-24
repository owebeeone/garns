{
    &[
        // ValidationIntegrationTests.test_imported_template_and_inherited_substitution
        Case {
            id: 1457,
            files: &[
                ("/virtual/app.garns", r#"import "base.garns" as p select {Base} module Child[type U] inherits Base[list[U]] {} module Grand[type V] inherits Child[V] {} create Grand[Text] as words create Grand[Integer] as numbers export words,numbers"#),
                ("/virtual/base.garns", r#"export module Base[type T] {public type Item=T}"#),
            ],
            route: Complete,
            codes: &[],
        },
    ]
}
