{
    &[
        // CollectionTests.test_collection_key_cannot_navigate_resource_state
        Case {
            id: 239,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; mutable:Text} public resource Target of R {identity(id) supplied} public record Row {owner:identity[Target]} public source S of Row {key(owner.mutable)}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_KEY"],
        },
        // CollectionTests.test_context_and_policy_dependency_inference
        Case {
            id: 240,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Caller {allowed:Boolean} public policy Allowed:Caller.allowed public contextual view V of R {key(id) depends {S;Caller} authority {Allowed} select {from S as s show id=s.id,name=s.name}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 241,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Caller {allowed:Boolean} public policy Allowed:Caller.allowed public view V of R {key(id) depends {S;Caller} authority {Allowed} select {from S as s show id=s.id,name=s.name}}}"#),
            ],
            route: Reject,
            codes: &["E_VIEW_CONTEXT"],
        },
        Case {
            id: 242,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Caller {allowed:Boolean} public policy Allowed:Caller.allowed public contextual view V of R {key(id) depends {S} authority {Allowed} select {from S as s show id=s.id,name=s.name}}}"#),
            ],
            route: Reject,
            codes: &["E_DEPENDS_MISSING"],
        },
        // CollectionTests.test_default_row_alias
        Case {
            id: 243,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S show id=row.id,name=row.name}} }"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_dependency_cycles
        Case {
            id: 244,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from Other as s show id=s.id,name=s.name}} public view Other of R {key(id) select {from V as s show id=s.id,name=s.name}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_CYCLE", "E_COLLECTION_CYCLE"],
        },
        // CollectionTests.test_depends_transitive_cover_and_extra_roots
        Case {
            id: 245,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public source Extra of R {key(id)} public query read() {depends {V;Extra} select {V}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 246,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public source Extra of R {key(id)} public query read() {depends {Extra} select {V}}}"#),
            ],
            route: Reject,
            codes: &["E_DEPENDS_MISSING"],
        },
        Case {
            id: 247,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public source Extra of R {key(id)} public query read() {depends {R} select {V}}}"#),
            ],
            route: Reject,
            codes: &["E_DEPENDS_ROOT"],
        },
        // CollectionTests.test_generic_obligations_are_not_concrete_ir
        Case {
            id: 248,
            files: &[
                ("/virtual/test.garns", r#"module M[type T] {public record R {id:T} public source S of R {key(id)}} create M[Text] as selected"#),
            ],
            route: Open,
            codes: &[],
        },
        // CollectionTests.test_generic_specialization_and_import_alias_identity
        Case {
            id: 249,
            files: &[
                ("/virtual/a.garns", r#"export module F[type T]; specialize module F[Text] {public record R {id:Text} public source S of R {key(id)}} create F[Text] as one create F[Text] as two export one as First, one as Again, two as Second"#),
                ("/virtual/b.garns", r#"import "a.garns" as a select {First as X,Again as Y,Second as Z} module M {public query read() {depends {Y.S} select {X.S}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_inherited_read_keeps_selected_relation_instance_and_interned_refs
        Case {
            id: 250,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} } module Child inherits M {public query read() {select {V}}} create Child as one create Child as two"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_invalid_keys
        Case {
            id: 251,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Float64; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_KEY"],
        },
        Case {
            id: 252,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:optional Text; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_KEY"],
        },
        Case {
            id: 253,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:list[Text]; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_KEY"],
        },
        Case {
            id: 254,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:set[Text]; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_KEY"],
        },
        Case {
            id: 255,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id,id)} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_KEY"],
        },
        Case {
            id: 256,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(missing)} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_KEY"],
        },
        // CollectionTests.test_join_nominal_and_selected_identity_types
        Case {
            id: 257,
            files: &[
                ("/virtual/test.garns", r#"module M {public intent A:Text public intent B:Text public record RA {id:A} public record RB {id:B} public source S of RA {key(id)} public source T of RB {key(id)} public view V of RA {key(id) select {from S as s join T as t on s.id == t.id show id=s.id}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        Case {
            id: 258,
            files: &[
                ("/virtual/test.garns", r#"module Data {public record R {id:Text} public resource Entity of R {identity(id) supplied} public record Row {id:identity[Entity]} public source S of Row {key(id)}} create Data as a create Data as b module M {public view V of a.Row {key(id) select {from a.S as a join b.S as b on a.id == b.id show id=a.id}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        // CollectionTests.test_join_predicate_and_alias_rejections
        Case {
            id: 259,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s join S as t on s.id != t.id show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        Case {
            id: 260,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s join S as t on s.id == t.id or s.name == t.name show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        Case {
            id: 261,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s join S as t on s.id == s.id show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        Case {
            id: 262,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s join S as s on s.id == s.id show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        // CollectionTests.test_join_requires_full_composite_key
        Case {
            id: 263,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public resource Config of R {identity(id,name) supplied} public view V of R {key(id) select {from S as s join Config as c on s.id == c.id show id=s.id,name=c.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        Case {
            id: 264,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public resource Config of R {identity(id,name) supplied} public view V of R {key(id) select {from S as s join Config as c on s.id == c.id and s.name == c.name show id=s.id,name=c.name}} }"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_literal_and_builtin_contracts
        Case {
            id: 265,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s where present() show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_CALL"],
        },
        Case {
            id: 266,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s where matches(true,"a") show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_CALL"],
        },
        Case {
            id: 267,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s where trim(true) show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_CALL"],
        },
        Case {
            id: 268,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s where transaction_time() show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_CALL"],
        },
        Case {
            id: 269,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public record Output {id:Text; values:list[Text]} public view V of Output {key(id) select {from S as s show id=s.id,values=["a",true]}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_PROJECTION_TYPE"],
        },
        Case {
            id: 270,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public record Output {id:Text; values:list[Text]} public view V of Output {key(id) select {from S as s show id=s.id,values=["a","b"]}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_live_collection_reads_require_bound
        Case {
            id: 271,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public question read() {select {S}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_LIVE_BOUND"],
        },
        Case {
            id: 272,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public question read() {select {S bounded 10}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 273,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public question read() {select {union {S bounded 5; S}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_LIVE_BOUND"],
        },
        Case {
            id: 274,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public question read() {select {first_of {S bounded 5; S}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_LIVE_BOUND"],
        },
        // CollectionTests.test_module_surface_keys_and_context_effect_contracts
        Case {
            id: 275,
            files: &[
                ("/virtual/test.garns", r#"module Contract {public record R {id:Text; tag:Text} public source S of R {key(id)}} module Supplied {public record R {id:Text; tag:Text} public source S of R {key(tag)}} module Need[module P:Contract.Surface] {} create Need[Supplied] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        Case {
            id: 276,
            files: &[
                ("/virtual/test.garns", r#"module Contract {public record R {id:Text; tag:Text} public source S of R {key(id)}} module Supplied {public record R {id:Text; tag:Text} public source S of R {key(id)}} module Need[module P:Contract.Surface] {} create Need[Supplied] as bad"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 277,
            files: &[
                ("/virtual/test.garns", r#"module Contract {public record R {id:Text; tag:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,tag=s.tag}}} module Supplied {public record R {id:Text; tag:Text} public source S of R {key(id)} public contextual view V of R {key(id) select {from S as s show id=s.id,tag=s.tag}}} module Need[module P:Contract.Surface] {} create Need[Supplied] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // CollectionTests.test_multiple_mutation_targets_still_reject_collections
        Case {
            id: 278,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public resource Target of R {identity(id) supplied} public operation write() {effects {remove S,Target}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        // CollectionTests.test_named_and_bare_parameterized_helpers_rejected
        Case {
            id: 279,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public contextual choose(first:Text,second:Text)=first public view V of R {key(id) select {from S as s show id=s.id,name=choose(second="B",first="A")}} }"#),
            ],
            route: Reject,
            codes: &["E_NATIVE_REPORT_UNSUPPORTED", "E_COLLECTION_CALL"],
        },
        Case {
            id: 280,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public policy Allowed(value:Text):true public view V of R {key(id) authority {Allowed} select {from S as s show id=s.id,name=s.name}}}"#),
            ],
            route: Reject,
            codes: &["E_VIEW_CONTEXT", "E_COLLECTION_CALL"],
        },
        Case {
            id: 281,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} requires pure function Allowed(value:Text) : Boolean public view V of R {key(id) authority {Allowed} select {from S as s show id=s.id,name=s.name}}}"#),
            ],
            route: Reject,
            codes: &["E_VIEW_CONTEXT", "E_COLLECTION_CALL"],
        },
        // CollectionTests.test_no_source_or_view_mutations
        Case {
            id: 282,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {new S {id="x",name="y"}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 283,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {set S {name="y"}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 284,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {remove S}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 285,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {upsert S by(id) {id="x",name="y"}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 286,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {patch S {name="y"}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 287,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {new V {id="x",name="y"}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 288,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {set V {name="y"}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 289,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {remove V}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 290,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {upsert V by(id) {id="x",name="y"}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        Case {
            id: 291,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public operation write() {effects {patch V {name="y"}}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_READ_ONLY"],
        },
        // CollectionTests.test_nominal_identity_wrapper_keeps_selected_resource
        Case {
            id: 292,
            files: &[
                ("/virtual/test.garns", r#"module D {public intent Link[target T:resource]:identity[T] public record Row {id:Text} public resource Entity of Row {identity(id) supplied} public record R {id:Link[Entity]} public source S of R {key(id)} public record Other {id:identity[Entity]} public source T of Other {key(id)} public view V of R {key(id) select {from S as s join T as t on s.id == t.id show id=s.id}}} create D as a create D as b"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 293,
            files: &[
                ("/virtual/test.garns", r#"module D {public intent Link[target T:resource]:identity[T] public record Row {id:Text} public resource Entity of Row {identity(id) supplied} public record R {id:Link[Entity]} public source S of R {key(id)} public record Other {id:identity[Entity]} public source T of Other {key(id)} public view V of R {key(id) select {from S as s join T as t on s.id == t.id show id=s.id}}} create D as a create D as b module Uses {public view Bad of a.R {key(id) select {from a.S as s join b.T as t on s.id == t.id show id=s.id}}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        // CollectionTests.test_nonunique_and_conditional_unique_right_rejected
        Case {
            id: 294,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public resource Config of R {identity(id) supplied} public view V of R {key(id) select {from S as s join Config as c on s.name == c.name show id=s.id,name=c.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        Case {
            id: 295,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public resource Config of R {identity(id) supplied unique(name) when false} public view V of R {key(id) select {from S as s join Config as c on s.name == c.name show id=s.id,name=c.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_JOIN"],
        },
        // CollectionTests.test_operation_and_effectful_helper_not_callable_in_view
        Case {
            id: 296,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public operation effect() {returns {true}} public view V of R {key(id) select {from S as s where effect() show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_NATIVE_REPORT_UNSUPPORTED", "E_COLLECTION_CALL"],
        },
        Case {
            id: 297,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public operation effect() {returns {true}} public contextual hidden()=effect() public view V of R {key(id) select {from S as s where hidden() show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_NATIVE_REPORT_UNSUPPORTED", "E_NATIVE_REPORT_UNSUPPORTED", "E_COLLECTION_CALL"],
        },
        // CollectionTests.test_output_key_must_be_preserved
        Case {
            id: 298,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.name,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_KEY_PRESERVATION"],
        },
        // CollectionTests.test_override_cannot_change_keys_or_widen_context
        Case {
            id: 299,
            files: &[
                ("/virtual/test.garns", r#"module Base {public record R {id:Text;tag:Text} public replaceable source S of R {key(id)}} module Child inherits Base {public override source S of R {key(tag)}}"#),
            ],
            route: Reject,
            codes: &["E_OVERRIDE_CONTRACT"],
        },
        Case {
            id: 300,
            files: &[
                ("/virtual/test.garns", r#"module Base {public record R {id:Text} public source S of R {key(id)} public replaceable view V of R {key(id) select {from S as s show id=s.id}}} module Child inherits Base {public override contextual view V of R {key(id) select {from S as s show id=s.id}}}"#),
            ],
            route: Reject,
            codes: &["E_OVERRIDE_CONTRACT"],
        },
        // CollectionTests.test_projection_fields_and_types
        Case {
            id: 301,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_PROJECTION"],
        },
        Case {
            id: 302,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name,extra=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_PROJECTION"],
        },
        Case {
            id: 303,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_PROJECTION"],
        },
        Case {
            id: 304,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=true}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_PROJECTION_TYPE"],
        },
        Case {
            id: 305,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s where s.name show id=s.id,name=s.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_TYPE"],
        },
        // CollectionTests.test_recursive_source_data_only_contract
        Case {
            id: 306,
            files: &[
                ("/virtual/test.garns", r#"module M {public extern context Evidence {allowed:Boolean} public record Nested {e:Evidence} public record Row {id:Text; nested:optional list[Nested]} public source S of Row {key(id)}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_DATA"],
        },
        Case {
            id: 307,
            files: &[
                ("/virtual/test.garns", r#"module M {public extern signature Evidence {function allowed() : Boolean} public record Nested {e:Evidence} public record Row {id:Text; nested:optional list[Nested]} public source S of Row {key(id)}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_DATA"],
        },
        // CollectionTests.test_required_context_port_is_dependency_root
        Case {
            id: 308,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Evidence {allowed:Boolean} requires context Caller:Evidence public contextual view V of R {key(id) depends {S;Caller} authority {Caller.allowed} select {from S as s show id=s.id,name=s.name}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_source_needs_record_and_identity_remains_resource_only
        Case {
            id: 309,
            files: &[
                ("/virtual/test.garns", r#"module M {public source S of Text {key(id)}}"#),
            ],
            route: Reject,
            codes: &["E_TYPE"],
        },
        Case {
            id: 310,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public type Wrong=identity[S]}"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        // CollectionTests.test_source_view_and_typed_ir
        Case {
            id: 311,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name}} public query read() {select {V}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_stable_scalar_and_resource_keys
        Case {
            id: 312,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 313,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Integer; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 314,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Boolean; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 315,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Bytes; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 316,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:ExactNumber; name:Text} public source S of R {key(id)} }"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 317,
            files: &[
                ("/virtual/test.garns", r#"module M {public record Data {id:Text} public resource R of Data {identity(id) supplied} public record Row {id:identity[R]} public source S of Row {key(id)}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_trusted_context_not_an_input
        Case {
            id: 318,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public extern context Caller {allowed:Boolean} public query read(caller:Caller) {select {S}}}"#),
            ],
            route: Reject,
            codes: &["E_HOST_EVIDENCE_INPUT"],
        },
        // CollectionTests.test_unique_right_join_and_resource_identity_projection
        Case {
            id: 319,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public resource Config of R {identity(id) supplied} public record Output {id:identity[Config]; descriptor:R} public view V of Output {key(id) select {from S as s join Config as c on s.id == c.id show id=c,descriptor=s}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // CollectionTests.test_unlowered_data_refinements_are_explicit
        Case {
            id: 320,
            files: &[
                ("/virtual/test.garns", r#"module M {public primitive Count {base Integer; minimum 0} public record R {id:Text; data:Count} public source S of R {key(id)}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_CONTRACT"],
        },
        Case {
            id: 321,
            files: &[
                ("/virtual/test.garns", r#"module M {public enum Choices {a,b} public intent Only:Choices subset {a} public record R {id:Text; data:Only} public source S of R {key(id)}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_CONTRACT"],
        },
        Case {
            id: 322,
            files: &[
                ("/virtual/test.garns", r#"module M {public format Data:Text {max_bytes 4} public record R {id:Text; data:Data} public source S of R {key(id)}}"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_CONTRACT"],
        },
        // CollectionTests.test_unlowered_data_refinements_are_explicit • 15.4
        Case {
            id: 323,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text rule {true}} public source S of R {key(id)} }"#),
            ],
            route: Reviewed { pending: 0, strict_exit: 0 },
            codes: &[],
        },
        // CollectionTests.test_unsupported_view_forms_are_explicit
        Case {
            id: 324,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {S show id=row.id,name=row.name}} }"#),
            ],
            route: Reject,
            codes: &["E_COLLECTION_QUERY"],
        },
        Case {
            id: 325,
            files: &[
                ("/virtual/test.garns", r#"module M {public record R {id:Text; name:Text} public source S of R {key(id)} public view V of R {key(id) select {from S as s show id=s.id,name=s.name bounded 5}} }"#),
            ],
            route: Reject,
            codes: &["E_NATIVE_REPORT_UNSUPPORTED"],
        },
    ]
}
