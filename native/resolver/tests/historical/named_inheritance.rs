{
    const SOURCE_1: &str = r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as storage {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#;
    const SOURCE_2: &str = r#"export renamer Names {
    format "garns.renamer" version 1
    state accepted
    target mainDeployment
    lowerer "garns.postgresql" mapping version 1
    backend postgresql
    namespace "public"
    proposal "names.proposed.garns"
    baseline {
        mode bootstrap
        accepted none
        applied none
        physical none
        model "sha256:c0da5820936e34d2df597286680783a3ce2b599c5d7d7b0161423cb3111ea05d"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.data.storage.Rows {
        state resolved
        object "relation:9d5fc17338ea5bb276807b46a06a333831082c7d744fff1754609145ae790f8c"
        property "relation.table_name" = "application_data_storage_rows"
    }
    rename mainDeployment.application.data.storage.Rows.id {
        state resolved
        object "field:740fd7f4c49e5ccf2f21d842ab8a64f82fda2a9ded689179774af6da102f8437"
        property "field.column_name" = "id"
    }
}
"#;
    const SOURCE_3: &str = r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as contacts, Base[Integer] as accounts {}world App {public create Both as data public query read() {select {data.contacts.Rows}}} deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#;
    &[
        // NamedInheritanceTests.test_alias_collisions_are_errors
        Case {
            id: 1034,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as X, Base[Integer] as X {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_INHERITANCE_ALIAS"],
        },
        Case {
            id: 1035,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as X {public create Base[Integer] as X}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_INHERITANCE_ALIAS"],
        },
        Case {
            id: 1036,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as Rows {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_INHERITANCE_ALIAS"],
        },
        // NamedInheritanceTests.test_alias_rename_requires_explicit_mapping_reconciliation
        Case {
            id: 1037,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1038,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as renamed {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE", "E_RENAMER_PATH", "E_RENAMER_PATH"],
        },
        // NamedInheritanceTests.test_aliases_remain_distinct_under_separate_parent_creations
        Case {
            id: 1039,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as storage {}world App {public create Both as first public create Both as second } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // NamedInheritanceTests.test_definition_can_move_under_a_namespace_without_changing_creation_paths
        Case {
            id: 1040,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1041,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1042,
            files: &[
                ("/virtual/main.garns", r#"module Definitions {public module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}}module Both inherits Definitions.Base[Text] as storage {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // NamedInheritanceTests.test_definition_rename_keeps_creation_paths_and_accepted_names
        Case {
            id: 1043,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1044,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1045,
            files: &[
                ("/virtual/main.garns", r#"module MovedDefinition[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits MovedDefinition[Text] as storage {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // NamedInheritanceTests.test_diamonds_deduplicate_only_identical_bound_origins
        Case {
            id: 1046,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module L inherits Base[Text] as base {} module R inherits Base[Text] as base {} module Both inherits L as left, R as right {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1047,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module L inherits Base[Text] as base {} module R inherits Base[Integer] as base {} module Both inherits L as left, R as right {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // NamedInheritanceTests.test_named_base_does_not_allocate_a_fresh_copy
        Case {
            id: 1048,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as inherited {public create Base[Text] as fresh}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // NamedInheritanceTests.test_named_shared_paths_do_not_traverse_type_formals
        Case {
            id: 1049,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}create Base[Text] as left create Base[Integer] as right module Both {public shared inherit left as L public shared inherit right as R}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // NamedInheritanceTests.test_nested_creations_make_base_stateful
        Case {
            id: 1050,
            files: &[
                ("/virtual/main.garns", r#"module Inner[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Base[type Id] {public create Inner[Id] as child} module Both inherits Base[Text] {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_INHERITANCE_NAME"],
        },
        Case {
            id: 1051,
            files: &[
                ("/virtual/main.garns", r#"module Inner[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Base[type Id] {public create Inner[Id] as child} module Both inherits Base[Text] as storage {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // NamedInheritanceTests.test_private_storage_is_enumerated_without_exporting_it_to_queries
        Case {
            id: 1052,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 private resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as storage {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1053,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 private resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as storage {}world App {public query read() {select {data.storage.Rows}} public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_VISIBILITY"],
        },
        // NamedInheritanceTests.test_qualified_specializations_can_have_different_contents
        Case {
            id: 1054,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}specialize module Base[Integer] {public record R {id:Integer} public resource Numbers of R {identity(id) supplied}} module Both inherits Base[Text] as contacts, Base[Integer] as accounts {}world App {public create Both as data public query read() {select {data.accounts.Numbers}}} deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // NamedInheritanceTests.test_storage_inspection_preserves_recursive_creation_detection
        Case {
            id: 1055,
            files: &[
                ("/virtual/main.garns", r#"module Endless[type T] {public create Endless[T] as next} module Both inherits Endless[Text] {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_INSTANCE_CYCLE"],
        },
        // NamedInheritanceTests.test_two_bound_bases_are_named_in_both_source_and_renamer
        Case {
            id: 1056,
            files: &[
                ("/virtual/main.garns", SOURCE_3),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1057,
            files: &[
                ("/virtual/main.garns", SOURCE_3),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1058,
            files: &[
                ("/virtual/main.garns", SOURCE_3),
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state accepted
    target mainDeployment
    lowerer "garns.postgresql" mapping version 1
    backend postgresql
    namespace "public"
    proposal "names.proposed.garns"
    baseline {
        mode bootstrap
        accepted none
        applied none
        physical none
        model "sha256:8e882b2217b480c4c876e0468f6041cf4596db03dfe5ad65dbb6c8b487ff9f6b"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.data.accounts.Rows {
        state resolved
        object "relation:3e7dbee154684f25248778ada586ca9695d25a284008330f1a8ceca3546908c2"
        property "relation.table_name" = "application_data_accounts_rows"
    }
    rename mainDeployment.application.data.accounts.Rows.id {
        state resolved
        object "field:90d0cc64917ded89d95f7c4aea4d0330036badfea3a0a808659454c2f1877ee3"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.data.contacts.Rows {
        state resolved
        object "relation:28460ce89ad073937a2e93d8577dd8439c012a01a3380a8fd7d498f518eeb878"
        property "relation.table_name" = "application_data_contacts_rows"
    }
    rename mainDeployment.application.data.contacts.Rows.id {
        state resolved
        object "field:df10581bcf9869180aa81bbf95f91345142770bfdb7d9bcd0404de2906cf570f"
        property "field.column_name" = "id"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // NamedInheritanceTests.test_type_only_inheritance_does_not_require_a_name
        Case {
            id: 1059,
            files: &[
                ("/virtual/main.garns", r#"module Base {public type Value=Text} module Both inherits Base {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // NamedInheritanceTests.test_unnamed_storage_base_is_rejected_without_any_renamer
        Case {
            id: 1060,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] {}world App {public create Both as data } deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_INHERITANCE_NAME"],
        },
        // NamedInheritanceTests.test_unqualified_ambiguous_member_is_still_an_error
        Case {
            id: 1061,
            files: &[
                ("/virtual/main.garns", r#"module Base[type Id] {
 public record Row {id:Id}
 public resource Rows of Row {identity(id) supplied}
}module Both inherits Base[Text] as contacts, Base[Integer] as accounts {}world App {public create Both as data public query read() {select {data.Rows}}} deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_AMBIGUOUS"],
        },
    ]
}
