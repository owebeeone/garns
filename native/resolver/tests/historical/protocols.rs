{
    &[
        // ProtocolTests.test_adoption_context_keeps_trust_contract_and_selected_context
        Case {
            id: 1072,
            files: &[
                ("/virtual/test.garns", r#"module Proto {public extern context Shape {flag:Boolean} requires context Caller:Shape public profile P[target R:resource] {}} module A {public extern context One {flag:Boolean} public extern context Two {flag:Boolean} use context One as Caller public record S {id:Text} public resource R of S {identity(id) supplied} adopt R using Proto.P[R] {context Caller=Caller; export none}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1073,
            files: &[
                ("/virtual/test.garns", r#"module Proto {public extern context Shape {flag:Boolean} requires context Caller:Shape public profile P[target R:resource] {}} module A {public extern context One {flag:Boolean} public extern context Two {flag:Boolean} use context One as Caller public record S {id:Text} public resource R of S {identity(id) supplied} adopt R using Proto.P[R] {context Caller=Two; export none}}"#),
            ],
            route: Reject,
            codes: &["E_CONTEXT_IDENTITY"],
        },
        Case {
            id: 1074,
            files: &[
                ("/virtual/test.garns", r#"module Proto {public extern context Shape {flag:Boolean} requires context Caller:Shape public profile P[target R:resource] {}} module A {public extern context One {flag:Boolean} public context Two {flag:Boolean} use context One as Caller public record S {id:Text} public resource R of S {identity(id) supplied} adopt R using Proto.P[R] {context Caller=Two; export none}}"#),
            ],
            route: Reject,
            codes: &["E_CONTEXT_TRUST"],
        },
        // ProtocolTests.test_catalogue_resource_scope_and_index
        Case {
            id: 1075,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied catalogue by_id {domain(id); value row; membership all; cardinality partial_function}} public predicate P()=R.by_id["x"].id == "x"}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1076,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied catalogue by_id {domain(missing); value row; membership all; cardinality partial_function}} }"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // ProtocolTests.test_contextual_input_parameter_and_enum_call_context
        Case {
            id: 1077,
            files: &[
                ("/virtual/test.garns", r#"module A {public enum Action {go,stop} public signature Host {function permits(action:Action) : Boolean} public member host:Host public predicate P()=host.permits(go) protected contextual key(input:{name:Text})=input.name}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ProtocolTests.test_declared_inverse_stays_in_owning_instance
        Case {
            id: 1078,
            files: &[
                ("/virtual/test.garns", "module Family {public record ParentShape {id:Text} public resource Parent of ParentShape {identity(id) supplied} public record ChildShape {id:Text identity parent:identity[Parent] {inverse children}} public resource Child of ChildShape {identity(id) supplied} public predicate P(p:identity[Parent])=present(p.children.id)} create Family as one create Family as two "),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1079,
            files: &[
                ("/virtual/test.garns", r#"module Family {public record ParentShape {id:Text} public resource Parent of ParentShape {identity(id) supplied} public record ChildShape {id:Text identity parent:identity[Parent] {inverse children}} public resource Child of ChildShape {identity(id) supplied} public predicate P(p:identity[Parent])=present(p.children.id)} create Family as one create Family as two module Leak {public predicate P()=children}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 1080,
            files: &[
                ("/virtual/test.garns", "module Family {public record ParentShape {id:Text} public resource Parent of ParentShape {identity(id) supplied} public record ChildShape {id:Text identity parent:identity[Parent] {inverse children}} public resource Child of ChildShape {identity(id) supplied} public predicate P(p:identity[Parent])=present(p.missing.id)} create Family as one create Family as two "),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // ProtocolTests.test_explicit_closed_world_union_keeps_selected_instances
        Case {
            id: 1081,
            files: &[
                ("/virtual/test.garns", r#"module Refs[type G] {public type Governed=G} module Contracts[module W:Refs.Surface] {} module Domain[module C:Contracts.Surface] {public record S {id:Text} public resource R of S {identity(id) supplied}} module World {public type Governed=identity[domain.R] create Refs[Governed] as refs create Contracts[refs] as contracts create Domain[contracts] as domain} create World as one create World as two module Need[type T:one.Governed] {} create Need[one.Governed] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1082,
            files: &[
                ("/virtual/test.garns", r#"module Refs[type G] {public type Governed=G} module Contracts[module W:Refs.Surface] {} module Domain[module C:Contracts.Surface] {public record S {id:Text} public resource R of S {identity(id) supplied}} module World {public type Governed=identity[domain.R] create Refs[Governed] as refs create Contracts[refs] as contracts create Domain[contracts] as domain} create World as one create World as two module Need[type T:one.Governed] {} create Need[two.Governed] as wrong"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // ProtocolTests.test_host_evidence_cannot_hide_in_inherited_input_field
        Case {
            id: 1083,
            files: &[
                ("/virtual/test.garns", r#"module A {public extern signature Proof {function valid() : Boolean} public trait Hidden {proof:Proof} public record Payload conforms Hidden {} public operation leak(payload:Payload) {}}"#),
            ],
            route: Reject,
            codes: &["E_HOST_EVIDENCE_INPUT"],
        },
        // ProtocolTests.test_host_evidence_is_supplied_not_input_or_constructor
        Case {
            id: 1084,
            files: &[
                ("/virtual/test.garns", r#"module A {public extern signature Evidence {function valid() : Boolean} public extern context Caller {proof:Evidence} requires context trusted:Caller public predicate P()=trusted.proof.valid()}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1085,
            files: &[
                ("/virtual/test.garns", r#"module A {public extern signature Evidence {function valid() : Boolean} public extern context Caller {proof:Evidence} public operation Leak(proof:Evidence) {}}"#),
            ],
            route: Reject,
            codes: &["E_HOST_EVIDENCE_INPUT"],
        },
        Case {
            id: 1086,
            files: &[
                ("/virtual/test.garns", r#"module A {public extern signature Evidence {function valid() : Boolean} public extern context Caller {proof:Evidence} public operation Leak(input:{proof:Evidence}) {}}"#),
            ],
            route: Reject,
            codes: &["E_HOST_EVIDENCE_INPUT"],
        },
        Case {
            id: 1087,
            files: &[
                ("/virtual/test.garns", r#"module A {public extern signature Evidence {function valid() : Boolean} public extern context Caller {proof:Evidence} public predicate Forge()=Evidence()}"#),
            ],
            route: Reject,
            codes: &["E_HOST_CONSTRUCTION"],
        },
        // ProtocolTests.test_object_effect_roles_are_scoped_external_links
        Case {
            id: 1088,
            files: &[
                ("/virtual/test.garns", r#"module A {public extern resource Object {identity Text} public record S {id:Text identity original:identity[Object] {} identity rendered:identity[Object] {optional}} public resource R of S {identity(id) supplied} public operation clear(row:identity[R]) {effects {release_objects {row=input.row,roles={original,rendered}}}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1089,
            files: &[
                ("/virtual/test.garns", r#"module A {public extern resource Object {identity Text} public record S {id:Text identity original:identity[Object] {} identity rendered:identity[Object] {optional}} public resource R of S {identity(id) supplied} public operation clear(row:identity[R]) {effects {release_objects {row=input.row,role=missing}}}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 1090,
            files: &[
                ("/virtual/test.garns", r#"module A {public extern resource Object {identity Text} public record S {id:Text identity original:identity[Object] {} identity rendered:identity[Object] {optional}} public resource R of S {identity(id) supplied} public operation clear(row:identity[R]) {effects {release_objects {row=input.row,role=id}}}}"#),
            ],
            route: Reject,
            codes: &["E_OBJECT_ROLE"],
        },
        // ProtocolTests.test_optional_context_reference_projection_keeps_row_fields
        Case {
            id: 1091,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text name:Text} public resource User of S {identity(id) supplied} public extern context Caller {identity user:identity[User] {optional}} public query me() {select {Caller.user with name}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ProtocolTests.test_optional_modifier_is_part_of_structural_field_type
        Case {
            id: 1092,
            files: &[
                ("/virtual/test.garns", r#"module A {public signature Shape {value:optional[Text]} public record R {use Text as value {optional}} public resource Row of R {identity(value) supplied} public record Checked conforms Shape {use Text as value {optional}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1093,
            files: &[
                ("/virtual/test.garns", r#"module A {public signature Shape {value:Text} public record Checked conforms Shape {use Text as value {optional}}}"#),
            ],
            route: Reject,
            codes: &["E_CONFORMANCE"],
        },
        // ProtocolTests.test_patch_requires_exact_fields_argument_kind
        Case {
            id: 1094,
            files: &[
                ("/virtual/test.garns", r#"module A[fields Mutable] {public value Input {changes:Patch[Mutable]}}"#),
            ],
            route: Open,
            codes: &[],
        },
        Case {
            id: 1095,
            files: &[
                ("/virtual/test.garns", r#"module A {public value Input {changes:Patch[Text]}}"#),
            ],
            route: Reject,
            codes: &["E_ARGUMENT_KIND"],
        },
        // ProtocolTests.test_policy_parameter_type_keeps_definition_receiver_instance
        Case {
            id: 1096,
            files: &[
                ("/virtual/test.garns", r#"module Domain {public record S {id:Text} public resource User of S {identity(id) supplied} public policy Allow(user:identity[User]):true} create Domain as one create Domain as two module Need[policy P:context(one.User)] {} create Need[one.Allow] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1097,
            files: &[
                ("/virtual/test.garns", r#"module Domain {public record S {id:Text} public resource User of S {identity(id) supplied} public policy Allow(user:identity[User]):true} create Domain as one create Domain as two module Need[policy P:context(one.User)] {} create Need[two.Allow] as wrong"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // ProtocolTests.test_primitive_base_and_format_codec_are_name_bindings
        Case {
            id: 1098,
            files: &[
                ("/virtual/test.garns", r#"module A {public primitive Id {base Integer} public signature Codec {function encode(value:Text) : Bytes} public member codec:Codec public format Doc:Text {canonical codec}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1099,
            files: &[
                ("/virtual/test.garns", r#"module A {public primitive Id {base Missing}}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 1100,
            files: &[
                ("/virtual/test.garns", r#"module A {public format Doc:Text {canonical Missing}}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // ProtocolTests.test_projected_union_labels_are_bound_ordering_fields
        Case {
            id: 1101,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public query q() {select {union {R show row,kind="one"; R show row,kind="two"} order kind,identity}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ProtocolTests.test_query_row_binds_filter_before_selection
        Case {
            id: 1102,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public query q() {final filter {row.id == "x"} select {R as row show row}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ProtocolTests.test_queue_inspects_transition_branches
        Case {
            id: 1103,
            files: &[
                ("/virtual/test.garns", r#"module A {public enum States {queued,running,failed} public record S {id:Text status:States error:Text ended_at:Integer} public resource R of S {identity(id) supplied} public coordination Q for R {request_identity(id) active_unique(id) when present(id) reclaim {if attempts_remaining {set queued} else {set failed,error=attempts_exhausted,ended_at=transaction_time()}}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1104,
            files: &[
                ("/virtual/test.garns", r#"module A {public enum States {queued,running,failed} public record S {id:Text status:States error:Text ended_at:Integer} public resource R of S {identity(id) supplied} public coordination Q for R {request_identity(id) active_unique(id) when present(id) reclaim {if attempts_remaining {set queued} else {set failed,missing=attempts_exhausted,ended_at=transaction_time()}}}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        Case {
            id: 1105,
            files: &[
                ("/virtual/test.garns", r#"module A {public enum States {queued,running,failed} public record S {id:Text status:States error:Text ended_at:Integer} public resource R of S {identity(id) supplied} public coordination Q for R {request_identity(id) active_unique(id) when present(id) reclaim {if attempts_remaining {set unknown} else {set failed,error=attempts_exhausted,ended_at=transaction_time()}}}}"#),
            ],
            route: Reject,
            codes: &["E_MEMBER"],
        },
        // ProtocolTests.test_recursive_document_union_in_supplied_value • 82.1
        Case {
            id: 1106,
            files: &[
                ("/virtual/test.garns", r#"module A {public value Doc=null|Text|list[Doc] public value Seed {content:Doc} requires value seed:Seed} module Need[value S:A.Seed] {} create Need[A.seed] as app"#),
            ],
            route: Reviewed { pending: 0, strict_exit: 1 },
            codes: &["E_CONSTRAINT"],
        },
        // ProtocolTests.test_recursive_document_union_in_supplied_value
        Case {
            id: 1107,
            files: &[
                ("/virtual/test.garns", r#"module Need[type V:list[list[Text]]] {} create Need[list[list[Integer]]] as wrong"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // ProtocolTests.test_replacement_filter_and_mapping_binders
        Case {
            id: 1108,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public operation replace_all(values:set[Text]) {effects {replace R where row.id == "x" with input.values mapped {id=item}}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1109,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public operation remove_all() {effects {let saved=R where row.id == "x"; for each item in saved {remove item}}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        // ProtocolTests.test_required_value_carrier_members_and_default_constraints • 84.1
        Case {
            id: 1110,
            files: &[
                ("/virtual/test.garns", r#"module Inputs {public value Seed {validated:Boolean} requires value supplied:Seed} module App[value S:Inputs.Seed] {public predicate P()=S.validated} create App[Inputs.supplied] as app"#),
            ],
            route: Reviewed { pending: 0, strict_exit: 1 },
            codes: &["E_CONSTRAINT"],
        },
        // ProtocolTests.test_typed_host_values_tasks_and_receipts • 85.1
        Case {
            id: 1111,
            files: &[
                ("/virtual/test.garns", r#"module Inputs {public value Seed {validated:Boolean} requires value supplied:Seed} module App[value S:Inputs.Seed] {} create App[Inputs.supplied] as app"#),
            ],
            route: Reviewed { pending: 0, strict_exit: 1 },
            codes: &["E_CONSTRAINT"],
        },
        // ProtocolTests.test_typed_host_values_tasks_and_receipts
        Case {
            id: 1112,
            files: &[
                ("/virtual/test.garns", r#"module A {requires task Work(value:Text) unique_active(value) public operation run(value:Text) {effects {let receipt=enqueue Work {value=input.value}} returns {receipt}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1113,
            files: &[
                ("/virtual/test.garns", r#"module A {requires task Work(value:Text) unique_active(missing)}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 1114,
            files: &[
                ("/virtual/test.garns", r#"module A {requires task Work(value:Text) public operation run() {effects {enqueue Work {wrong="x"}}}}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        // ProtocolTests.test_universal_role_keeps_reference_and_owner_requirements
        Case {
            id: 1115,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public record Link {target:identity[R] value:Text} public resource L of Link {identity(target) natural}} module Need[role Slot:resource.IdentityRole] {} create Need[A.L.target] as good"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1116,
            files: &[
                ("/virtual/test.garns", r#"module A {public record S {id:Text} public resource R of S {identity(id) supplied} public record Link {target:identity[R] value:Text} public resource L of Link {identity(target) natural}} module Need[role Slot:resource.IdentityRole] {} create Need[A.L.value] as bad"#),
            ],
            route: Reject,
            codes: &["E_CONSTRAINT"],
        },
        // ProtocolTests.test_workflow_steps_payload_and_completion
        Case {
            id: 1117,
            files: &[
                ("/virtual/test.garns", r#"module A {requires pure function make(value:Text) : Text public record S {id:Text} public resource R of S {identity(id) supplied} public workflow W(value:Text) {unique_active(value) request_digest exact(value) step work:Text=make(input.value) complete {let row=new R {id=work.result}; publish row and workflow_receipt atomically; release active key}} public operation run(value:Text) {effects {let pending=enqueue W {value=input.value}} returns {pending}}}"#),
            ],
            route: Complete,
            codes: &[],
        },
        Case {
            id: 1118,
            files: &[
                ("/virtual/test.garns", r#"module A {requires pure function make(value:Text) : Text public record S {id:Text} public resource R of S {identity(id) supplied} public workflow W(value:Text) {unique_active(value) request_digest exact(value) step work:Text=missing(input.value) complete {let row=new R {id=work.result}; publish row and workflow_receipt atomically; release active key}} }"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
        Case {
            id: 1119,
            files: &[
                ("/virtual/test.garns", r#"module A {requires pure function make(value:Text) : Text public record S {id:Text} public resource R of S {identity(id) supplied} public workflow W(value:Text) {unique_active(value) request_digest exact(value) step work:Text=make(input.value) complete {let row=new R {id=work.result}; publish row and workflow_receipt atomically; release active key}} public predicate Leak()=effect_key(work)}"#),
            ],
            route: Reject,
            codes: &["E_NAME"],
        },
    ]
}
