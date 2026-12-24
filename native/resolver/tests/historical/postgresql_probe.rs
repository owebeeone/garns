{
    const SOURCE_1: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as left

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
        model "sha256:4e1df2bcc21cc500d3f67a4392a2c1e4db5601618097e411a1332726059bfde4"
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
}
"#;
    const SOURCE_3: &str = r#"
module Data[type Id] {
    public record Row { id: Id value: Text }
    public resource Rows of Row { identity(id) supplied }
}
world App {
    public create Data[Text] as renamed

}
deployment mainDeployment {
    create App as application
    world application
    store main = backend("postgresql", "18")
    import "names.garns" as Mapping select {Names}
}
"#;
    const SOURCE_4: &str = r#"export renamer Names {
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
        model "sha256:4e1df2bcc21cc500d3f67a4392a2c1e4db5601618097e411a1332726059bfde4"
        binding "naming:sha256:a84bd213de058e667f9befb024139874db03a53a5bae1c0449352b533a5b2f4f"
    }
    rename mainDeployment.application.renamed.Rows {
        state resolved
        object "relation:151f62be60dd62e072269eddd757fc019064712158892c6d88be388b6803b868"
        property "relation.table_name" = "application_left_rows"
    }
    rename mainDeployment.application.renamed.Rows.id {
        state resolved
        object "field:1d1d2e427cfc8ece51382ca4cf93eb932a5e61d9b3406ba116fc2a3428167b0a"
        property "field.column_name" = "id"
    }
    rename mainDeployment.application.renamed.Rows.value {
        state resolved
        object "field:ee3c619b57b057186de43d4891690d0d72578b550f334d967bd77f7e582353f7"
        property "field.column_name" = "value"
    }
}
"#;
    &[
        // ProbeTests.test_renamer_round_trip_and_explicit_path_reconciliation
        Case {
            id: 1066,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", r#"export renamer Names { proposal "names.proposed.garns" }"#),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE"],
        },
        Case {
            id: 1067,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1068,
            files: &[
                ("/virtual/main.garns", SOURCE_1),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1069,
            files: &[
                ("/virtual/main.garns", SOURCE_3),
                ("/virtual/names.garns", SOURCE_2),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &["E_RENAMER_INCOMPLETE", "E_RENAMER_PATH", "E_RENAMER_PATH", "E_RENAMER_PATH"],
        },
        Case {
            id: 1070,
            files: &[
                ("/virtual/main.garns", SOURCE_3),
                ("/virtual/names.garns", SOURCE_4),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
        Case {
            id: 1071,
            files: &[
                ("/virtual/main.garns", SOURCE_3),
                ("/virtual/names.garns", SOURCE_4),
            ],
            route: Analyze { entry: "/virtual/main.garns", covered: false },
            codes: &[],
        },
    ]
}
