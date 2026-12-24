{
    &[
        // CandidateConceptBoundaryTests.test_needed_complete_callable_signature_stays_hard_before_call_mismatch
        Case {
            id: 740,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public predicate check(x:Integer,y:Unknown)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.check("x",1)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 741,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public predicate check(x:Integer,y:Unknown)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.check(y=1,x="x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 742,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public predicate check(x:Integer,y:Unknown)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.check(wrong=1,x="x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 743,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public predicate check(x:Integer,y:Unknown)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.check()) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 744,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {public predicate check(x:Integer,y:Unknown)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.check("x",1,2)) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 745,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {requires pure function check(x:Integer):Unknown} module F[module M] {} specialize[module M] module F[M] requires supports(M.check("x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 746,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {requires pure function check(x:Integer):Unknown} module F[module M] {} specialize[module M] module F[M] requires supports(M.check(wrong="x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 747,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module P {requires pure function check(x:Integer):Unknown} module F[module M] {} specialize[module M] module F[M] requires supports(M.check()) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // CandidateConceptBoundaryTests.test_receiver_evidence_does_not_soften_independent_signature_type
        Case {
            id: 748,
            files: &[
                ("/virtual/candidate-concepts-both.garns", r#"module Known {} module P {public predicate check(x:Known.Missing)=true} module F[module M] {} specialize[module M] module F[M] requires supports(M.check("x")) {} create F[P] as x"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // CandidateConceptBoundaryTests.test_valid_callable_signature_wrong_argument_still_falls_back
        Case {
            id: 749,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module P {public predicate check(x:Integer,y:Integer)=true} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.check("x",1)) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 750,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module P {public predicate check(x:Integer,y:Integer)=true} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.check(y=1,x="x")) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 751,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module P {requires pure function check(x:Integer):Boolean} module F[module M] {record Fallback {id:Integer}} specialize[module M] module F[M] requires supports(M.check("x")) {} create F[P] as x"#),
            ],
            route: Open,
            codes: &[],
        },
    ]
}
