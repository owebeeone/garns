{
    const SOURCE_1: &str = r#"module Example {public record Entry {id:Integer label:Text} public resource Entries of Entry {identity(id) supplied}} module Derived inherits Example as persistence {} create Derived as Stray world PublicWorld {public create Derived as Data} export create PublicWorld as Live"#;
    &[
        // PublicInventoryTests.test_foreign_reference_requires_selected_canonical_target_family
        Case {
            id: 1120,
            files: &[
                ("/virtual/schema.garns", r#"module Example {public record Entry {id:Integer label:Text} public resource Entries of Entry {identity(id) supplied}} create Example as Canonical create Example as Stray module Links {public type OwnerId=identity[Stray.Entries] public record Link {id:Integer owner:OwnerId} public resource Links of Link {identity(id) supplied}} module Bundle {public shared inherit Canonical as Owners public create Links as Child} world W {public create Bundle as Data} export create W as Live"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1121,
            files: &[
                ("/virtual/schema.garns", r#"module Example {public record Entry {id:Integer label:Text} public resource Entries of Entry {identity(id) supplied}} create Example as Canonical create Example as Stray module Links {public type OwnerId=identity[Canonical.Entries] public record Link {id:Integer owner:OwnerId} public resource Links of Link {identity(id) supplied}} module Bundle {public shared inherit Canonical as Owners public create Links as Child} world W {public create Bundle as Data} export create W as Live"#),
            ],
            route: Complete,
            codes: &[],
        },
        // PublicInventoryTests.test_resource_selection_requires_actual_world_instance_identity
        Case {
            id: 1122,
            files: &[
                ("/virtual/schema.garns", SOURCE_1),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1123,
            files: &[
                ("/virtual/schema.garns", SOURCE_1),
            ],
            route: Complete,
            codes: &[],
        },
    ]
}
