{
    &[
        // ConceptsAcceptanceTests.test_boolean_default_forwarding_and_typed_empty_lists_in_both_routes
        Case {
            id: 442,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Sink[value B:Boolean,value Items:list[Boolean] = []] {} module Outer[value B:Boolean = true] {create Sink[B,[]] as inner} export create Outer[true] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 443,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Sink[value B:Boolean,value Items:list[Boolean] = []] {} module Outer[value B:Boolean = true] {create Sink[B,[]] as inner} export create Outer[false] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 444,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Sink[value B:Boolean = false,value Items:list[Boolean] = []] {} export create Sink as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 445,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Sink[value Items:list[Boolean]] {} export create Sink[[true,false]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 446,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Sink[value Items:list[Boolean]] {} export create Sink[[true,1]] as selected"#),
            ],
            route: Reject,
            codes: &["E_CONSTANT_OPERAND_TYPE"],
        },
        // ConceptsAcceptanceTests.test_direct_named_and_alias_concept_results_match
        Case {
            id: 447,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Yes {public type Key=Integer} module No {} concept HasKey[module M] = supports(M.Key) alias HasKeyAlias[module M] = HasKey[M]; module Consumer[module M] requires supports(M.Key) {} export create Consumer[Yes] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 448,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Yes {public type Key=Integer} module No {} concept HasKey[module M] = supports(M.Key) alias HasKeyAlias[module M] = HasKey[M]; module Consumer[module M] requires supports(M.Key) {} export create Consumer[No] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 449,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Yes {public type Key=Integer} module No {} concept HasKey[module M] = supports(M.Key) alias HasKeyAlias[module M] = HasKey[M]; module Consumer[module M] requires evaluate(HasKey[M]) {} export create Consumer[Yes] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 450,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Yes {public type Key=Integer} module No {} concept HasKey[module M] = supports(M.Key) alias HasKeyAlias[module M] = HasKey[M]; module Consumer[module M] requires evaluate(HasKey[M]) {} export create Consumer[No] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 451,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Yes {public type Key=Integer} module No {} concept HasKey[module M] = supports(M.Key) alias HasKeyAlias[module M] = HasKey[M]; module Consumer[module M] requires evaluate(HasKeyAlias[M]) {} export create Consumer[Yes] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 452,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module Yes {public type Key=Integer} module No {} concept HasKey[module M] = supports(M.Key) alias HasKeyAlias[module M] = HasKey[M]; module Consumer[module M] requires evaluate(HasKeyAlias[M]) {} export create Consumer[No] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptsAcceptanceTests.test_every_kind_different_same_pattern_guards_and_order_invariance
        Case {
            id: 453,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] module F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] module F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 454,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] module F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] module F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,-1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 455,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] module F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] module F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 456,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] module F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] module F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 457,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] module F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] module F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,-1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 458,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] module F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] module F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 459,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] world F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] world F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 460,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] world F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] world F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,-1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 461,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] world F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] world F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 462,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] world F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] world F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 463,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] world F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] world F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,-1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 464,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] world F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] world F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 465,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] build F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] build F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 466,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] build F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] build F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,-1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 467,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] build F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] build F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 468,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] build F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] build F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 469,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] build F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] build F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,-1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 470,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] build F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] build F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 471,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] deployment F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] deployment F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 472,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] deployment F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] deployment F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,-1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 473,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer]  {public type Marker=T} specialize[type U,value K:Integer] deployment F[U,K] requires evaluate(K > 0) {public type Marker=Integer} specialize[type V,value L:Integer] deployment F[V,L] requires evaluate(L < 0) {public type Marker=Integer} export create F[Integer,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 474,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] deployment F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] deployment F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 475,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] deployment F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] deployment F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,-1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 476,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer]  {public type Marker=T} specialize[type V,value L:Integer] deployment F[V,L] requires evaluate(L < 0) {public type Marker=Integer} specialize[type U,value K:Integer] deployment F[U,K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 477,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] type F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] type F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 478,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] type F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] type F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 479,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] type F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] type F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 480,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] type F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] type F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 481,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] type F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] type F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 482,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] type F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] type F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 483,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer]  :T specialize[type U,value K:Integer] intent F[U,K] requires evaluate(K > 0) :Integer specialize[type V,value L:Integer] intent F[V,L] requires evaluate(L < 0) :Integer public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 484,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer]  :T specialize[type U,value K:Integer] intent F[U,K] requires evaluate(K > 0) :Integer specialize[type V,value L:Integer] intent F[V,L] requires evaluate(L < 0) :Integer public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 485,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer]  :T specialize[type U,value K:Integer] intent F[U,K] requires evaluate(K > 0) :Integer specialize[type V,value L:Integer] intent F[V,L] requires evaluate(L < 0) :Integer public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 486,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer]  :T specialize[type V,value L:Integer] intent F[V,L] requires evaluate(L < 0) :Integer specialize[type U,value K:Integer] intent F[U,K] requires evaluate(K > 0) :Integer public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 487,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer]  :T specialize[type V,value L:Integer] intent F[V,L] requires evaluate(L < 0) :Integer specialize[type U,value K:Integer] intent F[U,K] requires evaluate(K > 0) :Integer public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 488,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer]  :T specialize[type V,value L:Integer] intent F[V,L] requires evaluate(L < 0) :Integer specialize[type U,value K:Integer] intent F[U,K] requires evaluate(K > 0) :Integer public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 489,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer]  {item:T} specialize[type U,value K:Integer] record F[U,K] requires evaluate(K > 0) {item:Integer} specialize[type V,value L:Integer] record F[V,L] requires evaluate(L < 0) {item:Integer} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 490,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer]  {item:T} specialize[type U,value K:Integer] record F[U,K] requires evaluate(K > 0) {item:Integer} specialize[type V,value L:Integer] record F[V,L] requires evaluate(L < 0) {item:Integer} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 491,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer]  {item:T} specialize[type U,value K:Integer] record F[U,K] requires evaluate(K > 0) {item:Integer} specialize[type V,value L:Integer] record F[V,L] requires evaluate(L < 0) {item:Integer} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 492,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer]  {item:T} specialize[type V,value L:Integer] record F[V,L] requires evaluate(L < 0) {item:Integer} specialize[type U,value K:Integer] record F[U,K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 493,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer]  {item:T} specialize[type V,value L:Integer] record F[V,L] requires evaluate(L < 0) {item:Integer} specialize[type U,value K:Integer] record F[U,K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 494,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer]  {item:T} specialize[type V,value L:Integer] record F[V,L] requires evaluate(L < 0) {item:Integer} specialize[type U,value K:Integer] record F[U,K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 495,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer]  {item:T} specialize[type U,value K:Integer] trait F[U,K] requires evaluate(K > 0) {item:Integer} specialize[type V,value L:Integer] trait F[V,L] requires evaluate(L < 0) {item:Integer} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 496,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer]  {item:T} specialize[type U,value K:Integer] trait F[U,K] requires evaluate(K > 0) {item:Integer} specialize[type V,value L:Integer] trait F[V,L] requires evaluate(L < 0) {item:Integer} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 497,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer]  {item:T} specialize[type U,value K:Integer] trait F[U,K] requires evaluate(K > 0) {item:Integer} specialize[type V,value L:Integer] trait F[V,L] requires evaluate(L < 0) {item:Integer} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 498,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer]  {item:T} specialize[type V,value L:Integer] trait F[V,L] requires evaluate(L < 0) {item:Integer} specialize[type U,value K:Integer] trait F[U,K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 499,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer]  {item:T} specialize[type V,value L:Integer] trait F[V,L] requires evaluate(L < 0) {item:Integer} specialize[type U,value K:Integer] trait F[U,K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 500,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer]  {item:T} specialize[type V,value L:Integer] trait F[V,L] requires evaluate(L < 0) {item:Integer} specialize[type U,value K:Integer] trait F[U,K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 501,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] value F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] value F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 502,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] value F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] value F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 503,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] value F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] value F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 504,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] value F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] value F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 505,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] value F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] value F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 506,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] value F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] value F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 507,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer]  {} specialize[type U,value K:Integer] recipe read F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] recipe read F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 508,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer]  {} specialize[type U,value K:Integer] recipe read F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] recipe read F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 509,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer]  {} specialize[type U,value K:Integer] recipe read F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] recipe read F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 510,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer]  {} specialize[type V,value L:Integer] recipe read F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] recipe read F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 511,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer]  {} specialize[type V,value L:Integer] recipe read F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] recipe read F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 512,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer]  {} specialize[type V,value L:Integer] recipe read F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] recipe read F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 513,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer]  {} specialize[type U,value K:Integer] recipe mutate F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] recipe mutate F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 514,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer]  {} specialize[type U,value K:Integer] recipe mutate F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] recipe mutate F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 515,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer]  {} specialize[type U,value K:Integer] recipe mutate F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] recipe mutate F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 516,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer]  {} specialize[type V,value L:Integer] recipe mutate F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] recipe mutate F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 517,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer]  {} specialize[type V,value L:Integer] recipe mutate F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] recipe mutate F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 518,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer]  {} specialize[type V,value L:Integer] recipe mutate F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] recipe mutate F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 519,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer]  {} specialize[type U,value K:Integer] profile F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] profile F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 520,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer]  {} specialize[type U,value K:Integer] profile F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] profile F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 521,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer]  {} specialize[type U,value K:Integer] profile F[U,K] requires evaluate(K > 0) {} specialize[type V,value L:Integer] profile F[V,L] requires evaluate(L < 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 522,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer]  {} specialize[type V,value L:Integer] profile F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] profile F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 523,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer]  {} specialize[type V,value L:Integer] profile F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] profile F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 524,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer]  {} specialize[type V,value L:Integer] profile F[V,L] requires evaluate(L < 0) {} specialize[type U,value K:Integer] profile F[U,K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 525,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] alias F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] alias F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 526,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] alias F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] alias F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 527,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer]  =T; specialize[type U,value K:Integer] alias F[U,K] requires evaluate(K > 0) =Integer; specialize[type V,value L:Integer] alias F[V,L] requires evaluate(L < 0) =Integer; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 528,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] alias F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] alias F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 529,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] alias F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] alias F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 530,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer]  =T; specialize[type V,value L:Integer] alias F[V,L] requires evaluate(L < 0) =Integer; specialize[type U,value K:Integer] alias F[U,K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 531,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer]  = evaluate(true); specialize[type U,value K:Integer] concept F[U,K] requires evaluate(K > 0) = evaluate(true); specialize[type V,value L:Integer] concept F[V,L] requires evaluate(L < 0) = evaluate(true); public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 532,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer]  = evaluate(true); specialize[type U,value K:Integer] concept F[U,K] requires evaluate(K > 0) = evaluate(true); specialize[type V,value L:Integer] concept F[V,L] requires evaluate(L < 0) = evaluate(true); public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 533,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer]  = evaluate(true); specialize[type U,value K:Integer] concept F[U,K] requires evaluate(K > 0) = evaluate(true); specialize[type V,value L:Integer] concept F[V,L] requires evaluate(L < 0) = evaluate(true); public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 534,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer]  = evaluate(true); specialize[type V,value L:Integer] concept F[V,L] requires evaluate(L < 0) = evaluate(true); specialize[type U,value K:Integer] concept F[U,K] requires evaluate(K > 0) = evaluate(true); public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 535,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer]  = evaluate(true); specialize[type V,value L:Integer] concept F[V,L] requires evaluate(L < 0) = evaluate(true); specialize[type U,value K:Integer] concept F[U,K] requires evaluate(K > 0) = evaluate(true); public alias Chosen=F[Integer,-1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 536,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer]  = evaluate(true); specialize[type V,value L:Integer] concept F[V,L] requires evaluate(L < 0) = evaluate(true); specialize[type U,value K:Integer] concept F[U,K] requires evaluate(K > 0) = evaluate(true); public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptsAcceptanceTests.test_every_kind_family_role_and_primary_only_restriction
        Case {
            id: 537,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {public type Marker=T} specialize module F[Text,0] {public type Marker=Integer} export create F[Text,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 538,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer] requires all evaluate(N > 0) {public type Marker=T} specialize module F[Text,0] {public type Marker=Integer} export create F[Text,0] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 539,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer]  {public type Marker=T} specialize module F[Text,1] requires all evaluate(true) {public type Marker=Integer} export create F[Text,1] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 540,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {public type Marker=T} specialize world F[Text,0] {public type Marker=Integer} export create F[Text,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 541,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer] requires all evaluate(N > 0) {public type Marker=T} specialize world F[Text,0] {public type Marker=Integer} export create F[Text,0] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 542,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer]  {public type Marker=T} specialize world F[Text,1] requires all evaluate(true) {public type Marker=Integer} export create F[Text,1] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 543,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {public type Marker=T} specialize build F[Text,0] {public type Marker=Integer} export create F[Text,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 544,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer] requires all evaluate(N > 0) {public type Marker=T} specialize build F[Text,0] {public type Marker=Integer} export create F[Text,0] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 545,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer]  {public type Marker=T} specialize build F[Text,1] requires all evaluate(true) {public type Marker=Integer} export create F[Text,1] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 546,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {public type Marker=T} specialize deployment F[Text,0] {public type Marker=Integer} export create F[Text,0] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 547,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer] requires all evaluate(N > 0) {public type Marker=T} specialize deployment F[Text,0] {public type Marker=Integer} export create F[Text,0] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 548,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer]  {public type Marker=T} specialize deployment F[Text,1] requires all evaluate(true) {public type Marker=Integer} export create F[Text,1] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 549,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) =T; specialize type F[Text,0] =Integer; public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 550,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer] requires all evaluate(N > 0) =T; specialize type F[Text,0] =Integer; public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 551,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer]  =T; specialize type F[Text,1] requires all evaluate(true) =Integer; public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 552,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) :T specialize intent F[Text,0] :Integer public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 553,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer] requires all evaluate(N > 0) :T specialize intent F[Text,0] :Integer public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 554,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer]  :T specialize intent F[Text,1] requires all evaluate(true) :Integer public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 555,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {item:T} specialize record F[Text,0] {item:Integer} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 556,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer] requires all evaluate(N > 0) {item:T} specialize record F[Text,0] {item:Integer} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 557,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer]  {item:T} specialize record F[Text,1] requires all evaluate(true) {item:Integer} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 558,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {item:T} specialize trait F[Text,0] {item:Integer} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 559,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer] requires all evaluate(N > 0) {item:T} specialize trait F[Text,0] {item:Integer} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 560,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer]  {item:T} specialize trait F[Text,1] requires all evaluate(true) {item:Integer} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 561,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) =T; specialize value F[Text,0] =Integer; public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 562,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer] requires all evaluate(N > 0) =T; specialize value F[Text,0] =Integer; public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 563,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer]  =T; specialize value F[Text,1] requires all evaluate(true) =Integer; public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 564,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {} specialize recipe read F[Text,0] {} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 565,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer] requires all evaluate(N > 0) {} specialize recipe read F[Text,0] {} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 566,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer]  {} specialize recipe read F[Text,1] requires all evaluate(true) {} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 567,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {} specialize recipe mutate F[Text,0] {} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 568,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer] requires all evaluate(N > 0) {} specialize recipe mutate F[Text,0] {} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 569,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer]  {} specialize recipe mutate F[Text,1] requires all evaluate(true) {} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 570,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) {} specialize profile F[Text,0] {} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 571,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer] requires all evaluate(N > 0) {} specialize profile F[Text,0] {} public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 572,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer]  {} specialize profile F[Text,1] requires all evaluate(true) {} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 573,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) =T; specialize alias F[Text,0] =Integer; public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 574,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer] requires all evaluate(N > 0) =T; specialize alias F[Text,0] =Integer; public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 575,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer]  =T; specialize alias F[Text,1] requires all evaluate(true) =Integer; public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 576,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer] requires all evaluate(N >= 0) requires evaluate(N > 0) = evaluate(true); specialize concept F[Text,0] = evaluate(true); public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 577,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer] requires all evaluate(N > 0) = evaluate(true); specialize concept F[Text,0] = evaluate(true); public alias Chosen=F[Text,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 578,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer]  = evaluate(true); specialize concept F[Text,1] requires all evaluate(true) = evaluate(true); public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        // ConceptsAcceptanceTests.test_every_kind_guarded_primary_full_partial_shared_owners
        Case {
            id: 579,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize module F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] module F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 580,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize module F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] module F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Text,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 581,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize module F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] module F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[list[Integer],1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 582,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize world F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] world F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 583,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize world F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] world F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Text,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 584,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize world F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] world F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[list[Integer],1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 585,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize build F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] build F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 586,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize build F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] build F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Text,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 587,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize build F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] build F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[list[Integer],1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 588,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize deployment F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] deployment F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 589,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize deployment F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] deployment F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[Text,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 590,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} specialize deployment F[Text,1] requires evaluate(true) {public type Marker=Integer} specialize[type U,value K:Integer] deployment F[list[U],K] requires evaluate(K > 0) {public type Marker=Integer} export create F[list[Integer],1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 591,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize type F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] type F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 592,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize type F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] type F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 593,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize type F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] type F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 594,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer] requires evaluate(N > 0) :T specialize intent F[Text,1] requires evaluate(true) :Integer specialize[type U,value K:Integer] intent F[list[U],K] requires evaluate(K > 0) :Integer public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 595,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer] requires evaluate(N > 0) :T specialize intent F[Text,1] requires evaluate(true) :Integer specialize[type U,value K:Integer] intent F[list[U],K] requires evaluate(K > 0) :Integer public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 596,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer] requires evaluate(N > 0) :T specialize intent F[Text,1] requires evaluate(true) :Integer specialize[type U,value K:Integer] intent F[list[U],K] requires evaluate(K > 0) :Integer public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 597,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer] requires evaluate(N > 0) {item:T} specialize record F[Text,1] requires evaluate(true) {item:Integer} specialize[type U,value K:Integer] record F[list[U],K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 598,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer] requires evaluate(N > 0) {item:T} specialize record F[Text,1] requires evaluate(true) {item:Integer} specialize[type U,value K:Integer] record F[list[U],K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 599,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer] requires evaluate(N > 0) {item:T} specialize record F[Text,1] requires evaluate(true) {item:Integer} specialize[type U,value K:Integer] record F[list[U],K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 600,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer] requires evaluate(N > 0) {item:T} specialize trait F[Text,1] requires evaluate(true) {item:Integer} specialize[type U,value K:Integer] trait F[list[U],K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 601,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer] requires evaluate(N > 0) {item:T} specialize trait F[Text,1] requires evaluate(true) {item:Integer} specialize[type U,value K:Integer] trait F[list[U],K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 602,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer] requires evaluate(N > 0) {item:T} specialize trait F[Text,1] requires evaluate(true) {item:Integer} specialize[type U,value K:Integer] trait F[list[U],K] requires evaluate(K > 0) {item:Integer} public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 603,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize value F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] value F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 604,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize value F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] value F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 605,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize value F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] value F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 606,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer] requires evaluate(N > 0) {} specialize recipe read F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] recipe read F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 607,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer] requires evaluate(N > 0) {} specialize recipe read F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] recipe read F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 608,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer] requires evaluate(N > 0) {} specialize recipe read F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] recipe read F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 609,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer] requires evaluate(N > 0) {} specialize recipe mutate F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] recipe mutate F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 610,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer] requires evaluate(N > 0) {} specialize recipe mutate F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] recipe mutate F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 611,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer] requires evaluate(N > 0) {} specialize recipe mutate F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] recipe mutate F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 612,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer] requires evaluate(N > 0) {} specialize profile F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] profile F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 613,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer] requires evaluate(N > 0) {} specialize profile F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] profile F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 614,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer] requires evaluate(N > 0) {} specialize profile F[Text,1] requires evaluate(true) {} specialize[type U,value K:Integer] profile F[list[U],K] requires evaluate(K > 0) {} public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 615,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize alias F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] alias F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 616,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize alias F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] alias F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 617,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer] requires evaluate(N > 0) =T; specialize alias F[Text,1] requires evaluate(true) =Integer; specialize[type U,value K:Integer] alias F[list[U],K] requires evaluate(K > 0) =Integer; public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 618,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer] requires evaluate(N > 0) = evaluate(true); specialize concept F[Text,1] requires evaluate(true) = evaluate(true); specialize[type U,value K:Integer] concept F[list[U],K] requires evaluate(K > 0) = evaluate(true); public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 619,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer] requires evaluate(N > 0) = evaluate(true); specialize concept F[Text,1] requires evaluate(true) = evaluate(true); specialize[type U,value K:Integer] concept F[list[U],K] requires evaluate(K > 0) = evaluate(true); public alias Chosen=F[Text,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 620,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer] requires evaluate(N > 0) = evaluate(true); specialize concept F[Text,1] requires evaluate(true) = evaluate(true); specialize[type U,value K:Integer] concept F[list[U],K] requires evaluate(K > 0) = evaluate(true); public alias Chosen=F[list[Integer],1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptsAcceptanceTests.test_every_kind_true_false_local_and_pending_to_bound
        Case {
            id: 621,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 622,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} export create F[Integer,0] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 623,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 624,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 625,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} export create F[Integer,0] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 626,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"world F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 627,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 628,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} export create F[Integer,0] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 629,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"build F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 630,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} export create F[Integer,1] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 631,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T} export create F[Integer,0] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 632,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"deployment F[type T,value N:Integer] requires evaluate(N > 0) {public type Marker=T}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 633,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer] requires evaluate(N > 0) =T; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 634,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer] requires evaluate(N > 0) =T; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 635,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public type F[type T,value N:Integer] requires evaluate(N > 0) =T;}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 636,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer] requires evaluate(N > 0) :T public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 637,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer] requires evaluate(N > 0) :T public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 638,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public intent F[type T,value N:Integer] requires evaluate(N > 0) :T}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 639,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer] requires evaluate(N > 0) {item:T} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 640,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer] requires evaluate(N > 0) {item:T} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 641,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public record F[type T,value N:Integer] requires evaluate(N > 0) {item:T}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 642,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer] requires evaluate(N > 0) {item:T} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 643,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer] requires evaluate(N > 0) {item:T} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 644,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public trait F[type T,value N:Integer] requires evaluate(N > 0) {item:T}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 645,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer] requires evaluate(N > 0) =T; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 646,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer] requires evaluate(N > 0) =T; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 647,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public value F[type T,value N:Integer] requires evaluate(N > 0) =T;}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 648,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer] requires evaluate(N > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 649,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer] requires evaluate(N > 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 650,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe read F[type T,value N:Integer] requires evaluate(N > 0) {}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 651,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer] requires evaluate(N > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 652,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer] requires evaluate(N > 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 653,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public recipe mutate F[type T,value N:Integer] requires evaluate(N > 0) {}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 654,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer] requires evaluate(N > 0) {} public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 655,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer] requires evaluate(N > 0) {} public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 656,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public profile F[type T,value N:Integer] requires evaluate(N > 0) {}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 657,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer] requires evaluate(N > 0) =T; public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 658,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer] requires evaluate(N > 0) =T; public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 659,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public alias F[type T,value N:Integer] requires evaluate(N > 0) =T;}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 660,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer] requires evaluate(N > 0) = evaluate(true); public alias Chosen=F[Integer,1];} export create M as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 661,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer] requires evaluate(N > 0) = evaluate(true); public alias Chosen=F[Integer,0];} export create M as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
        Case {
            id: 662,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module M {public concept F[type T,value N:Integer] requires evaluate(N > 0) = evaluate(true);}"#),
            ],
            route: Open,
            codes: &[],
        },
        // ConceptsAcceptanceTests.test_filtering_precedes_pattern_specificity_in_both_directions
        Case {
            id: 663,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T] {} specialize[type U] module F[list[U]] requires evaluate(true) {} specialize module F[list[Text]] requires evaluate(false) {} export create F[list[Text]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 664,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"module F[type T] {} specialize[type U] module F[list[U]] requires evaluate(false) {} specialize module F[list[Text]] requires evaluate(true) {} export create F[list[Text]] as selected"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ConceptsAcceptanceTests.test_named_concept_defaults_and_captured_forwarding_in_both_routes
        Case {
            id: 665,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"concept Positive[value N:Integer = 1] = evaluate(N > 0) module Outer[value N:Integer] {public concept Captured[value Extra:Integer = 0] = evaluate(Positive[N + Extra]) public module Inner[value Extra:Integer = 0] requires evaluate(Captured[Extra]) {} create Inner as inner} export create Outer[2] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 666,
            files: &[
                ("/virtual/concepts-acceptance.garns", r#"concept Positive[value N:Integer = 1] = evaluate(N > 0) module Outer[value N:Integer] {public concept Captured[value Extra:Integer = 0] = evaluate(Positive[N + Extra]) public module Inner[value Extra:Integer = 0] requires evaluate(Captured[Extra]) {} create Inner as inner} export create Outer[-1] as selected"#),
            ],
            route: Reject,
            codes: &["E_TEMPLATE_REQUIREMENT"],
        },
    ]
}
