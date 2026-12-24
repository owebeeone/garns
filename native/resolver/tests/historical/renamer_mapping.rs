{
    const SOURCE_1: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#;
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#;
    const SOURCE_3: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public alias left as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#;
    const SOURCE_4: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as renamed
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#;
    const SOURCE_5: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment Base {
    create App as application
    world application
    store main = backend("postgresql", "18")
} deployment mainDeployment extends Base {import "names.garns" as Mapping select {Names}}
"#;
    const SOURCE_6: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping
}
"#;
    const SOURCE_7: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Other of Row { identity(id) supplied } public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#;
    const SOURCE_8: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment Configuration {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
create Configuration as mainDeployment"#;
    const SOURCE_9: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("sqlite", "test")
    import "names.garns" as Mapping select {Names}
}
"#;
    const SOURCE_10: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("mongodb", "test")
    import "names.garns" as Mapping select {Names}
}
"#;
    const SOURCE_11: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("sqlite", "3.46")
    import "names.garns" as Mapping select {Names}
}
"#;
    &[
        // RenamerMappingTests.test_accepted_complete_mapping_preserves_names_and_anchors
        Case {
            id: 1163,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1164,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // RenamerMappingTests.test_aliases_do_not_allocate_duplicate_objects
        Case {
            id: 1165,
            files: &[
                ("/virtual/main.garns", SOURCE_3),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1166,
            files: &[
                ("/virtual/main.garns", SOURCE_3),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1167,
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
        model "sha256:8b8bd44d94fdfec017c75b23298b899a786bc896ac2ce860935dc4ca9d535322"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1168,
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
        model "sha256:8b8bd44d94fdfec017c75b23298b899a786bc896ac2ce860935dc4ca9d535322"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_DUPLICATE"],
        },
        // RenamerMappingTests.test_backend_owned_properties_and_names_are_validated
        Case {
            id: 1169,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1170,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "field.column_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "field.column_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_PROPERTY", "E_RENAMER_PROPERTY"],
        },
        Case {
            id: 1171,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_PROPERTY"],
        },
        Case {
            id: 1172,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state accepted
    target mainDeployment
    lowerer "garns.postgresql" mapping version 1
    backend sqlite
    namespace "public"
    proposal "names.proposed.garns"
    baseline {
        mode bootstrap
        accepted none
        applied none
        physical none
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_BACKEND"],
        },
        Case {
            id: 1173,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state accepted
    target Other
    lowerer "garns.postgresql" mapping version 1
    backend postgresql
    namespace "public"
    proposal "names.proposed.garns"
    baseline {
        mode bootstrap
        accepted none
        applied none
        physical none
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_BACKEND"],
        },
        Case {
            id: 1174,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state accepted
    target mainDeployment
    lowerer "garns.postgresql" mapping version 2
    backend postgresql
    namespace "public"
    proposal "names.proposed.garns"
    baseline {
        mode bootstrap
        accepted none
        applied none
        physical none
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_FORMAT"],
        },
        Case {
            id: 1175,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state accepted
    target mainDeployment
    lowerer "garns.postgresql" mapping version 1
    backend postgresql
    namespace "public"
    proposal "names.proposed.garns"
    baseline {
        mode continuation
        accepted none
        applied none
        physical none
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_BASELINE"],
        },
        // RenamerMappingTests.test_bad_selected_graph_prevents_proposal_writes
        Case {
            id: 1176,
            files: &[
                ("/virtual/main.garns", r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world missing
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_NAME"],
        },
        // RenamerMappingTests.test_broken_paths_retained_beside_new_unmapped_paths
        Case {
            id: 1177,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1178,
            files: &[
                ("/virtual/main.garns", SOURCE_4),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE", "E_RENAMER_PATH", "E_RENAMER_PATH", "E_RENAMER_PATH"],
        },
        // RenamerMappingTests.test_broken_table_name_is_reserved_while_proposing_a_replacement
        Case {
            id: 1179,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1180,
            files: &[
                ("/virtual/main.garns", SOURCE_4),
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_renamed_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE", "E_RENAMER_PATH", "E_RENAMER_PATH", "E_RENAMER_PATH"],
        },
        // RenamerMappingTests.test_column_collision_scoped_to_relation_but_table_collision_is_global
        Case {
            id: 1181,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1182,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1183,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_COLLISION"],
        },
        // RenamerMappingTests.test_concrete_deployment_can_inherit_world_and_store_configuration
        Case {
            id: 1184,
            files: &[
                ("/virtual/main.garns", SOURCE_5),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1185,
            files: &[
                ("/virtual/main.garns", SOURCE_5),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1186,
            files: &[
                ("/virtual/main.garns", SOURCE_5),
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
        model "sha256:8e314e970ed2d2c73912cac83ea2a4707f214e806dffa4c184da7897648a0822"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // RenamerMappingTests.test_existing_unmapped_entries_receive_suggestions_for_missing_values
        Case {
            id: 1187,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1188,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state proposed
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state unmapped
        object none
        property "relation.table_name" = none
    }
    rename mainDeployment.application.left.Rows.id {
        state unmapped
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state unmapped
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state unmapped
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state unmapped
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state unmapped
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_PROPOSED", "E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_generated_identity_binding_is_specific_to_its_source_target
        Case {
            id: 1189,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1190,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_hidden_inherited_storage_is_diagnosed_instead_of_crashing_or_omitted
        Case {
            id: 1191,
            files: &[
                ("/virtual/main.garns", r#"
module Base[type Id] {record R {id:Id} private resource Hidden of R {identity(id) supplied}} module Data[type Id] inherits Base[Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_INHERITANCE_NAME"],
        },
        // RenamerMappingTests.test_identical_arguments_do_not_merge_separate_creations
        Case {
            id: 1192,
            files: &[
                ("/virtual/main.garns", r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Text] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_initial_proposal_output_is_explicit_and_never_overwrites_input
        Case {
            id: 1193,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1194,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_OUTPUT"],
        },
        // RenamerMappingTests.test_invalid_output_filename_is_a_positioned_diagnostic
        Case {
            id: 1195,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "bad\u0000name" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_OUTPUT"],
        },
        // RenamerMappingTests.test_mapping_introspection_does_not_satisfy_usage_coverage
        Case {
            id: 1196,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1197,
            files: &[
                ("/virtual/main.garns", SOURCE_6),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // RenamerMappingTests.test_minimal_proposer_discovers_concrete_relations_and_fields
        Case {
            id: 1198,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_namespace_only_import_never_produces_output
        Case {
            id: 1199,
            files: &[
                ("/virtual/main.garns", SOURCE_6),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // RenamerMappingTests.test_new_fields_require_mappings_in_each_selected_instance
        Case {
            id: 1200,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1201,
            files: &[
                ("/virtual/main.garns", r#"
module Data[type Id] {
    public record Row { id: Id value: Text added: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_only_selected_specializations_contribute_storage
        Case {
            id: 1202,
            files: &[
                ("/virtual/main.garns", r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
specialize module Data[Integer] {public record R {id:Integer} public resource Numbers of R {identity(id) supplied}} specialize module Data[Boolean] {public record R {id:Boolean} public resource Never of R {identity(id) supplied}} world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_only_unselected_template_definitions_are_ignored
        Case {
            id: 1203,
            files: &[
                ("/virtual/main.garns", r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
module Unused[type T] {resource Ghost of T { identity(id) supplied }} world App {
    public create Data[Text] as left
    public create Data[Integer] as right
}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_proposed_map_is_not_accepted_implicitly
        Case {
            id: 1204,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1205,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state proposed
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state unmapped
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state unmapped
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state unmapped
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state unmapped
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state unmapped
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state unmapped
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_PROPOSED", "E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_resource_owned_fields_and_synthetic_keys_are_included
        Case {
            id: 1206,
            files: &[
                ("/virtual/main.garns", r#"world App {public resource Rows {identity Text}} deployment mainDeployment {create App as application world application store main=backend("postgresql","18") import "names.garns" as Mapping select {Names}}"#),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_same_record_used_by_two_relations_keeps_field_ownership
        Case {
            id: 1207,
            files: &[
                ("/virtual/main.garns", SOURCE_7),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1208,
            files: &[
                ("/virtual/main.garns", SOURCE_7),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1209,
            files: &[
                ("/virtual/main.garns", SOURCE_7),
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
        model "sha256:6f19140a4c210efa4dd9f66b0e119033d46cfa3ac390a73ef83c4cbc51386af0"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Other {
        state resolved
        object "relation:4d45fbf26117a2f6351fdb7317bda88be6e9639dd59de1ae8b778cd1944141c9"
        property "relation.table_name" = "application_left_other"
    }
    rename mainDeployment.application.left.Other.id {
        state resolved
        object "field:754df8b31bf7b31732303977769ee37bccf14414767cfa1a2b88faa9891a7c67"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Other.value {
        state resolved
        object "field:0ddf67d643794fc966f7cb974c7360c7dfa8ede8c162fc4faae2b4de66a8bd78"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Other {
        state resolved
        object "relation:cce59dc00fa0210b67077a0b0b7ab52676e3969e565f46895edeb5bf320bb23c"
        property "relation.table_name" = "application_right_other"
    }
    rename mainDeployment.application.right.Other.id {
        state resolved
        object "field:af9b4ee8be0b0c7947ecd11dab9c0456016fa87209587222ba4649aa42b60f64"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Other.value {
        state resolved
        object "field:666d0723a879a6d2a3dc8942844fb49c8bdc76e3b01378720d2453c920ca9626"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // RenamerMappingTests.test_selected_concrete_deployment_creation_uses_its_entry_name
        Case {
            id: 1210,
            files: &[
                ("/virtual/main.garns", SOURCE_8),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1211,
            files: &[
                ("/virtual/main.garns", SOURCE_8),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1212,
            files: &[
                ("/virtual/main.garns", SOURCE_8),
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
        model "sha256:9f2df7ea80ca86edd22e557ca61187aedc6ee579d27bab784bbb8fca172c5502"
        binding "naming:sha256:513be42a5e5470a1f8386fb122892d44894effe85571371b7b0b187477f4fdaf"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:e7dc13317ab9a094c32fa183b75ac8f75c792dd0d71a237d02f7e93c708d116d"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:5a4de7d366db8ec6d81c86f4dec3d14c78c059bc72001ef9be17ee7f384aa6ab"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:e44f090169f49858052f6d090c54b54b5f6d622c486d0371e830ce80a03d0e81"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:0f4b0abbf1030a2cb03ca1454b042e3e155ff22bcb3e4b3501cb7b90b258a5d9"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:74060485dc35339ce883872305cbc47205bcde314b313034f1f4edad006c117c"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:d8f5a581e2bfafb8ee6f06960130aeb3cefe2b4a209220b81ee4be84b2012c21"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        // RenamerMappingTests.test_separate_template_instances_keep_distinct_relations_and_fields
        Case {
            id: 1213,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1214,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1215,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_IDENTITY"],
        },
        // RenamerMappingTests.test_sqlite_and_mongo_use_separate_contracts
        Case {
            id: 1216,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1217,
            files: &[
                ("/virtual/main.garns", SOURCE_9),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1218,
            files: &[
                ("/virtual/main.garns", SOURCE_9),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_BACKEND"],
        },
        Case {
            id: 1219,
            files: &[
                ("/virtual/main.garns", SOURCE_10),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1220,
            files: &[
                ("/virtual/main.garns", SOURCE_10),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_BACKEND"],
        },
        // RenamerMappingTests.test_sqlite_case_collisions_follow_backend_rules
        Case {
            id: 1221,
            files: &[
                ("/virtual/main.garns", SOURCE_11),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1222,
            files: &[
                ("/virtual/main.garns", SOURCE_11),
                ("/virtual/names.garns", r#"export renamer Names {
    format "garns.renamer" version 1
    state accepted
    target mainDeployment
    lowerer "garns.sqlite" mapping version 1
    backend sqlite
    namespace "main"
    proposal "names.proposed.garns"
    baseline {
        mode bootstrap
        accepted none
        applied none
        physical none
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:81102ea75fc1bd4b4d93e32087333c848bb48069de8aa0f6f75908bcf69ecc2b"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:d8d90736c332b98ac8692e94e7e65bc105a6f9e7a6326fe732ca4da10d4e55ea"
        property "relation.table_name" = "Company"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:2b181ea4c7b9670d1c72f91605833764e3aa8aed350223d2681b6192758aee25"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:8402df12eb3a629ea26fe148afeb3294558582e86ef487bc7d3f8aec6faabc46"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:be41ca01d438891a454f31bbdce388ca6db75bb1a060363e60aaf65f21d48daf"
        property "relation.table_name" = "company"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:8e3023e505ae231e07e0c11d36b36c3bd352d93c98dc66ee74bc16b6e32dc79a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:94f7f423ac94e95d64f19368ded9739560187fb54d4c73d4fd7a0b1091773d7b"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_COLLISION"],
        },
        // RenamerMappingTests.test_unknown_properties_on_broken_paths_are_not_silently_carried_forward
        Case {
            id: 1223,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1224,
            files: &[
                ("/virtual/main.garns", SOURCE_4),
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
        model "sha256:1f496364ed7fa803f28aaaef489ca17201df8d77706124e7619b3ecd0cc8f3a3"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.left.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "arbitrary.property" = "application_left_rows"
    }
    rename mainDeployment.application.left.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.left.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
    rename mainDeployment.application.right.Rows {
        state resolved
        object "relation:38eabb67e3814826a6df41880f5dcd5be08ac39c466fd1979a994d2a29bc3991"
        property "arbitrary.property" = "application_right_rows"
    }
    rename mainDeployment.application.right.Rows.id {
        state resolved
        object "field:422bd94c10483e3d92404da5a71fdfdc4ad6bc5f7fe52b192c2f9e8e86f0dff4"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.right.Rows.value {
        state resolved
        object "field:0692516c3c1ebad34b65d7e76cc6e377970a25f4487777b6146d5cfb8f8c08c7"
        property "field.column_name" = "value"
    }
}
"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE", "E_RENAMER_PROPERTY", "E_RENAMER_PATH", "E_RENAMER_PATH", "E_RENAMER_PATH", "E_RENAMER_PROPERTY"],
        },
        // RenamerMappingTests.test_writer_rejects_hardlinks_and_destination_conflicts
        Case {
            id: 1225,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        // RenamerMappingTests.test_writer_rejects_symlink_destination
        Case {
            id: 1226,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
    ]
}
