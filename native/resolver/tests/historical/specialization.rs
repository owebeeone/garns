{
    &[
        // SpecializationTests.test_ambiguity_and_explicit_full_disambiguation
        Case {
            id: 1261,
            files: &[
                ("/virtual/test.garns", r#"module Tags {public record PG{}} module F[type T,type B]; specialize[type V] module F[V,Tags.PG] {} specialize[type B] module F[Text,B] {} create F[Text,Tags.PG] as bad"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_AMBIGUOUS"],
        },
        Case {
            id: 1262,
            files: &[
                ("/virtual/test.garns", r#"module Tags {public record PG{}} module F[type T,type B]; specialize[type V] module F[V,Tags.PG] {} specialize[type B] module F[Text,B] {} specialize module F[Text,Tags.PG] {} create F[Text,Tags.PG] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SpecializationTests.test_bad_patterns_and_duplicate_alpha_equivalent
        Case {
            id: 1263,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize[type Unused] module F[Text] {}"#),
            ],
            route: Reject,
            codes: &["E_UNBOUND_SPECIALIZATION_PARAMETER"],
        },
        Case {
            id: 1264,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize module F[Text,Integer] {}"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_ARITY"],
        },
        Case {
            id: 1265,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize[target X] module F[X] {}"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_KIND"],
        },
        Case {
            id: 1266,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize[type X] module F[list[X]] {} specialize[type Y] module F[list[Y]] {}"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_SPECIALIZATION"],
        },
        // SpecializationTests.test_constraints_defaults_and_order_independence
        Case {
            id: 1267,
            files: &[
                ("/virtual/test.garns", r#"module F[type T=Text]; specialize module F[Text] {} create F as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1268,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize[type V:Integer] module F[list[V]] {} create F[list[Text]] as wrong"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION"],
        },
        Case {
            id: 1269,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize[type V:Integer] module F[list[V]] {} create F[list[Integer]] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1270,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize[type V] module F[list[V]] {} specialize module F[list[Text]] {} create F[list[Text]] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1271,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize module F[list[Text]] {} specialize[type V] module F[list[V]] {} create F[list[Text]] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1272,
            files: &[
                ("/virtual/test.garns", r#"module F[type T:Integer] {} module C[module Maker[type V]] {} create C[F] as wrong"#),
            ],
            route: Reject,
            codes: &["E_FAMILY_SIGNATURE"],
        },
        // SpecializationTests.test_declaration_only_no_match
        Case {
            id: 1273,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize module F[Text] {} create F[Integer] as wrong"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION"],
        },
        Case {
            id: 1274,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize module F[Text] {} create F[Text] as ok"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SpecializationTests.test_declared_field_type_follows_instances
        Case {
            id: 1275,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type Row = Integer public record Holder {item:Integer}} specialize[value N:Integer] module C[N] {public type Row = C[N-1].Row public record Holder {item:C[N-1].Row}} module S {public record Shape {item:Integer}} module Need[type V:S.Shape] {} create Need[C[3].Holder] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1276,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type Row = Integer public record Holder {item:Integer}} specialize[value N:Integer] module C[N] {public type Row = C[N-1].Row public record Holder {item:C[N-1].Row}} module S {public record Shape {item:Integer}} module Need[type V:S.Shape] {} create Need[C[6].Holder] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1277,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type Row = Integer public record Holder {item:Integer}} specialize[value N:Integer] module C[N] {public type Row = C[N-1].Row public record Holder {item:C[N-1].Row}} module S {public record Shape {item:Integer}} module Need[type V:S.Shape] {} create Need[C[31].Holder] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1278,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type Row = Text public record Holder {item:Text}} specialize[value N:Integer] module C[N] {public type Row = C[N-1].Row public record Holder {item:C[N-1].Row}} module S {public record Shape {item:Integer}} module Need[type V:S.Shape] {} create Need[C[3].Holder] as k"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // SpecializationTests.test_declared_type_cycles_are_reported
        Case {
            id: 1279,
            files: &[
                ("/virtual/test.garns", r#"module A {type X=Y type Y=X record Row {id:X}} create A as root"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        Case {
            id: 1280,
            files: &[
                ("/virtual/test.garns", r#"module A {type X=X} create A as root"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        Case {
            id: 1281,
            files: &[
                ("/virtual/test.garns", r#"module A {type T[type U]=T[U]}"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        Case {
            id: 1282,
            files: &[
                ("/virtual/test.garns", r#"module A {type X=Y type Y=Integer record Row {id:X}} create A as root"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1283,
            files: &[
                ("/virtual/test.garns", r#"module A {type T[type U]=T[list[U]]}"#),
            ],
            route: Open,
            codes: &[],
        },
        // SpecializationTests.test_declared_type_recursion_follows_instances_not_declarations
        Case {
            id: 1284,
            files: &[
                ("/virtual/test.garns", r#"module C[type T]; specialize module C[Integer] {public type R = Integer} specialize module C[Text] {public type R = Text} specialize[type U] module C[list[U]] {public type R = C[U].R} module Need[type V:Integer] {} create Need[C[Integer].R] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1285,
            files: &[
                ("/virtual/test.garns", r#"module C[type T]; specialize module C[Integer] {public type R = Integer} specialize module C[Text] {public type R = Text} specialize[type U] module C[list[U]] {public type R = C[U].R} module Need[type V:Integer] {} create Need[C[list[Integer]].R] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1286,
            files: &[
                ("/virtual/test.garns", r#"module C[type T]; specialize module C[Integer] {public type R = Integer} specialize module C[Text] {public type R = Text} specialize[type U] module C[list[U]] {public type R = C[U].R} module Need[type V:Integer] {} create Need[C[list[list[Integer]]].R] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1287,
            files: &[
                ("/virtual/test.garns", r#"module C[type T]; specialize module C[Integer] {public type R = Integer} specialize module C[Text] {public type R = Text} specialize[type U] module C[list[U]] {public type R = C[U].R} module Need[type V:Integer] {} create Need[C[list[list[list[list[Integer]]]]].R] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1288,
            files: &[
                ("/virtual/test.garns", r#"module C[type T]; specialize module C[Integer] {public type R = Integer} specialize module C[Text] {public type R = Text} specialize[type U] module C[list[U]] {public type R = C[U].R} module Need[type V:Integer] {} create Need[C[list[list[list[Text]]]].R] as k"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 1289,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type T = Integer} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} module Need[type V:Integer] {} create Need[C[2].T] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1290,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type T = Integer} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} module Need[type V:Integer] {} create Need[C[5].T] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1291,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type T = Integer} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} module Need[type V:Integer] {} create Need[C[30].T] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1292,
            files: &[
                ("/virtual/test.garns", r#"module M {public type A = B public type B = A} module Need[type V:Integer] {} create Need[M.A] as k"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        // SpecializationTests.test_distinct_declared_type_chains_are_not_capped
        Case {
            id: 1293,
            files: &[
                ("/virtual/test.garns", r#"module M {public type A0 = Integer public type A1 = A0 public type A2 = A1 public type A3 = A2 public type A4 = A3 public type A5 = A4 public type A6 = A5 public type A7 = A6 public type A8 = A7 public type A9 = A8 public type A10 = A9 public type A11 = A10 public type A12 = A11 public type A13 = A12 public type A14 = A13 public type A15 = A14 public type A16 = A15 public type A17 = A16 public type A18 = A17 public type A19 = A18 public type A20 = A19 public type A21 = A20 public type A22 = A21 public type A23 = A22 public type A24 = A23 public type A25 = A24 public type A26 = A25 public type A27 = A26 public type A28 = A27 public type A29 = A28 public type A30 = A29 public type A31 = A30 public type A32 = A31 public type A33 = A32 public type A34 = A33 public type A35 = A34 public type A36 = A35 public type A37 = A36 public type A38 = A37 public type A39 = A38 public type A40 = A39} module Need[type V:Integer] {} create Need[M.A32] as k"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1294,
            files: &[
                ("/virtual/test.garns", r#"module M {public type A0 = Integer public type A1 = A0 public type A2 = A1 public type A3 = A2 public type A4 = A3 public type A5 = A4 public type A6 = A5 public type A7 = A6 public type A8 = A7 public type A9 = A8 public type A10 = A9 public type A11 = A10 public type A12 = A11 public type A13 = A12 public type A14 = A13 public type A15 = A14 public type A16 = A15 public type A17 = A16 public type A18 = A17 public type A19 = A18 public type A20 = A19 public type A21 = A20 public type A22 = A21 public type A23 = A22 public type A24 = A23 public type A25 = A24 public type A26 = A25 public type A27 = A26 public type A28 = A27 public type A29 = A28 public type A30 = A29 public type A31 = A30 public type A32 = A31 public type A33 = A32 public type A34 = A33 public type A35 = A34 public type A36 = A35 public type A37 = A36 public type A38 = A37 public type A39 = A38 public type A40 = A39} module Need[type V:Integer] {} create Need[M.A33] as k"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1295,
            files: &[
                ("/virtual/test.garns", r#"module M {public type A0 = Integer public type A1 = A0 public type A2 = A1 public type A3 = A2 public type A4 = A3 public type A5 = A4 public type A6 = A5 public type A7 = A6 public type A8 = A7 public type A9 = A8 public type A10 = A9 public type A11 = A10 public type A12 = A11 public type A13 = A12 public type A14 = A13 public type A15 = A14 public type A16 = A15 public type A17 = A16 public type A18 = A17 public type A19 = A18 public type A20 = A19 public type A21 = A20 public type A22 = A21 public type A23 = A22 public type A24 = A23 public type A25 = A24 public type A26 = A25 public type A27 = A26 public type A28 = A27 public type A29 = A28 public type A30 = A29 public type A31 = A30 public type A32 = A31 public type A33 = A32 public type A34 = A33 public type A35 = A34 public type A36 = A35 public type A37 = A36 public type A38 = A37 public type A39 = A38 public type A40 = A39} module Need[type V:Integer] {} create Need[M.A40] as k"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1296,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type T = Integer} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} module Need[type V:Integer] {} create Need[C[32].T] as k"#),
            ],
            route: Open,
            codes: &[],
        },
        // SpecializationTests.test_distinct_declared_type_chains_are_not_capped • 100.1
        Case {
            id: 1297,
            files: &[
                ("/virtual/test.garns", r#"module C[value N:Integer]; specialize module C[0] {public type T = Integer} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} module Need[type V:Integer] {} create Need[C[33].T] as k"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 3 },
            codes: &[],
        },
        // SpecializationTests.test_family_accepts_instantiates_and_forwards
        Case {
            id: 1298,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {public type Value=T} module Consumer[module Maker[type V]] {create Maker[Text] as chosen} module Forward[module Family[type X]] {create Consumer[Family] as used} create Forward[F] as result"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1299,
            files: &[
                ("/virtual/test.garns", r#"module C[module Family[type X,type Y]] {}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SpecializationTests.test_family_result_can_be_a_dependent_base
        Case {
            id: 1300,
            files: &[
                ("/virtual/test.garns", r#"module Surface[type T] {public type Item=T} module F[type T] inherits Surface[T] {} module C[module Maker[type V]:Surface[V].Surface,type Selected] inherits Maker[Selected] {} create C[F,Text] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SpecializationTests.test_family_wrong_kind_arity_and_no_lifting
        Case {
            id: 1301,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} create F[Text] as concrete module C[module Maker[type V]] {} create C[concrete] as wrong"#),
            ],
            route: Reject,
            codes: &["E_FAMILY_ARGUMENT_KIND"],
        },
        Case {
            id: 1302,
            files: &[
                ("/virtual/test.garns", r#"module F[type T,type U] {} module C[module Maker[type V]] {} create C[F] as wrong"#),
            ],
            route: Reject,
            codes: &["E_FAMILY_SIGNATURE"],
        },
        Case {
            id: 1303,
            files: &[
                ("/virtual/test.garns", r#"module F[target T] {} module C[module Maker[type V]] {} create C[F] as wrong"#),
            ],
            route: Reject,
            codes: &["E_FAMILY_SIGNATURE"],
        },
        Case {
            id: 1304,
            files: &[
                ("/virtual/test.garns", r#"module C[module Maker[type V]] {public type Wrong=V}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // SpecializationTests.test_full_partial_and_primary
        Case {
            id: 1305,
            files: &[
                ("/virtual/test.garns", r#"module Tags {public record PG{} public record Mongo{}} module F[type T,type B] {public type Result=Boolean} specialize[type V] module F[V,Tags.PG] {public type Result=V} specialize module F[Text,Tags.PG] {public type Result=Integer} create F[Text,Tags.PG] as exact create F[Integer,Tags.PG] as partial create F[Text,Tags.Mongo] as primary"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SpecializationTests.test_imported_alias_retains_family_identity
        Case {
            id: 1306,
            files: &[
                ("/virtual/a.garns", r#"export module F[type T]; specialize module F[Text] {public type R=Text}"#),
                ("/virtual/b.garns", r#"import "a.garns" as p select {export F as Renamed}"#),
                ("/virtual/c.garns", r#"import "b.garns" as q select {Renamed} create Renamed[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1307,
            files: &[
                ("/virtual/a.garns", r#"export module F[type T];"#),
                ("/virtual/b.garns", r#"import "a.garns" as p specialize module p.F[Text] {}"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_OWNER"],
        },
        // SpecializationTests.test_nested_and_repeated_patterns
        Case {
            id: 1308,
            files: &[
                ("/virtual/test.garns", r#"module F[type A,type B]; specialize[type T] module F[list[T],T] {public type Result=T} create F[list[Text],Text] as a"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1309,
            files: &[
                ("/virtual/test.garns", r#"module F[type A,type B]; specialize[type T] module F[list[T],T] {public type Result=T} create F[list[Text],Integer] as bad"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION"],
        },
        // SpecializationTests.test_qualified_owner_arguments_are_part_of_pattern
        Case {
            id: 1310,
            files: &[
                ("/virtual/test.garns", r#"module Box[type T] {public record Item {value:T}} module F[type T]; specialize module F[Box[Text].Item] {} create F[Box[Integer].Item] as bad"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION"],
        },
        Case {
            id: 1311,
            files: &[
                ("/virtual/test.garns", r#"module Box[type T] {public record Item {value:T}} module F[type T]; specialize[type V] module F[Box[V].Item] {} create F[Box[Integer].Item] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        // SpecializationTests.test_selected_result_surface_after_substitution
        Case {
            id: 1312,
            files: &[
                ("/virtual/test.garns", r#"module Surface[type V] {public record Row {value:V}} module F[type T]; specialize module F[Text] inherits Surface[Text] {} specialize module F[Integer] inherits Surface[Text] {} module C[module Maker[type V]:Surface[V].Surface,type Value] {create Maker[Value] as selected} create C[F,Text] as good"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1313,
            files: &[
                ("/virtual/test.garns", r#"module Surface[type V] {public record Row {value:V}} module F[type T]; specialize module F[Text] inherits Surface[Text] {} specialize module F[Integer] inherits Surface[Text] {} module C[module Maker[type V]:Surface[V].Surface,type Value] {create Maker[Value] as selected} create C[F,Integer] as bad"#),
            ],
            route: Reject,
            codes: &["E_FAMILY_RESULT_SURFACE"],
        },
        // SpecializationTests.test_specialization_private_and_instance_identity
        Case {
            id: 1314,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize module F[Text] {private type Secret=Text public record S {id:Text} public resource R of S {identity(id) supplied}} create F[Text] as one create F[Text] as two module Leak {public type Wrong=one.Secret}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        Case {
            id: 1315,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize module F[Text] {private type Secret=Text public record S {id:Text} public resource R of S {identity(id) supplied}} create F[Text] as one create F[Text] as two module Need[target R:one.R] {} create Need[two.R] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // SpecializationTests.test_unselected_body_checks_and_instantiation_traces
        Case {
            id: 1316,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize module F[Text] inherits Missing {}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 1317,
            files: &[
                ("/virtual/test.garns", r#"module Base {public final policy Allow():true} module F[type T]; specialize module F[Text] inherits Base {public override policy Allow():false}"#),
            ],
            route: Reject,
            codes: &["E_OVERRIDE_FORBIDDEN"],
        },
        Case {
            id: 1318,
            files: &[
                ("/virtual/test.garns", r#"module F[type T]; specialize module F[Text] {public type Broken=Missing} create F[Text] as first create F[Text] as second"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
    ]
}
