{
    const SOURCE_1: &str = r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public query read() {select {V}}}"#;
    &[
        // ReportHarnessTests.test_deliberate_edit_to_a_promoted_order_free_field_is_a_difference
        Case {
            id: 1234,
            files: &[
                ("/virtual/test.garns", SOURCE_1),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1235,
            files: &[
                ("/virtual/test.garns", SOURCE_1),
            ],
            route: Complete,
            codes: &[],
        },
        // ReportHarnessTests.test_obligation_order_and_count_are_compared
        Case {
            id: 1236,
            files: &[
                ("/virtual/test.garns", r#"world App {}
create App as app
build mainBuild {
world app
public type Zeta[module P]=P.Zeta
public type Alpha[module P]=P.Alpha
}
"#),
            ],
            route: Open,
            codes: &[],
        },
    ]
}
