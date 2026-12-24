{
    &[
        // ConceptsAnalysisTests.test_unused_generic_pending_requirements_do_not_block_selected_world
        Case {
            id: 667,
            files: &[
                ("/virtual/selected-template-definitions.garns", r#"module Host {public type Positive[value N:Integer] requires evaluate(N>0) =Integer requires $>=N public recipe read Run[value N:Integer] requires evaluate(N>0) {} public concept C[value N:Integer] = evaluate(N>0) public alias Alias[value N:Integer] = C[N];} world App {public create Host as h} create App as app build mainBuild {world app}"#),
            ],
            route: Open,
            codes: &[],
        },
    ]
}
