{
    &[
        // SyntaxMigrationTests.test_new_forms_preserve_selected_identity_and_visibility
        Case {
            id: 1351,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record Row {id:Text} public resource Rows of Row {identity(id) supplied}} module Reader[public component D:Data.Surface] {public shared inherit D as data public alias D.Rows as Visible} world Root {public create Data as database public create Reader[database] as reads} export create Root as application build Code {world application} deployment Hosting {world application}"#),
            ],
            route: Open,
            codes: &[],
        },
        // SyntaxMigrationTests.test_operation_result_block_is_retained
        Case {
            id: 1352,
            files: &[
                ("/virtual/test.garns", r#"module M {public operation Echo(value:Text) {returns {value}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SyntaxMigrationTests.test_source_and_view_aliases_remain_read_only
        Case {
            id: 1353,
            files: &[
                ("/virtual/test.garns", r#"world Root {public record Row {id:Text} public source S of Row {key(id)} public view V of Row {key(id) select {from S as row show id=row.id}} operation Change() {effects {remove S}}} create Root as application"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 1354,
            files: &[
                ("/virtual/test.garns", r#"world Root {public record Row {id:Text} public source S of Row {key(id)} public view V of Row {key(id) select {from S as row show id=row.id}} alias S as Chosen operation Change() {effects {remove Chosen}}} create Root as application"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 1355,
            files: &[
                ("/virtual/test.garns", r#"world Root {public record Row {id:Text} public source S of Row {key(id)} public view V of Row {key(id) select {from S as row show id=row.id}} alias S as First alias First as Chosen operation Change() {effects {remove Chosen}}} create Root as application"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 1356,
            files: &[
                ("/virtual/test.garns", r#"world Root {public record Row {id:Text} public source S of Row {key(id)} public view V of Row {key(id) select {from S as row show id=row.id}} operation Change() {effects {remove V}}} create Root as application"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 1357,
            files: &[
                ("/virtual/test.garns", r#"world Root {public record Row {id:Text} public source S of Row {key(id)} public view V of Row {key(id) select {from S as row show id=row.id}} alias V as Chosen operation Change() {effects {remove Chosen}}} create Root as application"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 1358,
            files: &[
                ("/virtual/test.garns", r#"world Root {public record Row {id:Text} public source S of Row {key(id)} public view V of Row {key(id) select {from S as row show id=row.id}} alias V as First alias First as Chosen operation Change() {effects {remove Chosen}}} create Root as application"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        // SyntaxMigrationTests.test_uncreated_world_is_not_a_consumer_root
        Case {
            id: 1359,
            files: &[
                ("/virtual/test.garns", r#"world Root {} build Code {world Root}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_INCOMPLETE"],
        },
        Case {
            id: 1360,
            files: &[
                ("/virtual/test.garns", r#"world Root {} deployment Hosting {world Root}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_INCOMPLETE"],
        },
    ]
}
