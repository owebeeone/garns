{
    const SOURCE_1: &str = r#"import "contract.garns" as contract select {Required}
export module Receiver[module Dependencies:Required.Surface] {}"#;
    const SOURCE_2: &str = r#"import "receiver.garns" as consumer select {Receiver}
export module Forward[module D] {
    create Receiver[D] as used
}"#;
    const SOURCE_3: &str = r#"import "aliases.garns" as aliases select {Alias}
import "forward.garns" as forwarding select {Forward}
create Forward[Alias] as broken"#;
    &[
        // BundleTests.test_bundle_forwarding_preserves_selected_catalogue_slot_and_bridge
        Case {
            id: 24,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue {public record Shape {id:Text} public resource Item of Shape {identity(id) supplied}} module Ports {public extern resource Bridge {identity Text}} module External {public signature SlotShape {key:Text} public extern resource Slot conforms SlotShape {identity Text}} module Bundle[public component Catalogue:Catalogue.Surface,public target SlotTarget:External.SlotShape,public component Ports:Ports.Surface] {} module Consumer[module Dependencies:Bundle.Surface] {} module Legacy[component R:Catalogue.Surface,target C:External.SlotShape,component P:Ports.Surface] {public type ItemId=identity[R.Item] public type SlotShapeId=identity[C] public type BridgeId=identity[P.Bridge]} module Bundled[module Dependencies:Bundle.Surface] {public type ItemId=identity[Dependencies.Catalogue.Item] public type SlotShapeId=identity[Dependencies.SlotTarget] public type BridgeId=identity[Dependencies.Ports.Bridge]} module Forward[module Dependencies:Bundle.Surface] {create Bundled[Dependencies] as inner} create Catalogue as refs create Ports as providers create Bundle[refs,External.Slot,providers] as dependencies create Legacy[refs,External.Slot,providers] as old create Forward[dependencies] as forwarded export refs,providers,dependencies,old,forwarded"#),
            ],
            route: Open,
            codes: &[],
        },
        // BundleTests.test_empty_module_is_valid_for_empty_required_surface
        Case {
            id: 25,
            files: &[
                ("/virtual/test.garns", r#"module EmptySurface {} module Empty {} module Receiver[module D:EmptySurface.Surface] {} create Receiver[Empty] as valid"#),
            ],
            route: Complete,
            codes: &[],
        },
        // BundleTests.test_exact_bundle_surface_rejects_different_selected_instances
        Case {
            id: 26,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue {public record Shape {id:Text} public resource Item of Shape {identity(id) supplied}} module Ports {public extern resource Bridge {identity Text}} module External {public signature SlotShape {key:Text} public extern resource Slot conforms SlotShape {identity Text}} module Bundle[public component Catalogue:Catalogue.Surface,public target SlotTarget:External.SlotShape,public component Ports:Ports.Surface] {} module Consumer[module Dependencies:Bundle.Surface] {} create Catalogue as one create Catalogue as two create Ports as providers create Bundle[one,External.Slot,providers] as expected create Bundle[two,External.Slot,providers] as other module Need[module D:Bundle[one,External.Slot,providers].Surface] {} create Need[expected] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 27,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue {public record Shape {id:Text} public resource Item of Shape {identity(id) supplied}} module Ports {public extern resource Bridge {identity Text}} module External {public signature SlotShape {key:Text} public extern resource Slot conforms SlotShape {identity Text}} module Bundle[public component Catalogue:Catalogue.Surface,public target SlotTarget:External.SlotShape,public component Ports:Ports.Surface] {} module Consumer[module Dependencies:Bundle.Surface] {} create Catalogue as one create Catalogue as two create Ports as providers create Bundle[one,External.Slot,providers] as expected create Bundle[two,External.Slot,providers] as other module Need[module D:Bundle[one,External.Slot,providers].Surface] {} create Need[other] as wrong"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // BundleTests.test_missing_and_wrong_kind_bundle_are_rejected_at_surface
        Case {
            id: 28,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue {public record Shape {id:Text} public resource Item of Shape {identity(id) supplied}} module Ports {public extern resource Bridge {identity Text}} module External {public signature SlotShape {key:Text} public extern resource Slot conforms SlotShape {identity Text}} module Bundle[public component Catalogue:Catalogue.Surface,public target SlotTarget:External.SlotShape,public component Ports:Ports.Surface] {} module Consumer[module Dependencies:Bundle.Surface] {} module Empty {} create Consumer[Empty] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 29,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue {public record Shape {id:Text} public resource Item of Shape {identity(id) supplied}} module Ports {public extern resource Bridge {identity Text}} module External {public signature SlotShape {key:Text} public extern resource Slot conforms SlotShape {identity Text}} module Bundle[public component Catalogue:Catalogue.Surface,public target SlotTarget:External.SlotShape,public component Ports:Ports.Surface] {} module Consumer[module Dependencies:Bundle.Surface] {} module Wrong[public type Catalogue,public target SlotTarget,public module Ports] {} create Wrong[Text,External.Slot,Ports] as wrong create Consumer[wrong] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 30,
            files: &[
                ("/virtual/test.garns", r#"module Catalogue {public record Shape {id:Text} public resource Item of Shape {identity(id) supplied}} module Ports {public extern resource Bridge {identity Text}} module External {public signature SlotShape {key:Text} public extern resource Slot conforms SlotShape {identity Text}} module Bundle[public component Catalogue:Catalogue.Surface,public target SlotTarget:External.SlotShape,public component Ports:Ports.Surface] {} module Consumer[module Dependencies:Bundle.Surface] {} create Bundle[Catalogue,Text,Ports] as bad"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND", "E_ARGUMENT_KIND", "E_ARGUMENT_KIND"],
        },
        // BundleTests.test_missing_member_primary_blames_concrete_aliased_argument_through_forwarder
        Case {
            id: 31,
            files: &[
                ("/virtual/contract.garns", r#"export module Required {
    public type Needed=Text
}"#),
                ("/virtual/bad.garns", r#"export module Wrong {}"#),
                ("/virtual/aliases.garns", r#"import "bad.garns" as original select {export Wrong as Alias}"#),
                ("/virtual/receiver.garns", SOURCE_1),
                ("/virtual/forward.garns", SOURCE_2),
                ("/virtual/app.garns", SOURCE_3),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 32,
            files: &[
                ("/virtual/contract.garns", r#"export module Required {
    public type Needed=Text
}"#),
                ("/virtual/bad.garns", r#"export module Wrong {}"#),
                ("/virtual/aliases.garns", r#"import "bad.garns" as original select {export Wrong as Alias}"#),
                ("/virtual/receiver.garns", SOURCE_1),
                ("/virtual/forward.garns", SOURCE_2),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 33,
            files: &[
                ("/virtual/contract.garns", r#"export module Required {
    public type Needed=Text
}"#),
                ("/virtual/bad.garns", r#"export module Wrong {public type Needed=Text}"#),
                ("/virtual/aliases.garns", r#"import "bad.garns" as original select {export Wrong as Alias}"#),
                ("/virtual/receiver.garns", SOURCE_1),
                ("/virtual/forward.garns", SOURCE_2),
                ("/virtual/app.garns", SOURCE_3),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 34,
            files: &[
                ("/virtual/contract.garns", r#"export module Required {
    public type Needed=Text
}"#),
                ("/virtual/bad.garns", r#"export module Wrong {}"#),
                ("/virtual/aliases.garns", r#"import "bad.garns" as original select {export Wrong as Alias}"#),
                ("/virtual/receiver.garns", SOURCE_1),
                ("/virtual/forward.garns", SOURCE_2),
                ("/virtual/app.garns", r#"import "aliases.garns" as aliases select {Alias}
import "forward.garns" as forwarding select {Forward}
create Forward[Alias] as broken
create Forward[Alias] as another"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT", "E_CONSTRAINT"],
        },
        // BundleTests.test_private_definition_does_not_satisfy_required_public_member
        Case {
            id: 35,
            files: &[
                ("/virtual/test.garns", r#"module Required {public type Needed=Text} module Wrong {private type Needed=Text} module Consumer[module D:Required.Surface] {} create Consumer[Wrong] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // BundleTests.test_surface_formals_apply_dependent_constraints_in_order
        Case {
            id: 36,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} create Data as one create Data as two module Bundle[public component Domain:Data.Surface,public target Selected:Domain.R] {} module Other[public component Domain:Data.Surface,public target Selected] {} module Need[module D:Bundle.Surface] {} create Other[one,one.R] as alternative create Need[alternative] as good"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 37,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record S {id:Text} public resource R of S {identity(id) supplied}} create Data as one create Data as two module Bundle[public component Domain:Data.Surface,public target Selected:Domain.R] {} module Other[public component Domain:Data.Surface,public target Selected] {} module Need[module D:Bundle.Surface] {} create Other[one,two.R] as alternative create Need[alternative] as wrong"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // BundleTests.test_surface_keeps_family_and_selected_module_distinct
        Case {
            id: 38,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} module Plain {} create Plain as selected module Bundle[public module Factory[type Value]] {} module Carrier[public module Factory[type Other]] {} module SelectedCarrier[public component Factory] {} module Need[module D:Bundle.Surface] {} create Carrier[F] as correct create Need[correct] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 39,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} module Plain {} create Plain as selected module Bundle[public module Factory[type Value]] {} module Carrier[public module Factory[type Other]] {} module SelectedCarrier[public component Factory] {} module Need[module D:Bundle.Surface] {} create SelectedCarrier[selected] as wrong create Need[wrong] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT", "E_FAMILY_ARGUMENT_KIND"],
        },
        Case {
            id: 40,
            files: &[
                ("/virtual/test.garns", r#"module F[type T] {} module Plain {} create Plain as selected module Bundle[public module Factory[type Value]] {} module Carrier[public module Factory[type Other]] {} module SelectedCarrier[public component Factory] {} module Need[module D:Bundle.Surface] {} module WrongArity[type T,type U] {} module Other[public module Factory[type X,type Y]] {} create Other[WrongArity] as wrong create Need[wrong] as bad"#),
            ],
            route: Reject,
            codes: &["E_FAMILY_SIGNATURE"],
        },
    ]
}
