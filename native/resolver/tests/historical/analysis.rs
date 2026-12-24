{
    const SOURCE_1: &str = r#"
module Data[type T] {public record Row {id:T} public source Rows of Row {key(id)}}
world App[type T] {create Data[T] as data}
build Api[type T] {create App[T] as app world app}
deployment Storage[type T] {create App[T] as app world app}
export create Api[Text] as TextBuild
export create Storage[Text] as TextDeployment
export create Api[Integer] as IntegerBuild
export create Storage[Integer] as IntegerDeployment
"#;
    &[
        // AnalysisTests.test_bad_forwarded_argument_and_inherited_deployment
        Case {
            id: 1,
            files: &[
                ("/virtual/main.garns", r#"world App[type T] {} build Api[type T] {create App[Missing] as app world app} create Api[Text] as mainBuild"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_NAME"],
        },
        Case {
            id: 2,
            files: &[
                ("/virtual/main.garns", r#"world App {} create App as app deployment Base {world app} deployment mainDeployment extends Base {}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // AnalysisTests.test_both_defaults_share_imported_world_without_recreation
        Case {
            id: 3,
            files: &[
                ("/virtual/data.garns", r#"world App {public module Data {} public create Data as data} export create App as application"#),
                ("/virtual/main.garns", r#"import "data.garns" as p select {application} build mainBuild {world application language python} deployment mainDeployment {world application}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // AnalysisTests.test_default_kind_empty_consumer_and_unbound_targets_are_errors
        Case {
            id: 4,
            files: &[
                ("/virtual/main.garns", r#"module mainBuild {}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_ANALYZE_TARGET_KIND"],
        },
        Case {
            id: 5,
            files: &[
                ("/virtual/main.garns", r#"build mainBuild {}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_ANALYZE_NO_WORLD"],
        },
        Case {
            id: 6,
            files: &[
                ("/virtual/main.garns", r#"build mainBuild[type T] {}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_ANALYZE_UNBOUND"],
        },
        Case {
            id: 7,
            files: &[
                ("/virtual/main.garns", r#"deployment mainDeployment[type T] {}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_ANALYZE_UNBOUND"],
        },
        Case {
            id: 8,
            files: &[
                ("/virtual/main.garns", r#"world App {} build mainBuild {world App}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_WORLD_INCOMPLETE"],
        },
        // AnalysisTests.test_discovery_is_local_and_does_not_use_unselected_imported_defaults
        Case {
            id: 9,
            files: &[
                ("/virtual/other.garns", r#"export build mainBuild {}"#),
                ("/virtual/main.garns", r#"import "other.garns" as other"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_ANALYZE_NO_TARGET"],
        },
        // AnalysisTests.test_each_consumer_can_be_analyzed_independently
        Case {
            id: 10,
            files: &[
                ("/virtual/main.garns", r#"world App {} create App as app build mainBuild {world app}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        Case {
            id: 11,
            files: &[
                ("/virtual/main.garns", r#"world App {} create App as app deployment mainDeployment {world app}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // AnalysisTests.test_entry_files_choose_different_concrete_profiles_from_same_templates
        Case {
            id: 12,
            files: &[
                ("/virtual/profiles.garns", SOURCE_1),
                ("/virtual/main.garns", r#"import "profiles.garns" as profiles select {TextBuild as mainBuild, TextDeployment as mainDeployment}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 13,
            files: &[
                ("/virtual/profiles.garns", SOURCE_1),
                ("/virtual/main.garns", r#"import "profiles.garns" as profiles select {IntegerBuild as mainBuild, IntegerDeployment as mainDeployment}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // AnalysisTests.test_explicitly_imported_target_alias_is_discoverable
        Case {
            id: 14,
            files: &[
                ("/virtual/other.garns", r#"world App {} create App as app export build Api {world app}"#),
                ("/virtual/main.garns", r#"import "other.garns" as other select {Api as mainBuild}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // AnalysisTests.test_invalid_owned_or_shared_component_is_checked
        Case {
            id: 15,
            files: &[
                ("/virtual/main.garns", r#"module Bad {public record Row {id:Missing}} world App {create Bad as data} create App as app build mainBuild {world app}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_NAME"],
        },
        Case {
            id: 16,
            files: &[
                ("/virtual/main.garns", r#"module Bad {public record Row {id:Missing}} create Bad as data world App {public shared inherit data} create App as app build mainBuild {world app}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_NAME"],
        },
        // AnalysisTests.test_same_parameter_keeps_independent_consumer_worlds_distinct
        Case {
            id: 17,
            files: &[
                ("/virtual/main.garns", r#"world App[type T] {} build Api[type T] {create App[T] as app world app} deployment Storage[type T] {create App[T] as app world app} create Api[Text] as mainBuild create Storage[Text] as mainDeployment"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // AnalysisTests.test_templated_consumers_forward_concrete_type_into_world_and_records
        Case {
            id: 18,
            files: &[
                ("/virtual/main.garns", r#"// Each consumer creates its own world; matching arguments do not merge identities.
module Data[type Id] {
    public record Row { id: Id }
    public resource Rows of Row { identity(id) supplied }
    public source Input of Row { key(id) }
    public query readRows() { select { Rows } }
    public query readInput() { select { Input } }
}

world Application[type Id] {
    public create Data[Id] as data
}

build ApplicationBuild[type Id] {
    create Application[Id] as application
    world application
    language python
}

deployment ApplicationDeployment[type Id] {
    create Application[Id] as application
    world application
}

create ApplicationBuild[Text] as mainBuild
create ApplicationDeployment[Text] as mainDeployment
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        Case {
            id: 19,
            files: &[
                ("/virtual/main.garns", r#"// Each consumer creates its own world; matching arguments do not merge identities.
module Data[type Id] {
    public record Row { id: Id }
    public resource Rows of Row { identity(id) supplied }
    public source Input of Row { key(id) }
    public query readRows() { select { Rows } }
    public query readInput() { select { Input } }
}

world Application[type Id] {
    public create Data[Id] as data
}

build ApplicationBuild[type Id] {
    create Application[Id] as application
    world application
    language python
}

deployment ApplicationDeployment[type Id] {
    create Application[Id] as application
    world application
}

create ApplicationBuild[Text] as mainBuild
create ApplicationDeployment[Integer] as mainDeployment
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
        // AnalysisTests.test_unused_open_or_invalid_definition_does_not_block_selected_target
        Case {
            id: 20,
            files: &[
                ("/virtual/main.garns", r#"module Unused[component C] {public type Item=C.Future} module Invalid {type Value=Missing} world App {} create App as app build mainBuild {world app module Latent[component C] {type Item=C.Future}}"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: true },
            codes: &[],
        },
    ]
}
