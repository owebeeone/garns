{
    &[
        // CompositionRevisionTests.test_alias_conflicts_cycles_and_private_sources_are_rejected
        Case {
            id: 326,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
} create Catalogue[Text] as data module Use {alias data.Items as X alias data.Items as X}"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE"],
        },
        Case {
            id: 327,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
} create Catalogue[Text] as data module Use {type X=Text alias data.Items as X}"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE"],
        },
        Case {
            id: 328,
            files: &[
                ("/virtual/test.garns", r#"module Use {alias second as first alias first as second}"#),
            ],
            route: Reject,
            codes: &["E_ALIAS_CYCLE"],
        },
        Case {
            id: 329,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
} create Catalogue[Text] as data module Use {public alias data.Secret as Leaked}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        // CompositionRevisionTests.test_alias_does_not_retarget_original_member_body
        Case {
            id: 330,
            files: &[
                ("/virtual/test.garns", r#"module A {public type Item=Text public type Use=Item}
 module B {public type Item=Integer}
 create A as a create B as b
 module Joined {public shared inherit a public shared inherit b public alias b.Item as Item}
 create Joined as joined"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_alias_selects_ambiguous_name_without_changing_qualified_paths
        Case {
            id: 331,
            files: &[
                ("/virtual/test.garns", "module Catalogue[public type Id] {\n public record Row {id:Id}\n public resource Items of Row {identity(id) supplied}\n private type Secret=Text\n}\n module Reports[public component L,public component R] {\n  public shared inherit L\n  public shared inherit R\n  public alias L.Items as Items\n  public alias R.Items as OtherItems\n }\n create Catalogue[Text] as left\n create Catalogue[Text] as right\n create Reports[left,right] as reports\n "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 332,
            files: &[
                ("/virtual/test.garns", "module Catalogue[public type Id] {\n public record Row {id:Id}\n public resource Items of Row {identity(id) supplied}\n private type Secret=Text\n}\n module Reports[public component L,public component R] {\n  public shared inherit L\n  public shared inherit R\n  \n  public alias R.Items as OtherItems\n }\n create Catalogue[Text] as left\n create Catalogue[Text] as right\n create Reports[left,right] as reports\n module Use {type K=identity[reports.Items]}"),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // CompositionRevisionTests.test_bound_world_rejects_unresolved_specialization
        Case {
            id: 333,
            files: &[
                ("/virtual/test.garns", r#"module Store[type Backend]; world Root {create Store[Text] as data} create Root as root"#),
            ],
            route: Reject,
            codes: &["E_NO_SPECIALIZATION"],
        },
        // CompositionRevisionTests.test_callable_colon_contract_captures_outer_parameters
        Case {
            id: 334,
            files: &[
                ("/virtual/test.garns", "module Contract[type Native,type Stored] {\n public signature Hooks {function encode(value:Native):Stored throws Text}\n requires context provider:Hooks\n requires pure function clean(value:Native):Native\n }\n create Contract[Text,Integer] as bound\n "),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_closed_world_rejects_uncreated_inner_resource_target
        Case {
            id: 335,
            files: &[
                ("/virtual/test.garns", r#"module Outer {public module Inner {
 public record Row {id:Text} public resource Items of Row {identity(id) supplied}
 }}
 world Root {create Outer as outer public type Key=identity[outer.Inner.Items]}
 create Root as root"#),
            ],
            route: Reject,
            codes: &["E_OWNER_REQUIRED"],
        },
        // CompositionRevisionTests.test_component_contract_checks_callable_parameter_result_and_throws
        Case {
            id: 336,
            files: &[
                ("/virtual/test.garns", r#"module Contract {
 public signature Hooks {function convert(value:Text):Integer throws Text}
 }
 module Need[component C:Contract.Surface] {}
 module Provider {public signature Hooks {function convert(value:Integer):Integer throws Text}} create Provider as provider create Need[provider] as needs"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 337,
            files: &[
                ("/virtual/test.garns", r#"module Contract {
 public signature Hooks {function convert(value:Text):Integer throws Text}
 }
 module Need[component C:Contract.Surface] {}
 module Provider {public signature Hooks {function convert(value:Text):Text throws Text}} create Provider as provider create Need[provider] as needs"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 338,
            files: &[
                ("/virtual/test.garns", r#"module Contract {
 public signature Hooks {function convert(value:Text):Integer throws Text}
 }
 module Need[component C:Contract.Surface] {}
 module Provider {public signature Hooks {function convert(value:Text):Integer throws Integer}} create Provider as provider create Need[provider] as needs"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 339,
            files: &[
                ("/virtual/test.garns", r#"module Contract {
 public signature Hooks {function convert(value:Text):Integer throws Text}
 }
 module Need[component C:Contract.Surface] {}
 create Contract as provider create Need[provider] as needs"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_component_formal_requires_selected_provider
        Case {
            id: 340,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}
 module Needs[component C:Catalogue[Text].Surface] {
  public type Key=identity[C.Items]
 }
 create Catalogue[Text] as data
 create Needs[data] as consumer"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 341,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}
 module Needs[component C:Catalogue[Text].Surface] {
  public type Key=identity[C.Items]
 }
 create Catalogue[Text] as data
 create Needs[Catalogue[Text]] as consumer"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        // CompositionRevisionTests.test_create_export_and_import_preserve_selection
        Case {
            id: 342,
            files: &[
                ("/virtual/base.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
} export create Catalogue[Text] as selected"#),
                ("/virtual/middle.garns", r#"import "base.garns" as p select {export selected as again}"#),
                ("/virtual/test.garns", r#"import "base.garns" as p select {selected} import "middle.garns" as q select {again} module Consumer {type T=again.Id}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_creation_requires_explicit_definition_and_binding
        Case {
            id: 343,
            files: &[
                ("/virtual/test.garns", r#"module A {} create A as a create a as b"#),
            ],
            route: Reject,
            codes: &["E_CREATE_DEFINITION"],
        },
        // CompositionRevisionTests.test_diamond_deduplicates_only_identical_bound_origins
        Case {
            id: 344,
            files: &[
                ("/virtual/test.garns", r#"module Base[type T] {public type Item=T} module Left inherits Base[Text] {} module Right inherits Base[Text] {} module Joined inherits Left,Right {type Selected=Item}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 345,
            files: &[
                ("/virtual/test.garns", r#"module Base[type T] {public type Item=T} module Left inherits Base[Text] {} module Right inherits Base[Integer] {} module Joined inherits Left,Right {type Selected=Item}"#),
            ],
            route: Reject,
            codes: &["E_AMBIGUOUS"],
        },
        Case {
            id: 346,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}create Catalogue[Text] as data module Joined {public shared inherit data as L public shared inherit data as R type Key=identity[Items]}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_existing_component_dependencies_are_checked_at_world_completion
        Case {
            id: 347,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}
 module Unsafe {public type Key=identity[Catalogue[Text].Items]}
 create Unsafe as unsafe
 world Root[component Supplied] {}
 create Root[unsafe] as root"#),
            ],
            route: Reject,
            codes: &["E_OWNER_REQUIRED"],
        },
        // CompositionRevisionTests.test_foreign_target_is_symbolic_until_creation_and_then_selected
        Case {
            id: 348,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}
 module Consumer[component C:Catalogue[Text].Surface] {
  public record Row {owner:identity[C.Items]}
 }
 world Root {create Catalogue[Text] as data create Consumer[data] as consumer}
 create Root as root"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 349,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}
 module Consumer[module Definition] {public record Row {owner:identity[Definition.Items]}}
 world Root {create Consumer[Catalogue[Text]] as consumer}
 create Root as root"#),
            ],
            route: Reject,
            codes: &["E_OWNER_REQUIRED"],
        },
        // CompositionRevisionTests.test_forward_acyclic_bindings_are_not_declaration_order_execution
        Case {
            id: 350,
            files: &[
                ("/virtual/test.garns", r#"module Provider {} module Consumer[component P] {} world Root {create Consumer[provider] as consumer create Provider as provider} create Root as root"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_forwarded_public_formal_preserves_nominal_intent
        Case {
            id: 351,
            files: &[
                ("/virtual/test.garns", r#"module Types {public intent Id=Text public intent Different=Text} module Contract[public type Id:Types.Id] {} module Provider[public type Id] {} module Need[component C:Contract.Surface] {} create Provider[Types.Different] as provider create Need[provider] as needs"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // CompositionRevisionTests.test_growing_owned_arguments_hit_an_explicit_checking_limit
        Case {
            id: 352,
            files: &[
                ("/virtual/test.garns", r#"module Grow[type T] {create Grow[list[T]] as child} create Grow[Text] as root"#),
            ],
            route: Reject,
            codes: &["E_LIMIT"],
        },
        // CompositionRevisionTests.test_infinite_latent_creation_is_rejected
        Case {
            id: 353,
            files: &[
                ("/virtual/test.garns", r#"module Loop {create Loop as child} create Loop as root"#),
            ],
            route: Reject,
            codes: &["E_INSTANCE_CYCLE"],
        },
        // CompositionRevisionTests.test_multiple_world_creations_are_distinct
        Case {
            id: 354,
            files: &[
                ("/virtual/test.garns", r#"world Root {} deployment Hosting {public create Root as east public create Root as west}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_nested_definition_is_not_a_component_parameter
        Case {
            id: 355,
            files: &[
                ("/virtual/test.garns", r#"module Outer {public module Inner {}} module Needs[component C] {} create Outer as outer create Needs[outer.Inner] as wrong"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        // CompositionRevisionTests.test_nested_definitions_capture_types_without_creating_children
        Case {
            id: 356,
            files: &[
                ("/virtual/test.garns", "module Outer[type Id] {\n public module Inner[public type Extra] {public record Row {id:Id extra:Extra}}\n public create Inner[Integer] as owned\n }\n create Outer[Text] as outer\n create outer.Inner[Boolean] as independent\n "),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 357,
            files: &[
                ("/virtual/test.garns", r#"module Outer {private module Inner {}} create Outer as outer create outer.Inner as inaccessible"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        // CompositionRevisionTests.test_nested_outer_relation_keeps_outer_owner
        Case {
            id: 358,
            files: &[
                ("/virtual/test.garns", "module Outer {\n public record Row {id:Text}\n public resource Items of Row {identity(id) supplied}\n public module Inner {public type Key=identity[Items]}\n public create Inner as owned\n }\n create Outer as outer\n create outer.Inner as detached\n "),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_private_member_cannot_satisfy_public_component_contract
        Case {
            id: 359,
            files: &[
                ("/virtual/test.garns", r#"module Contract {public type Id=Text} module Hidden {private type Id=Text} module Need[component C:Contract.Surface] {} create Hidden as hidden create Need[hidden] as wrong"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // CompositionRevisionTests.test_projected_recreation_keeps_external_component_dependencies
        Case {
            id: 360,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}
 module Consumer[public component External] {
  public create Catalogue[Integer] as owned
  public type Key=identity[External.Items]
 }
 module Factory[module Definition] {public create Definition as copy}
 create Catalogue[Text] as supplied
 create Consumer[supplied] as original
 create Factory[original] as factory"#),
            ],
            route: Open,
            codes: &[],
        },
        // CompositionRevisionTests.test_public_component_and_module_parameters_have_distinct_identity
        Case {
            id: 361,
            files: &[
                ("/virtual/test.garns", "module Catalogue[public type Id] {\n public record Row {id:Id}\n public resource Items of Row {identity(id) supplied}\n private type Secret=Text\n}\n module Clone[public module Definition,public component Existing] {\n  public create Definition as fresh\n }\n create Catalogue[Text] as data\n create Clone[data,data] as cloned\n "),
            ],
            route: Open,
            codes: &[],
        },
        // CompositionRevisionTests.test_public_formals_expose_values_private_formals_do_not
        Case {
            id: 362,
            files: &[
                ("/virtual/test.garns", r#"module Box[public type Id,type Hidden] {public type Copy=Hidden} create Box[Text,Integer] as box module Use {type A=box.Id type B=box.Copy}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 363,
            files: &[
                ("/virtual/test.garns", r#"module Box[type Id] {} create Box[Text] as box module Use {type A=box.Id}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        Case {
            id: 364,
            files: &[
                ("/virtual/test.garns", r#"module Box[public type Id] {public type Id=Text}"#),
            ],
            route: Reject,
            codes: &["E_DUPLICATE"],
        },
        // CompositionRevisionTests.test_recursive_definition_can_terminate_through_specialization
        Case {
            id: 365,
            files: &[
                ("/virtual/test.garns", r#"module Chain[type T]; specialize[type T] module Chain[list[T]] {create Chain[T] as tail} specialize module Chain[Text] {} create Chain[list[list[Text]]] as root"#),
            ],
            route: Open,
            codes: &[],
        },
        // CompositionRevisionTests.test_shared_inheritance_respects_protected_and_private_members
        Case {
            id: 366,
            files: &[
                ("/virtual/test.garns", r#"module Base {protected type Hidden=Text private type Secret=Text} create Base as base module Child {public shared inherit base public type Exposed=Hidden} create Child as child module Use {type T=child.Exposed}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 367,
            files: &[
                ("/virtual/test.garns", r#"module Base {protected type Hidden=Text private type Secret=Text} create Base as base module Child {public shared inherit base} create Child as child module Use {type T=child.Hidden}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        Case {
            id: 368,
            files: &[
                ("/virtual/test.garns", r#"module Base {protected type Hidden=Text private type Secret=Text} create Base as base module Child {public shared inherit base public type Exposed=Secret}"#),
            ],
            route: Reject,
            codes: &["E_VISIBILITY"],
        },
        // CompositionRevisionTests.test_shared_members_are_unqualified_and_identity_preserving
        Case {
            id: 369,
            files: &[
                ("/virtual/test.garns", "module Catalogue[public type Id] {\n public record Row {id:Id}\n public resource Items of Row {identity(id) supplied}\n private type Secret=Text\n}\n module Reports[component C] {public shared inherit C public type Key=identity[Items]}\n create Catalogue[Text] as data\n create Reports[data] as reports\n "),
            ],
            route: Open,
            codes: &[],
        },
        // CompositionRevisionTests.test_shared_override_cannot_rebind_existing_member
        Case {
            id: 370,
            files: &[
                ("/virtual/test.garns", r#"module Base {public replaceable type Item=Text} create Base as base module Child {public shared inherit base public override type Item=Integer}"#),
            ],
            route: Reject,
            codes: &["E_SHARED_OVERRIDE"],
        },
        // CompositionRevisionTests.test_specialized_world_retains_kind_and_has_root_body
        Case {
            id: 371,
            files: &[
                ("/virtual/test.garns", r#"world Root[type Backend,type Id];
 specialize[type Id] world Root[Text,Id] {public type Key=Id durability durable}
 create Root[Text,Integer] as root build Server {world root language rust}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_two_parents_each_own_two_children
        Case {
            id: 372,
            files: &[
                ("/virtual/test.garns", "module Catalogue[public type Id] {\n public record Row {id:Id}\n public resource Items of Row {identity(id) supplied}\n private type Secret=Text\n}\n module Pair[module Definition] {\n  public create Definition as left\n  public create Definition as right\n }\n create Pair[Catalogue[Text]] as first\n create Pair[Catalogue[Text]] as second\n "),
            ],
            route: Open,
            codes: &[],
        },
        // CompositionRevisionTests.test_uncreated_nested_outer_owner_prevents_world_completion
        Case {
            id: 373,
            files: &[
                ("/virtual/test.garns", r#"module Outer {
 public record Row {id:Text} public resource Items of Row {identity(id) supplied}
 public module Child {public type Key=identity[Items]}
 }
 world Root {create Outer.Child as child} create Root as root"#),
            ],
            route: Reject,
            codes: &["E_OWNER_REQUIRED"],
        },
        // CompositionRevisionTests.test_unused_nested_definition_does_not_own_a_population
        Case {
            id: 374,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}
 world Root {public module Unused[component C] {public type Key=identity[C.Items]}}
 create Root as root"#),
            ],
            route: Open,
            codes: &[],
        },
        // CompositionRevisionTests.test_world_boundary_applies_through_aliases_and_expressions
        Case {
            id: 375,
            files: &[
                ("/virtual/test.garns", r#"world Root {public type Id=Text public predicate valid()=true} create Root as root module Wrong {alias root as selected}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_DEPENDENCY"],
        },
        Case {
            id: 376,
            files: &[
                ("/virtual/test.garns", r#"world Root {public type Id=Text public predicate valid()=true} create Root as root module Wrong {alias root.Id as Id}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_DEPENDENCY"],
        },
        Case {
            id: 377,
            files: &[
                ("/virtual/test.garns", r#"world Root {public type Id=Text public predicate valid()=true} create Root as root module Wrong {predicate check()=root.valid()}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_DEPENDENCY"],
        },
        Case {
            id: 378,
            files: &[
                ("/virtual/test.garns", r#"world Root {public type Id=Text public predicate valid()=true} create Root as root world Wrong {alias root as selected}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_DEPENDENCY"],
        },
        // CompositionRevisionTests.test_world_dependency_direction_and_consumer_kind
        Case {
            id: 379,
            files: &[
                ("/virtual/test.garns", r#"world Root {} module Wrong {create Root as child}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_DEPENDENCY"],
        },
        Case {
            id: 380,
            files: &[
                ("/virtual/test.garns", r#"world Root {} world Wrong {create Root as child}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_DEPENDENCY"],
        },
        Case {
            id: 381,
            files: &[
                ("/virtual/test.garns", r#"module Data {} create Data as data build Wrong {world data}"#),
            ],
            route: Reject,
            codes: &["E_CONFIGURATION_KIND"],
        },
        Case {
            id: 382,
            files: &[
                ("/virtual/test.garns", r#"module Data {} deployment Wrong {create Data as data}"#),
            ],
            route: Reject,
            codes: &["E_CONFIGURATION_KIND"],
        },
        Case {
            id: 383,
            files: &[
                ("/virtual/test.garns", r#"world Root[type Id] {} build Wrong {world Root}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_INCOMPLETE"],
        },
        Case {
            id: 384,
            files: &[
                ("/virtual/test.garns", r#"world Root {durability durable} build Wrong {world Root}"#),
            ],
            route: Reject,
            codes: &["E_WORLD_INCOMPLETE"],
        },
        // CompositionRevisionTests.test_world_inherits_module_members_with_its_selected_owner
        Case {
            id: 385,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}world Root inherits Catalogue[Text] as catalogue {type Key=identity[Items]} create Root as root build Server {world root}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 386,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}world Root[type Id]; specialize world Root[Text] inherits Catalogue[Text] as catalogue {type Key=identity[Items]} create Root[Text] as root"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_world_root_body_shared_by_build_and_deployment
        Case {
            id: 387,
            files: &[
                ("/virtual/test.garns", "module Catalogue[public type Id] {\n public record Row {id:Id}\n public resource Items of Row {identity(id) supplied}\n private type Secret=Text\n}\n world Directory[type Id] {public create Catalogue[Id] as data}\n export create Directory[Text] as production\n build Server {world production language rust api async contract version 1}\n deployment Hosting {world production}\n "),
            ],
            route: Open,
            codes: &[],
        },
        // CompositionRevisionTests.test_world_shared_inheritance_exposes_unqualified_members
        Case {
            id: 388,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue[public type Id] {
 public record Row {id:Id}
 public resource Items of Row {identity(id) supplied}
 private type Secret=Text
}world Root {create Catalogue[Text] as data public shared inherit data type Key=identity[Items]} create Root as root"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CompositionRevisionTests.test_world_specialization_selects_from_public_settings
        Case {
            id: 389,
            files: &[
                ("/virtual/test.garns", r#"module Backends {public type Postgres=Text public type Mongo=Integer}
 module Settings[public type Backend] {}
 module Store[type Backend,type Id];
 specialize[type Id] module Store[Backends.Postgres,Id] {public type Chosen=Text}
 specialize[type Id] module Store[Backends.Mongo,Id] {public type Chosen=Integer}
 world Root[module Config] {public create Store[Config.Backend,Text] as data}
 create Root[Settings[Backends.Postgres]] as sql
 create Root[Settings[Backends.Mongo]] as documents"#),
            ],
            route: Open,
            codes: &[],
        },
    ]
}
