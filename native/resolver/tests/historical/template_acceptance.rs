{
    &[
        // TemplateAcceptanceTests.test_contextual_empty_patterns_order_full_before_partial_in_both_routes
        Case {
            id: 1372,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize[type U] module F[U,[]] {} specialize module F[Integer,[]] {} export create F[Integer,[]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1373,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize module F[Integer,[]] {} specialize[type U] module F[U,[]] {} export create F[Integer,[]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1374,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize[type U] module F[U,([])] {} specialize module F[Integer,([])] {} export create F[Integer,([])] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1375,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize module F[Integer,([])] {} specialize[type U] module F[U,([])] {} export create F[Integer,([])] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1376,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[list[T]]] {} specialize[type U] module F[U,[[],[]]] {} specialize module F[Integer,[[],[]]] {} export create F[Integer,[[],[]]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1377,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[list[T]]] {} specialize module F[Integer,[[],[]]] {} specialize[type U] module F[U,[[],[]]] {} export create F[Integer,[[],[]]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1378,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[list[T]]] {} specialize[type U] module F[U,([([]),([])])] {} specialize module F[Integer,([([]),([])])] {} export create F[Integer,([([]),([])])] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1379,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[list[T]]] {} specialize module F[Integer,([([]),([])])] {} specialize[type U] module F[U,([([]),([])])] {} export create F[Integer,([([]),([])])] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1380,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize[type U] module F[U,[]] {} specialize module F[Text,[]] {} export create F[Text,[]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1381,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize module F[Text,[]] {} specialize[type U] module F[U,[]] {} export create F[Text,[]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1382,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize[type U] module F[U,([])] {} specialize module F[Text,([])] {} export create F[Text,([])] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1383,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize module F[Text,([])] {} specialize[type U] module F[U,([])] {} export create F[Text,([])] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1384,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[list[T]]] {} specialize[type U] module F[U,[[],[]]] {} specialize module F[Text,[[],[]]] {} export create F[Text,[[],[]]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1385,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[list[T]]] {} specialize module F[Text,[[],[]]] {} specialize[type U] module F[U,[[],[]]] {} export create F[Text,[[],[]]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1386,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[list[T]]] {} specialize[type U] module F[U,([([]),([])])] {} specialize module F[Text,([([]),([])])] {} export create F[Text,([([]),([])])] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1387,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[list[T]]] {} specialize module F[Text,([([]),([])])] {} specialize[type U] module F[U,([([]),([])])] {} export create F[Text,([([]),([])])] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        // TemplateAcceptanceTests.test_every_family_selects_primary_full_and_partial_through_shared_owners
        Case {
            id: 1388,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[type T] {public type Marker=T} specialize module F[Text] {public type Marker=Integer} specialize[type T] module F[list[T]] {public type Marker=Integer} export create F[Integer] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1389,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[type T] {public type Marker=T} specialize module F[Text] {public type Marker=Integer} specialize[type T] module F[list[T]] {public type Marker=Integer} export create F[Text] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1390,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[type T] {public type Marker=T} specialize module F[Text] {public type Marker=Integer} specialize[type T] module F[list[T]] {public type Marker=Integer} export create F[list[Integer]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1391,
            files: &[
                ("/virtual/constant-arguments.garns", r#"world F[type T] {public type Marker=T} specialize world F[Text] {public type Marker=Integer} specialize[type T] world F[list[T]] {public type Marker=Integer} export create F[Integer] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1392,
            files: &[
                ("/virtual/constant-arguments.garns", r#"world F[type T] {public type Marker=T} specialize world F[Text] {public type Marker=Integer} specialize[type T] world F[list[T]] {public type Marker=Integer} export create F[Text] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1393,
            files: &[
                ("/virtual/constant-arguments.garns", r#"world F[type T] {public type Marker=T} specialize world F[Text] {public type Marker=Integer} specialize[type T] world F[list[T]] {public type Marker=Integer} export create F[list[Integer]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1394,
            files: &[
                ("/virtual/constant-arguments.garns", r#"build F[type T] {public type Marker=T} specialize build F[Text] {public type Marker=Integer} specialize[type T] build F[list[T]] {public type Marker=Integer} export create F[Integer] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1395,
            files: &[
                ("/virtual/constant-arguments.garns", r#"build F[type T] {public type Marker=T} specialize build F[Text] {public type Marker=Integer} specialize[type T] build F[list[T]] {public type Marker=Integer} export create F[Text] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1396,
            files: &[
                ("/virtual/constant-arguments.garns", r#"build F[type T] {public type Marker=T} specialize build F[Text] {public type Marker=Integer} specialize[type T] build F[list[T]] {public type Marker=Integer} export create F[list[Integer]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1397,
            files: &[
                ("/virtual/constant-arguments.garns", r#"deployment F[type T] {public type Marker=T} specialize deployment F[Text] {public type Marker=Integer} specialize[type T] deployment F[list[T]] {public type Marker=Integer} export create F[Integer] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1398,
            files: &[
                ("/virtual/constant-arguments.garns", r#"deployment F[type T] {public type Marker=T} specialize deployment F[Text] {public type Marker=Integer} specialize[type T] deployment F[list[T]] {public type Marker=Integer} export create F[Text] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1399,
            files: &[
                ("/virtual/constant-arguments.garns", r#"deployment F[type T] {public type Marker=T} specialize deployment F[Text] {public type Marker=Integer} specialize[type T] deployment F[list[T]] {public type Marker=Integer} export create F[list[Integer]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1400,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public type F[type T] =T; specialize type F[Text] =Integer; specialize[type T] type F[list[T]] =Integer; public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1401,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public type F[type T] =T; specialize type F[Text] =Integer; specialize[type T] type F[list[T]] =Integer; public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1402,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public type F[type T] =T; specialize type F[Text] =Integer; specialize[type T] type F[list[T]] =Integer; public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1403,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public intent F[type T] :T specialize intent F[Text] :Integer specialize[type T] intent F[list[T]] :Integer public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1404,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public intent F[type T] :T specialize intent F[Text] :Integer specialize[type T] intent F[list[T]] :Integer public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1405,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public intent F[type T] :T specialize intent F[Text] :Integer specialize[type T] intent F[list[T]] :Integer public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1406,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public record F[type T] {item:T} specialize record F[Text] {item:Integer} specialize[type T] record F[list[T]] {item:Integer} public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1407,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public record F[type T] {item:T} specialize record F[Text] {item:Integer} specialize[type T] record F[list[T]] {item:Integer} public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1408,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public record F[type T] {item:T} specialize record F[Text] {item:Integer} specialize[type T] record F[list[T]] {item:Integer} public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1409,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public trait F[type T] {item:T} specialize trait F[Text] {item:Integer} specialize[type T] trait F[list[T]] {item:Integer} public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1410,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public trait F[type T] {item:T} specialize trait F[Text] {item:Integer} specialize[type T] trait F[list[T]] {item:Integer} public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1411,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public trait F[type T] {item:T} specialize trait F[Text] {item:Integer} specialize[type T] trait F[list[T]] {item:Integer} public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1412,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public value F[type T] =T; specialize value F[Text] =Integer; specialize[type T] value F[list[T]] =Integer; public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1413,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public value F[type T] =T; specialize value F[Text] =Integer; specialize[type T] value F[list[T]] =Integer; public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1414,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public value F[type T] =T; specialize value F[Text] =Integer; specialize[type T] value F[list[T]] =Integer; public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1415,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public recipe read F[type T] {} specialize recipe read F[Text] {} specialize[type T] recipe read F[list[T]] {} public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1416,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public recipe read F[type T] {} specialize recipe read F[Text] {} specialize[type T] recipe read F[list[T]] {} public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1417,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public recipe read F[type T] {} specialize recipe read F[Text] {} specialize[type T] recipe read F[list[T]] {} public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1418,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public recipe mutate F[type T] {} specialize recipe mutate F[Text] {} specialize[type T] recipe mutate F[list[T]] {} public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1419,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public recipe mutate F[type T] {} specialize recipe mutate F[Text] {} specialize[type T] recipe mutate F[list[T]] {} public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1420,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public recipe mutate F[type T] {} specialize recipe mutate F[Text] {} specialize[type T] recipe mutate F[list[T]] {} public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1421,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public profile F[type T] {} specialize profile F[Text] {} specialize[type T] profile F[list[T]] {} public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1422,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public profile F[type T] {} specialize profile F[Text] {} specialize[type T] profile F[list[T]] {} public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1423,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public profile F[type T] {} specialize profile F[Text] {} specialize[type T] profile F[list[T]] {} public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1424,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias F[type T] =T; specialize alias F[Text] =Integer; specialize[type T] alias F[list[T]] =Integer; public alias Chosen=F[Integer];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1425,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias F[type T] =T; specialize alias F[Text] =Integer; specialize[type T] alias F[list[T]] =Integer; public alias Chosen=F[Text];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1426,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M {public alias F[type T] =T; specialize alias F[Text] =Integer; specialize[type T] alias F[list[T]] =Integer; public alias Chosen=F[list[Integer]];} export create M as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        // TemplateAcceptanceTests.test_exact_value_specializations_use_evaluated_identity_and_formal_context
        Case {
            id: 1427,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[value V:Text] {public type Marker=Text} specialize module F["\u00e9"] {public type Marker=Integer} export create F["e"+"\u0301"] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1428,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[value V:list[Integer]] {public type Marker=Text} specialize module F[[1,2]] {public type Marker=Integer} export create F[[1,1+1]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1429,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[value V:list[Integer]] {public type Marker=Text} specialize module F[[1,2]] {public type Marker=Integer} export create F[[2,1]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1430,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[value V:list[Integer]] {public type Marker=Text} specialize module F[[]] {public type Marker=Integer} export create F[[]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1431,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[type T,value V:list[T]] {public type Marker=Text} specialize[type U] module F[U,[]] {public type Marker=Integer} export create F[Integer,[]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1432,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[type T,value V:list[T]] {public type Marker=Text} specialize[type U] module F[U,[]] {public type Marker=Integer} export create F[Text,[]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1433,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[type T,value V:list[T]] {public type Marker=Text} specialize[type U] module F[U,[]] {public type Marker=Integer} export create F[Integer,[1]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        // TemplateAcceptanceTests.test_fixed_alias_patterns_receive_the_same_value_type_checks_as_literals
        Case {
            id: 1434,
            files: &[
                ("/virtual/alias-pattern.garns", r#"alias Bad="x"; module F[value V:Integer] {} specialize module F[Bad] {} export create F[1] as selected"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1435,
            files: &[
                ("/virtual/alias-pattern.garns", r#"alias Bad="x"; specialize module F[Bad] {} module F[value V:Integer] {} export create F[1] as selected"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1436,
            files: &[
                ("/virtual/alias-pattern.garns", r#"alias Bad=["x"]; module F[value V:list[Integer]] {} specialize module F[Bad] {} export create F[[1]] as selected"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1437,
            files: &[
                ("/virtual/alias-pattern.garns", r#"alias Bad=["x"]; specialize module F[Bad] {} module F[value V:list[Integer]] {} export create F[[1]] as selected"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1438,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[value V:Integer] {} specialize module F[One] {} export create F[1] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1439,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[value V:Integer]; specialize[value N:Integer] module F[N] {} export create F[1] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1440,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias TextValue="x"; module F[type T,value V:T] {} specialize[type U] module F[U,TextValue] {} export create F[Integer,1] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        // TemplateAcceptanceTests.test_large_literal_and_computed_integer_values_bind_exactly_in_both_routes
        Case {
            id: 1441,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[value V:Integer] {} export create M[99999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1442,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module M[value V:Integer] {} export create M[9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999*9999999999] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        // TemplateAcceptanceTests.test_literal_lists_do_not_erase_nominal_element_types
        Case {
            id: 1443,
            files: &[
                ("/virtual/nominal-list.garns", r#"module Types {public intent Limit:Integer requires $>=0} module F[type T,value V:list[T]] {} specialize[type U] module F[U,[]] {} export create F[Types.Limit,[]] as selected"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // TemplateAcceptanceTests.test_non_deduced_value_patterns_are_ordered_by_evaluated_identity
        Case {
            id: 1444,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[value A:Integer,value B:Integer] {} specialize[value N:Integer] module F[N,N+1] {} specialize module F[1,2] {} export create F[1,1+1] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1445,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[value A:Integer,value B:Integer] {} specialize module F[1,2] {} specialize[value N:Integer] module F[N,N+1] {} export create F[1,1+1] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1446,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[type T,value V:list[list[T]]] {} specialize[type U] module F[U,[[],[1]]] {} specialize module F[Integer,[[],[1]]] {} export create F[Integer,[[],[1]]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1447,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[type T,value V:list[list[T]]] {} specialize module F[Integer,[[],[1]]] {} specialize[type U] module F[U,[[],[1]]] {} export create F[Integer,[[],[1]]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1448,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[type T,value V:list[T]] {} specialize[type U] module F[U,[One]] {} specialize module F[Integer,[1]] {} export create F[Integer,[1]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1449,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[type T,value V:list[T]] {} specialize module F[Integer,[1]] {} specialize[type U] module F[U,[One]] {} export create F[Integer,[1]] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1450,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[type T,value V:T] {} specialize[type U] module F[U,"a"+"b"] {} specialize module F[Text,"ab"] {} export create F[Text,"a"+"b"] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1451,
            files: &[
                ("/virtual/constant-arguments.garns", r#"alias One=1; module F[type T,value V:T] {} specialize module F[Text,"ab"] {} specialize[type U] module F[U,"a"+"b"] {} export create F[Text,"a"+"b"] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        // TemplateAcceptanceTests.test_pattern_type_context_distinguishes_substitution_from_bad_definitions
        Case {
            id: 1452,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module F[type T,value V:T] {} specialize[type U] module F[U,"x"] {} export create F[Integer,1] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1453,
            files: &[
                ("/virtual/pattern-context-errors.garns", r#"module F[type T,value V:T] {} specialize module F[Text,1] {} export create F[Integer,1] as selected"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        Case {
            id: 1454,
            files: &[
                ("/virtual/pattern-context-errors.garns", r#"module F[value V:Integer] {} specialize[type U] module F[U] {} export create F[1] as selected"#),
            ],
            route: Reject,
            codes: &["E_SPECIALIZATION_KIND"],
        },
        Case {
            id: 1455,
            files: &[
                ("/virtual/pattern-context-errors.garns", r#"module F[type T,value V:T] {} specialize[type U] module F[U,1+"x"] {} export create F[Integer,1] as selected"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // TemplateAcceptanceTests.test_public_documentation_examples_parse_and_resolve_together
        Case {
            id: 1456,
            files: &[
                ("/virtual/constant-arguments.garns", r#"module Storage[type T] {
    public record Row {item:T}
}
specialize module Storage[Text] {
    public record Row {item:Text length:Integer}
}
specialize[type T] module Storage[list[T]] {
    public record Row {item:T}
}
create Storage[list[Integer]] as integers

module Types {
    public type Item[type T] = T
    specialize type Item[Text] = Integer
    specialize[type T] type Item[list[T]] = T

    public intent Bounded[value N:Integer]:Integer requires $ >= N
    public record Box[type T] {item:T}
    specialize record Box[Text] {item:Text length:Integer}
}

module Named[value Label:Text,value Count:Integer,
             value Indices:list[Integer] =[],value Enabled:Boolean=true] {}
create Named["crm"+"_sales",1+2*3,[1,2]] as sales

module ConceptFlags {public alias enabled=false;}
concept HasEnabled[module M] = supports(M.enabled)

module GuardedCount[module M,value N:Integer]
    requires all evaluate(N >= 0)
    requires evaluate(HasEnabled[M]) and evaluate(N > 0)
{}
specialize module GuardedCount[ConceptFlags,0] {}
create GuardedCount[ConceptFlags,0] as guardedEmpty

concept AdmitsType[type T=Integer] = evaluate(true)
specialize concept AdmitsType[Text] = evaluate(false)
specialize[type U] concept AdmitsType[list[U]] = evaluate(AdmitsType[U])
alias AdmitsAlias[type T] = AdmitsType[T];
module ConceptConsumer[type T] requires evaluate(AdmitsAlias[T]) {}
create ConceptConsumer[list[Integer]] as guardedTypes

alias Items[type T] = list[T];
specialize alias Items[Text] = Text;
specialize[type T] alias Items[list[T]] = T;

alias NamedStorage = Storage[Integer];
create NamedStorage as selected
alias Existing = selected;

module prefix {}
module Tag[public value Name:Text,public module Position=prefix] {}
module Accounts {}
create Accounts as personal target_scope Tag["crm"]

module Name[public value Name:Text] {}
module AccountStore[value TableName:Text] {
    public record Row {Id:Integer}
    public resource Accounts of Row target_name Name[TableName] {identity(Id) supplied}
}
"#),
            ],
            route: Open,
            codes: &[],
        },
    ]
}
