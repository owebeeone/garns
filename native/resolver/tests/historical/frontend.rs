{
    &[
        // FrontendTests.test_alias_resource_types_keep_receiver_instance
        Case {
            id: 805,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied} public type Link=identity[R]} create Data as a create Data as b module Need[type T:a.Link] {} create Need[a.Link] as ok"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 806,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied} public type Link=identity[R]} create Data as a create Data as b module Need[type T:a.Link] {} create Need[b.Link] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_aliases_preserve_instance_identity
        Case {
            id: 807,
            files: &[
                ("/virtual/a.garns", r#"module D {} create D as selected export selected as first, selected as second"#),
            ],
            route: Complete,
            codes: &[],
        },
        // FrontendTests.test_argument_kinds
        Case {
            id: 808,
            files: &[
                ("/virtual/test.garns", r#"module M[module D] {} create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        Case {
            id: 809,
            files: &[
                ("/virtual/test.garns", r#"module M[target R] {} module A {} create M[A] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        Case {
            id: 810,
            files: &[
                ("/virtual/test.garns", r#"module M[record R] {} create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        Case {
            id: 811,
            files: &[
                ("/virtual/test.garns", r#"module M[intent I] {} create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        Case {
            id: 812,
            files: &[
                ("/virtual/test.garns", r#"module M[policy P] {} create M[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        Case {
            id: 813,
            files: &[
                ("/virtual/test.garns", r#"module A {public record R {id:Text}} module B {public type T=identity[A.R]}"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        // FrontendTests.test_associated_target_names_have_target_kind
        Case {
            id: 814,
            files: &[
                ("/virtual/test.garns", r#"module P {public signature Port {associated target Object:external resource function get(object:identity[Object]) : Bytes}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // FrontendTests.test_closed_scopes_and_unknown_names
        Case {
            id: 815,
            files: &[
                ("/virtual/test.garns", r#"module A { public type T = Missing }"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 816,
            files: &[
                ("/virtual/test.garns", r#"module A {} module A {}"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE"],
        },
        Case {
            id: 817,
            files: &[
                ("/virtual/test.garns", r#"module A { public record R {x:Text} } module B { type T=R }"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // FrontendTests.test_cycles_and_collisions
        Case {
            id: 818,
            files: &[
                ("/virtual/a.garns", r#"import "b.garns" as p"#),
                ("/virtual/b.garns", r#"import "a.garns" as q"#),
            ],
            route: Reject,
            codes: &["E_IMPORT_CYCLE"],
        },
        Case {
            id: 819,
            files: &[
                ("/virtual/a.garns", r#"export module A {}"#),
                ("/virtual/b.garns", r#"module A {} import "a.garns" as p select {A}"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE"],
        },
        Case {
            id: 820,
            files: &[
                ("/virtual/test.garns", r#"module A {} export A, A"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE_EXPORT"],
        },
        // FrontendTests.test_defaults_and_constraint_parameter_order
        Case {
            id: 821,
            files: &[
                ("/virtual/test.garns", r#"module M[type T=Text] {public type V=T} create M as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 822,
            files: &[
                ("/virtual/test.garns", r#"module Signature {public type T=Text} module M[module Signature:Signature.Surface] {public type T=Signature.T} create M[Signature] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        // FrontendTests.test_dependent_base_timing
        Case {
            id: 823,
            files: &[
                ("/virtual/test.garns", r#"module Base {public replaceable policy P:true} module Other {} module Child[module Parent] inherits Parent { public override policy P:false } create Child[Base] as ok"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 824,
            files: &[
                ("/virtual/test.garns", r#"module Base {public replaceable policy P:true} module Other {} module Child[module Parent] inherits Parent { public override policy P:false } create Child[Other] as bad"#),
            ],
            route: Reject,
            codes: &["E_OVERRIDE_MISSING"],
        },
        Case {
            id: 825,
            files: &[
                ("/virtual/test.garns", r#"module X[module P] inherits Missing {}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // FrontendTests.test_field_defaults_keys_and_structural_type_references
        Case {
            id: 826,
            files: &[
                ("/virtual/test.garns", r#"module M {public operation f(x:{field:Missing}) {}}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 827,
            files: &[
                ("/virtual/test.garns", r#"module M {public operation f(x:Text default missing) {}}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 828,
            files: &[
                ("/virtual/test.garns", r#"module M {public extern resource R {identity Missing}}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 829,
            files: &[
                ("/virtual/test.garns", r#"module M {public record S {id:Text} public resource R of S {identity(typo) supplied}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 830,
            files: &[
                ("/virtual/test.garns", r#"module M {public record S {id:Text} public resource R of S {identity(id) supplied unique(id) when row.typo}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // FrontendTests.test_final_authority_clause_survives_override
        Case {
            id: 831,
            files: &[
                ("/virtual/test.garns", r#"module Base {public replaceable operation write() {final authority {false}}} module Child inherits Base {public override operation write() {authority {true}}}"#),
            ],
            route: Reject,
            codes: &["E_FINAL_CLAUSE"],
        },
        Case {
            id: 832,
            files: &[
                ("/virtual/test.garns", r#"module Base {public replaceable operation write() {final authority {false}}} module Child inherits Base {public override operation write() {final authority {false}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // FrontendTests.test_generic_alias_carrier_sees_own_formals
        Case {
            id: 833,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public intent Ref[target T:resource]:identity[T] {existence governed} public record Bound {target:Ref[R]} public predicate P(value:Bound)=value.target.id == "key"}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // FrontendTests.test_identity_identifier_does_not_capture_instance
        Case {
            id: 834,
            files: &[
                ("/virtual/test.garns", r#"module Data {} module Uses[module D:Data.Surface] {} module App {create Data as identity create Uses[identity] as use}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 835,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} create Data as identity module Uses {public type Ref=identity[identity.R]}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // FrontendTests.test_identity_role_ownership_and_kind
        Case {
            id: 836,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text; owner:identity[R]} public resource R of S {identity(id) supplied}} module Need[target R:resource,role Owner:R.IdentityRole] {} create Data as a create Data as b create Need[a.R,a.R.owner] as ok"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 837,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text; owner:identity[R]} public resource R of S {identity(id) supplied}} module Need[target R:resource,role Owner:R.IdentityRole] {} create Data as a create Data as b create Need[a.R,b.R.owner] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 838,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text; owner:identity[R]} public resource R of S {identity(id) supplied}} module Need[target R:resource,role Owner:R.IdentityRole] {} create Data as a create Data as b create Need[a.R,a.R.id] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_import_export_alias_identity
        Case {
            id: 839,
            files: &[
                ("/virtual/a.garns", r#"export module A { public record R {x:Text} }"#),
                ("/virtual/b.garns", r#"import "a.garns" as pkg select {export A as B} export pkg.A as C"#),
                ("/virtual/c.garns", r#"import "b.garns" as middle select {B, C} module D {type X=B.R type Y=C.R}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // FrontendTests.test_inheritance_cycle_and_ambiguity
        Case {
            id: 840,
            files: &[
                ("/virtual/test.garns", r#"module A inherits B {} module B inherits A {}"#),
            ],
            route: Reject,
            codes: &["E_INHERITANCE_CYCLE"],
        },
        Case {
            id: 841,
            files: &[
                ("/virtual/test.garns", r#"module A {public type T=Text} module B {public type T=Integer} module C inherits A,B {public type X=T}"#),
            ],
            route: Reject,
            codes: &["E_AMBIGUOUS"],
        },
        // FrontendTests.test_inherited_template_arguments
        Case {
            id: 842,
            files: &[
                ("/virtual/test.garns", r#"module Base[type T] {public type V=T} module Child[type U] inherits Base[U] {} create Child[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 843,
            files: &[
                ("/virtual/test.garns", r#"module Base[type T] {} module Bad inherits Base {}"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 844,
            files: &[
                ("/virtual/test.garns", r#"module Bad inherits Missing {}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 845,
            files: &[
                ("/virtual/test.garns", r#"module M {public type T=Text} module Bad inherits M.T {}"#),
            ],
            route: Reject,
            codes: &["E_BASE"],
        },
        // FrontendTests.test_member_visibility
        Case {
            id: 846,
            files: &[
                ("/virtual/test.garns", r#"module A { public type T=Text private type H=T }"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 847,
            files: &[
                ("/virtual/test.garns", r#"module A { private type H=Text } module B {type T=A.H}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        Case {
            id: 848,
            files: &[
                ("/virtual/test.garns", r#"module A {protected type H=Text} module B {type T=A.H}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        Case {
            id: 849,
            files: &[
                ("/virtual/test.garns", r#"module A {protected type H=Text} module B inherits A {type T=H}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // FrontendTests.test_module_identity_requirement
        Case {
            id: 850,
            files: &[
                ("/virtual/test.garns", r#"module Data {} module Uses[public component D:Data.Surface] {} module Consumer[component D:Data.Surface,module A:Uses.Surface] { require module A.D == D } create Data as a create Data as b create Uses[a] as uses create Consumer[a,uses] as ok"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 851,
            files: &[
                ("/virtual/test.garns", r#"module Data {} module Uses[public component D:Data.Surface] {} module Consumer[component D:Data.Surface,module A:Uses.Surface] { require module A.D == D } create Data as a create Data as b create Uses[a] as uses create Consumer[b,uses] as bad"#),
            ],
            route: Reject,
            codes: &["E_INSTANCE_IDENTITY"],
        },
        // FrontendTests.test_nested_repeated_instances_remain_distinct
        Case {
            id: 852,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} module App {create Data as data} create App as one create App as two module Need[component D:Data.Surface,target R:D.R] {} create Need[one.data,one.data.R] as ok"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 853,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} module App {create Data as data} create App as one create App as two module Need[component D:Data.Surface,target R:D.R] {} create Need[one.data,two.data.R] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_nominal_intent_arguments_remain_distinct
        Case {
            id: 854,
            files: &[
                ("/virtual/test.garns", r#"module A {public intent Tag[type T]:list[T]} module Need[intent T:A.Tag[Text]] {} create Need[A.Tag[Text]] as good"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 855,
            files: &[
                ("/virtual/test.garns", r#"module A {public intent Tag[type T]:list[T]} module Need[intent T:A.Tag[Text]] {} create Need[A.Tag[Integer]] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_nominal_intent_constraint
        Case {
            id: 856,
            files: &[
                ("/virtual/test.garns", r#"module D {public intent Positive:Integer requires $>0 public intent More:Positive} module M[type T:D.Positive] {} create M[D.More] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 857,
            files: &[
                ("/virtual/test.garns", r#"module D {public intent Positive:Integer requires $>0} module M[type T:D.Positive] {} create M[Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_nonexported_and_missing_import
        Case {
            id: 858,
            files: &[
                ("/virtual/a.garns", r#"module Hidden {}"#),
                ("/virtual/b.garns", r#"import "a.garns" as a select {Hidden}"#),
            ],
            route: Reject,
            codes: &["E_NOT_EXPORTED"],
        },
        Case {
            id: 859,
            files: &[
                ("/virtual/test.garns", r#"import "missing.garns" as p"#),
            ],
            route: Reject,
            codes: &["E_IMPORT_MISSING"],
        },
        // FrontendTests.test_override_and_final
        Case {
            id: 860,
            files: &[
                ("/virtual/test.garns", r#"module Base {public replaceable policy Allow(x:Text):true} module Child inherits Base {public override policy Allow(x:Text):false}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 861,
            files: &[
                ("/virtual/test.garns", r#"module Base {public replaceable policy Allow(x:Text):true} module Child inherits Base {public policy Allow(x:Text):false}"#),
            ],
            route: Reject,
            codes: &["E_OVERRIDE_REQUIRED"],
        },
        Case {
            id: 862,
            files: &[
                ("/virtual/test.garns", r#"module Child {public override policy Missing:true}"#),
            ],
            route: Reject,
            codes: &["E_OVERRIDE_MISSING"],
        },
        Case {
            id: 863,
            files: &[
                ("/virtual/test.garns", r#"module Base {public final policy Allow:true} module Child inherits Base {public override policy Allow:false}"#),
            ],
            route: Reject,
            codes: &["E_OVERRIDE_FORBIDDEN"],
        },
        Case {
            id: 864,
            files: &[
                ("/virtual/test.garns", r#"module Base {public replaceable policy Allow(x:Text):true} module Child inherits Base {public override policy Allow(x:Integer):false}"#),
            ],
            route: Reject,
            codes: &["E_OVERRIDE_CONTRACT"],
        },
        // FrontendTests.test_policy_signature_constraint
        Case {
            id: 865,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} create Data as a create Data as b module Policies {public policy A(x:identity[a.R]):true public policy B(x:identity[b.R]):true} module Need[target R:resource,policy Read:row(R)] {} create Need[a.R,Policies.A] as ok"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 866,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} create Data as a create Data as b module Policies {public policy A(x:identity[a.R]):true public policy B(x:identity[b.R]):true} module Need[target R:resource,policy Read:row(R)] {} create Need[a.R,Policies.B] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_private_base_implementation_is_definition_bound
        Case {
            id: 867,
            files: &[
                ("/virtual/test.garns", r#"module Base {private type Hidden=Text public type Visible=Hidden} module Child inherits Base {}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 868,
            files: &[
                ("/virtual/test.garns", r#"module Base {private type Hidden=Text} module Child inherits Base {public type Leak=Hidden}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        // FrontendTests.test_related_declarations_and_exact_location
        Case {
            id: 869,
            files: &[
                ("/virtual/test.garns", r#"module A {private type Hidden=Text}
module B {public type T=A.Hidden}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        // FrontendTests.test_resource_instance_identity
        Case {
            id: 870,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record Shape {id:Text} public resource R of Shape {identity(id) supplied}} module M[component D:Data.Surface,target T:D.R] {} create Data as left create Data as right create M[left,left.R] as ok"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 871,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record Shape {id:Text} public resource R of Shape {identity(id) supplied}} module M[component D:Data.Surface,target T:D.R] {} create Data as left create Data as right create M[left,right.R] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_signature_conformance_is_checked
        Case {
            id: 872,
            files: &[
                ("/virtual/test.garns", r#"module M {public signature Key {key:Text} public extern resource R conforms Key {identity Text}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 873,
            files: &[
                ("/virtual/test.garns", r#"module M {public signature Key {key:Integer} public extern resource R conforms Key {identity Text}}"#),
            ],
            route: Reject,
            codes: &["E_CONFORMANCE"],
        },
        // FrontendTests.test_substitution_and_dependent_members
        Case {
            id: 874,
            files: &[
                ("/virtual/test.garns", r#"module D {public type T=Text} module M[module X] {public type V=X.T} create M[D] as x"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 875,
            files: &[
                ("/virtual/test.garns", r#"module D {} module M[module X] {public type V=X.Missing} create M[D] as bad"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 876,
            files: &[
                ("/virtual/test.garns", r#"module M[module X] {public type V=X.Future}"#),
            ],
            route: Open,
            codes: &[],
        },
        // FrontendTests.test_surface_constraints
        Case {
            id: 877,
            files: &[
                ("/virtual/test.garns", r#"module S {public type T=Text} module D {public type T=Text} module M[module X:S.Surface] {} create M[D] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 878,
            files: &[
                ("/virtual/test.garns", r#"module S {public type T=Text} module D {} module M[module X:S.Surface] {} create M[D] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 879,
            files: &[
                ("/virtual/test.garns", r#"module S {public type T=Text} module D {public type T=Integer} module M[module X:S.Surface] {} create M[D] as x"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_template_arity_and_instantiation
        Case {
            id: 880,
            files: &[
                ("/virtual/test.garns", r#"module Box[type T] { public type Item=T } create Box[Text] as x"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 881,
            files: &[
                ("/virtual/test.garns", r#"module Box[type T] {} create Box as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 882,
            files: &[
                ("/virtual/test.garns", r#"module Box[type T] {} create Box[Text,Integer] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        Case {
            id: 883,
            files: &[
                ("/virtual/test.garns", r#"module Box {} create Box[Text] as x"#),
            ],
            route: Reject,
            codes: &["E_ARITY"],
        },
        // FrontendTests.test_throws_and_rule_identifiers_are_checked
        Case {
            id: 884,
            files: &[
                ("/virtual/test.garns", r#"module M {public signature P {function f() : Text throws Missing}}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 885,
            files: &[
                ("/virtual/test.garns", r#"module M {public record S {x:Text rule {missing}}}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // FrontendTests.test_unapplied_shape_constraint_preserves_family
        Case {
            id: 886,
            files: &[
                ("/virtual/test.garns", r#"module A {public value Pair[type T] {value:T} public intent TextPair=Pair[Text] public trait Wrapped[intent S:Pair] {use S as pair} public record Good conforms Wrapped[TextPair] {}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 887,
            files: &[
                ("/virtual/test.garns", r#"module A {public value Pair[type T] {value:T} public intent Wrong=Text public trait Wrapped[intent S:Pair] {use S as pair} public record Bad conforms Wrapped[Wrong] {}}"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // FrontendTests.test_unknown_expression_names_fields_and_lexical_locals
        Case {
            id: 888,
            files: &[
                ("/virtual/test.garns", r#"module M {public predicate P(x:Text)=typo}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 889,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {x:Text} public predicate P(r:R)=r.typo}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 890,
            files: &[
                ("/virtual/test.garns", r#"module M {public predicate P(x:Text)=length(x)>0}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 891,
            files: &[
                ("/virtual/test.garns", r#"module M {public predicate P()=x public predicate Q(x:Text)=true}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // FrontendTests.test_validation_input_marker
        Case {
            id: 892,
            files: &[
                ("/virtual/test.garns", r#"module A {public intent B[value N:Integer]:Text requires length($)<=N public type Positive=Integer requires $>0 public predicate P(value:Text)=length(value)>0}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 893,
            files: &[
                ("/virtual/test.garns", r#"module A {public intent B:Integer requires every x in [1] {$ > x}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 894,
            files: &[
                ("/virtual/test.garns", r#"module A {public predicate P(value:Text)=length($)>0}"#),
            ],
            route: Reject,
            codes: &["E_VALIDATION_INPUT"],
        },
        Case {
            id: 895,
            files: &[
                ("/virtual/test.garns", r#"module A {public intent B:Text requires length(value)>0}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 896,
            files: &[
                ("/virtual/test.garns", r#"module A {requires value value:Integer public intent B:Integer requires $>value}"#),
            ],
            route: Complete,
            codes: &[],
        },
    ]
}
