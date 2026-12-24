{
    &[
        // BackendTests.test_garns_fixture_schemas_are_concrete_and_admit_their_explicit_probes
        Case {
            id: 21,
            files: &[
                ("/virtual/foreign-key.garns", r#"module Data {
    public record Parent { id: Text }
    public resource Parents of Parent { identity(id) supplied }
    public record Child {
        id: Text
        identity parent: Parents { deletion restrict }
    }
    public resource Children of Child { identity(id) supplied }
    query parents() { select { Parents } }
    query children() { select { Children } }
}
world Application { public create Data as data }
create Application as application
build mainBuild { world application }
deployment mainDeployment { world application }
"#),
            ],
            route: Analyze { entry: "/virtual/foreign-key.garns", covered: true },
            codes: &[],
        },
        Case {
            id: 22,
            files: &[
                ("/virtual/atomic-writes.garns", r#"module Data {
    public record Row { id: Text }
    public resource LeftRows of Row { identity(id) supplied }
    public resource RightRows of Row { identity(id) supplied }
    operation writeBoth() {
        effects {
            new LeftRows { id="left" }
            new RightRows { id="right" }
        }
    }
}
world Application { public create Data as data }
create Application as application
build mainBuild { world application }
deployment mainDeployment { world application }
"#),
            ],
            route: Analyze { entry: "/virtual/atomic-writes.garns", covered: true },
            codes: &[],
        },
        Case {
            id: 23,
            files: &[
                ("/virtual/derived-scalar.garns", r#"module Data {
    public record Row {
        id: Text
        value: Integer
        derived doubled: Integer = value + value
    }
    public resource Rows of Row { identity(id) supplied }
    query rows() { select { Rows } }
}
world Application { public create Data as data }
create Application as application
build mainBuild { world application }
deployment mainDeployment { world application }
"#),
            ],
            route: Analyze { entry: "/virtual/derived-scalar.garns", covered: true },
            codes: &[],
        },
    ]
}
