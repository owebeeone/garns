{
    &[
        // RepresentationTests.test_bounded_intent_and_unknown_domain
        Case {
            id: 1237,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -100; maximum 100} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Small=D.Physical}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1238,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -100; maximum 100} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Instant=D.Physical}}"#),
            ],
            route: Reject,
            codes: &["E_REPRESENTATION_RANGE"],
        },
        Case {
            id: 1239,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for Text=D.Physical}}"#),
            ],
            route: Reject,
            codes: &["E_UNPROVEN_DOMAIN"],
        },
        // RepresentationTests.test_distinct_numeric_chains_are_not_capped
        Case {
            id: 1240,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public type A0 = Instant public type A1 = A0 public type A2 = A1 public type A3 = A2 public type A4 = A3 public type A5 = A4 public type A6 = A5 public type A7 = A6 public type A8 = A7 public type A9 = A8 public type A10 = A9 public type A11 = A10 public type A12 = A11 public type A13 = A12 public type A14 = A13 public type A15 = A14 public type A16 = A15 public type A17 = A16 public type A18 = A17 public type A19 = A18 public type A20 = A19 public type A21 = A20 public type A22 = A21 public type A23 = A22 public type A24 = A23 public type A25 = A24 public type A26 = A25 public type A27 = A26 public type A28 = A27 public type A29 = A28 public type A30 = A29 public type A31 = A30 public type A32 = A31 public type A33 = A32 public type A34 = A33 public type A35 = A34 public type A36 = A35 public type A37 = A36 public type A38 = A37 public type A39 = A38 public type A40 = A39} representation_catalogue Catalogue {backend storage {default representation for D.A32=D.Physical}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1241,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public type A0 = Instant public type A1 = A0 public type A2 = A1 public type A3 = A2 public type A4 = A3 public type A5 = A4 public type A6 = A5 public type A7 = A6 public type A8 = A7 public type A9 = A8 public type A10 = A9 public type A11 = A10 public type A12 = A11 public type A13 = A12 public type A14 = A13 public type A15 = A14 public type A16 = A15 public type A17 = A16 public type A18 = A17 public type A19 = A18 public type A20 = A19 public type A21 = A20 public type A22 = A21 public type A23 = A22 public type A24 = A23 public type A25 = A24 public type A26 = A25 public type A27 = A26 public type A28 = A27 public type A29 = A28 public type A30 = A29 public type A31 = A30 public type A32 = A31 public type A33 = A32 public type A34 = A33 public type A35 = A34 public type A36 = A35 public type A37 = A36 public type A38 = A37 public type A39 = A38 public type A40 = A39} representation_catalogue Catalogue {backend storage {default representation for D.A33=D.Physical}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1242,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public type A0 = Instant public type A1 = A0 public type A2 = A1 public type A3 = A2 public type A4 = A3 public type A5 = A4 public type A6 = A5 public type A7 = A6 public type A8 = A7 public type A9 = A8 public type A10 = A9 public type A11 = A10 public type A12 = A11 public type A13 = A12 public type A14 = A13 public type A15 = A14 public type A16 = A15 public type A17 = A16 public type A18 = A17 public type A19 = A18 public type A20 = A19 public type A21 = A20 public type A22 = A21 public type A23 = A22 public type A24 = A23 public type A25 = A24 public type A26 = A25 public type A27 = A26 public type A28 = A27 public type A29 = A28 public type A30 = A29 public type A31 = A30 public type A32 = A31 public type A33 = A32 public type A34 = A33 public type A35 = A34 public type A36 = A35 public type A37 = A36 public type A38 = A37 public type A39 = A38 public type A40 = A39} representation_catalogue Catalogue {backend storage {default representation for D.A40=D.Physical}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1243,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} } module C[value N:Integer]; specialize module C[0] {public type T = D.Instant} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} representation_catalogue Catalogue {backend storage {default representation for C[32].T=D.Physical}}"#),
            ],
            route: Open,
            codes: &[],
        },
        // RepresentationTests.test_distinct_numeric_chains_are_not_capped • 92.5
        Case {
            id: 1244,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} } module C[value N:Integer]; specialize module C[0] {public type T = D.Instant} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} representation_catalogue Catalogue {backend storage {default representation for C[33].T=D.Physical}}"#),
            ],
            route: Reviewed { pending: 1, strict_exit: 3 },
            codes: &[],
        },
        // RepresentationTests.test_domain_follows_instances_not_declarations
        Case {
            id: 1245,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} } module C[value N:Integer]; specialize module C[0] {public type T = D.Instant} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} representation_catalogue Catalogue {backend storage {default representation for C[2].T=D.Physical}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1246,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} } module C[value N:Integer]; specialize module C[0] {public type T = D.Instant} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} representation_catalogue Catalogue {backend storage {default representation for C[5].T=D.Physical}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1247,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} } module C[value N:Integer]; specialize module C[0] {public type T = D.Instant} specialize[value N:Integer] module C[N] {public type T = C[N-1].T} representation_catalogue Catalogue {backend storage {default representation for C[30].T=D.Physical}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1248,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} } module C[value N:Integer]; specialize module C[0] {public type T = D.Instant} specialize[value N:Integer] module C[N] {public type T = C[N].T} representation_catalogue Catalogue {backend storage {default representation for C[2].T=D.Physical}}"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        // RepresentationTests.test_exact_carrier_and_proof_boundary
        Case {
            id: 1249,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Instant=D.Physical}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // RepresentationTests.test_fractional_predicate_boundary_is_rounded_on_logical_grid
        Case {
            id: 1250,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum 1; maximum 1000} public predicate Bounded(value:Instant)=value > 0.5 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Small=D.Physical}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1251,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum 2; maximum 1000} public predicate Bounded(value:Instant)=value > 0.5 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Small=D.Physical}}"#),
            ],
            route: Reject,
            codes: &["E_REPRESENTATION_RANGE"],
        },
        // RepresentationTests.test_overlay_and_copy_field_resolution
        Case {
            id: 1252,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Instant=D.Physical}}module M {public record Shape {id:Text} public resource R of Shape {identity(id) supplied}} create M as app world Root {public shared inherit app} create Root as W deployment P {world W store main=backend("storage", "test") authority main for app.R on main {represent primitive D.Instant using D.Physical} replica Copy of app.R on main {source main; fields id}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1253,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Instant=D.Physical}}module M {public record Shape {id:Text} public resource R of Shape {identity(id) supplied}} create M as app world Root {public shared inherit app} create Root as W deployment P {world W store main=backend("storage", "test") authority main for app.R replica Copy of app.R on main {source main; fields missing}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // RepresentationTests.test_range_precision_and_epoch_rejected
        Case {
            id: 1254,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -999; maximum 1000} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Instant=D.Physical}}"#),
            ],
            route: Reject,
            codes: &["E_REPRESENTATION_RANGE"],
        },
        Case {
            id: 1255,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit millisecond; precision exact; minimum -1000; maximum 1000} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Instant=D.Physical}}"#),
            ],
            route: Reject,
            codes: &["E_REPRESENTATION_PRECISION"],
        },
        Case {
            id: 1256,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch other; unit microsecond; precision exact; minimum -1000; maximum 1000} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires Bounded } representation_catalogue C {backend storage {default representation for D.Instant=D.Physical}}"#),
            ],
            route: Reject,
            codes: &["E_REPRESENTATION_EPOCH"],
        },
        // RepresentationTests.test_specialized_support_backend_tag
        Case {
            id: 1257,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -100; maximum 100} public record Tag {backend_name:Text default "storage"}} module F[type T]; specialize module F[D.Instant] {public type Logical=D.Instant public type Carrier=D.Instant public type Backend=D.Tag} create F[D.Instant] as chosen representation_catalogue C {backend storage {default representation for D.Instant=chosen}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1258,
            files: &[
                ("/virtual/test.garns", r#"module D {public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -100; maximum 100} public record Tag {backend_name:Text default "storage"}} module F[type T]; specialize module F[D.Instant] {public type Logical=D.Instant public type Carrier=D.Instant public type Backend=D.Tag} create F[D.Instant] as chosen representation_catalogue C {backend wrong {default representation for D.Instant=chosen}}"#),
            ],
            route: Reject,
            codes: &["E_REPRESENTATION_BACKEND"],
        },
        // RepresentationTests.test_validation_input_bounds_numeric_domain
        Case {
            id: 1259,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -100; maximum 100} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires $ >= -100 and $ <= 100 } representation_catalogue C {backend storage {default representation for D.Small=D.Physical}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1260,
            files: &[
                ("/virtual/test.garns", r#"module D { public primitive Instant {epoch unix; unit microsecond; precision exact; minimum -1000; maximum 1000} public primitive Physical {epoch unix; unit microsecond; precision exact; minimum -99; maximum 100} public predicate Bounded(value:Instant)=value >= -100 and value <= 100 public intent Small:Instant requires $ >= -100 and $ <= 100 } representation_catalogue C {backend storage {default representation for D.Small=D.Physical}}"#),
            ],
            route: Reject,
            codes: &["E_REPRESENTATION_RANGE"],
        },
    ]
}
