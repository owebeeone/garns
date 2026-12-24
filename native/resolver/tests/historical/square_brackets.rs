{
    &[
        // SquareBracketTests.test_catalogue_keys_survive_single_and_chained_aliases
        Case {
            id: 1319,
            files: &[
                ("/virtual/brackets.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied catalogue by_id {domain(id); value row; membership all; cardinality partial_function}} public alias C=R.by_id; public alias D=C; public predicate P()=R.by_id["x"].id == "x"} export create A as a"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1320,
            files: &[
                ("/virtual/brackets.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied catalogue by_id {domain(id); value row; membership all; cardinality partial_function}} public alias C=R.by_id; public alias D=C; public predicate P()=C["x"].id == "x"} export create A as a"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1321,
            files: &[
                ("/virtual/brackets.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied catalogue by_id {domain(id); value row; membership all; cardinality partial_function}} public alias C=R.by_id; public alias D=C; public predicate P()=D["x"].id == "x"} export create A as a"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SquareBracketTests.test_comparison_actuals_do_not_need_angle_parentheses
        Case {
            id: 1322,
            files: &[
                ("/virtual/brackets.garns", r#"module F[value B:Boolean] {} export create F[3 > 2 and 1 < 4] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SquareBracketTests.test_identity_shadowing_and_builtin_identity_application
        Case {
            id: 1323,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public predicate p(identity:list[Integer]) = identity[0]>0} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1324,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public predicate p(identity:list[Integer]) = supports(identity[0]+1)} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1325,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public record Row {id:Text} public resource Rows of Row {identity(id) supplied} public record Link {target:identity[Rows]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1326,
            files: &[
                ("/virtual/brackets.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} create Data as identity module Uses {public type Ref=identity[identity.R]}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SquareBracketTests.test_local_value_shadowing_selects_indexing
        Case {
            id: 1327,
            files: &[
                ("/virtual/brackets.garns", r#"module F[type T] {} module M {public predicate p(F:list[Integer]) = F[0]>0} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SquareBracketTests.test_optional_unions_and_both_optional_spellings
        Case {
            id: 1328,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public type U=optional[Text] | optional[Integer] public record R {a:U b:optional Text c:optional[Text | Integer]}} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SquareBracketTests.test_runtime_indexing_and_template_application
        Case {
            id: 1329,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public predicate p(xs:list[Integer]) = xs[0] > 0} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1330,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public predicate p(xs:list[Integer]) = [1,2][0] > 0} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1331,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public predicate p(xs:list[Integer]) = supports(xs[0]+1)} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1332,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public predicate p(xs:list[Integer]) = supports(xs[1/0])} export create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1333,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public predicate p(xs:list[Integer]) = xs["bad"] > 0} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_INDEX_TYPE"],
        },
        Case {
            id: 1334,
            files: &[
                ("/virtual/brackets.garns", r#"module M {public predicate p(xs:list[Integer]) = xs[0,1] > 0} export create M as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
    ]
}
