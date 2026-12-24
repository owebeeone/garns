{
    &[
        // RenamerSyntaxTests.test_analysis_cannot_silently_ignore_import
        Case {
            id: 1227,
            files: &[
                ("/virtual/main.garns", r#"world App {} create App as app deployment mainDeployment {world app import "missing.garns" as Names}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_IMPORT_MISSING"],
        },
        // RenamerSyntaxTests.test_multiple_distinct_selected_renamers_are_ambiguous
        Case {
            id: 1228,
            files: &[
                ("/virtual/a.garns", r#"export renamer A {proposal "a.out"}"#),
                ("/virtual/b.garns", r#"export renamer B {proposal "b.out"}"#),
                ("/virtual/main.garns", r#"world App {} create App as app deployment mainDeployment {world app import "a.garns" as P select {A} import "b.garns" as Q select {B}}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_AMBIGUOUS"],
        },
        // RenamerSyntaxTests.test_ordinary_import_resolves_a_concrete_world_in_deployment
        Case {
            id: 1229,
            files: &[
                ("/virtual/data.garns", r#"export world App {}"#),
                ("/virtual/main.garns", r#"deployment Main {import "data.garns" as P select {App} create App as app world app}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // RenamerSyntaxTests.test_package_only_import_does_not_activate_unselected_renamer_during_analysis
        Case {
            id: 1230,
            files: &[
                ("/virtual/names.garns", r#"export renamer Names {proposal "out.garns"}"#),
                ("/virtual/main.garns", r#"world App {} create App as app deployment mainDeployment {world app import "names.garns" as Mapping}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // RenamerSyntaxTests.test_selected_bound_world_keeps_its_arguments_and_instance_identity
        Case {
            id: 1231,
            files: &[
                ("/virtual/data.garns", r#"world App[type Id] {public record Row {id:Id}} export create App[Text] as app"#),
                ("/virtual/main.garns", r#"deployment mainDeployment {import "data.garns" as P select {app} world app}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // RenamerSyntaxTests.test_selected_renamer_requires_a_store_naming_contract
        Case {
            id: 1232,
            files: &[
                ("/virtual/names.garns", r#"export renamer Names {proposal "out.garns"}"#),
                ("/virtual/main.garns", r#"world App {} create App as app deployment mainDeployment {world app import "names.garns" as Mapping select {Names}}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_BACKEND"],
        },
        // RenamerSyntaxTests.test_standalone_renamer_requires_deployment_context
        Case {
            id: 1233,
            files: &[
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state proposed
    target mainDeployment
    lowerer "garns.postgresql" mapping version 1
    backend postgresql
    namespace "public"
    proposal "names.proposed.garns"
    baseline {
        mode continuation
        accepted "sha256:1111111111111111111111111111111111111111111111111111111111111111"
        applied "sha256:2222222222222222222222222222222222222222222222222222222222222222"
        physical "sha256:3333333333333333333333333333333333333333333333333333333333333333"
        model "sha256:4444444444444444444444444444444444444444444444444444444444444444"
        binding "test/crm/postgresql"
    }
    rename mainDeployment.application.data.Companies {
        state resolved
        object "relation:company"
        property "relation.table_name" = "companies"
    }
    rename mainDeployment.application.data.LegacyCompany.name {
        state unresolved
        object "field:legacy-company-name"
        property "field.column_name" = "company_name"
    }
    rename mainDeployment.application.data.Companies.id {
        state unmapped
        object none
        property "field.column_name" = none
    }
}
"#),
            ],
            route: Reject,
            codes: &["E_RENAMER_CONTEXT"],
        },
    ]
}
