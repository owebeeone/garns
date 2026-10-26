"""Protocol name scopes are checked without executing or proving protocol behavior."""
import unittest
import test_frontend as fixtures


class ProtocolTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def test_catalogue_resource_scope_and_index(self):
        base = ('module A {public record S {id:Text} public resource R of S {'
                'identity(id) supplied catalogue by_id {domain(id); value row; '
                'membership all; cardinality partial_function}} ')
        self.accepted(base+'public predicate P()=R.by_id["x"].id == "x"}')
        self.rejected(base.replace('domain(id)', 'domain(missing)')+'}', 'E_MEMBER')

    def test_workflow_steps_payload_and_completion(self):
        base = ('module A {requires pure function make(value:Text) returns Text '
                'public record S {id:Text} public resource R of S {identity(id) supplied} '
                'public workflow W(value:Text) {unique_active(value) request_digest exact(value) '
                'step work:Text=make(input.value) complete {let row=new R {id=work.result}; '
                'publish row and workflow_receipt atomically; release active key}} ')
        self.accepted(base+'public operation run(value:Text) {effects {'
                      'let pending=enqueue W {value=input.value}} returns {pending}}}')
        self.rejected(base.replace('make(input.value)', 'missing(input.value)')+'}', 'E_NAME')
        self.rejected(base+'public predicate Leak()=effect_key(work)}', 'E_NAME')

    def test_queue_inspects_transition_branches(self):
        base = ('module A {public enum States {queued,running,failed} public record S '
                '{id:Text status:States error:Text ended_at:Integer} public resource R of S '
                '{identity(id) supplied} public coordination Q for R {request_identity(id) '
                'active_unique(id) when present(id) reclaim {if attempts_remaining {'
                'set queued} else {set failed,error=attempts_exhausted,'
                'ended_at=transaction_time()}}}}')
        self.accepted(base)
        self.rejected(base.replace('error=attempts_exhausted', 'missing=attempts_exhausted'),
                      'E_MEMBER')
        self.rejected(base.replace('set queued', 'set unknown'), 'E_MEMBER')

    def test_contextual_input_parameter_and_enum_call_context(self):
        self.accepted('module A {public enum Action {go,stop} '
                      'public signature Host {method permits(action:Action) returns Boolean} '
                      'public member host:Host public predicate P()=host.permits(go) '
                      'protected contextual key(input:{name:Text})=input.name}')

    def test_typed_host_values_tasks_and_receipts(self):
        self.accepted('module Inputs {public value Seed {validated:Boolean} '
                      'requires value supplied:Seed} module App<value S:Inputs.Seed> {} '
                      'instance app=App<Inputs.supplied>')
        self.accepted('module A {requires task Work(value:Text) unique_active(value) '
                      'public operation run(value:Text) {effects {let receipt=enqueue Work '
                      '{value=input.value}} returns {receipt}}}')
        self.rejected('module A {requires task Work(value:Text) unique_active(missing)}',
                      'E_NAME')
        self.rejected('module A {requires task Work(value:Text) public operation run() '
                      '{effects {enqueue Work {wrong="x"}}}}', 'E_MEMBER')

    def test_universal_role_keeps_reference_and_owner_requirements(self):
        common = ('module A {public record S {id:Text} public resource R of S '
                  '{identity(id) supplied} public record Link {target:identity<R> value:Text} '
                  'public resource L of Link {identity(target) natural}} '
                  'module Need<role Slot:resource.IdentityRole> {} ')
        self.accepted(common+'instance good=Need<A.L.target>')
        self.rejected(common+'instance bad=Need<A.L.value>', 'E_CONSTRAINT')

    def test_host_evidence_is_supplied_not_input_or_constructor(self):
        base = ('module A {public extern signature Evidence {method valid() returns Boolean} '
                'public extern context Caller {proof:Evidence} ')
        self.accepted(base+'requires context trusted:Caller public predicate P()=trusted.proof.valid()}')
        self.rejected(base+'public operation Leak(proof:Evidence) {}}', 'E_HOST_EVIDENCE_INPUT')
        self.rejected(base+'public operation Leak(input:{proof:Evidence}) {}}',
                      'E_HOST_EVIDENCE_INPUT')
        self.rejected(base+'public predicate Forge()=Evidence()}', 'E_HOST_CONSTRUCTION')

    def test_patch_requires_exact_fields_argument_kind(self):
        self.accepted('module A<fields Mutable> {public value Input {changes:Patch<Mutable>}}')
        self.rejected('module A {public value Input {changes:Patch<Text>}}', 'E_ARGUMENT_KIND')

    def test_declared_inverse_stays_in_owning_instance(self):
        common = ('module Family {public record ParentShape {id:Text} public resource Parent '
                  'of ParentShape {identity(id) supplied} public record ChildShape {id:Text '
                  'identity parent:identity<Parent> {inverse children}} public resource Child of '
                  'ChildShape {identity(id) supplied} public predicate P(p:identity<Parent>)='
                  'present(p.children.id)} instance one=Family instance two=Family ')
        self.accepted(common)
        self.rejected(common+'module Leak {public predicate P()=children}', 'E_NAME')
        self.rejected(common.replace('present(p.children.id)', 'present(p.missing.id)'), 'E_MEMBER')

    def test_replacement_filter_and_mapping_binders(self):
        self.accepted('module A {public record S {id:Text} public resource R of S '
                      '{identity(id) supplied} public operation replace_all(values:set<Text>) '
                      '{effects {replace R where row.id == "x" with input.values mapped '
                      '{id=item}}}}')
        self.accepted('module A {public record S {id:Text} public resource R of S '
                      '{identity(id) supplied} public operation remove_all() {effects {'
                      'let saved=R where row.id == "x"; for each item in saved {remove item}}}}')

    def test_required_value_carrier_members_and_default_constraints(self):
        self.accepted('module Inputs {public value Seed {validated:Boolean} '
                      'requires value supplied:Seed} module App<value S:Inputs.Seed> '
                      '{public predicate P()=S.validated} instance app=App<Inputs.supplied>')

    def test_query_row_binds_filter_before_selection(self):
        self.accepted('module A {public record S {id:Text} public resource R of S '
                      '{identity(id) supplied} public query q() {final filter {row.id == "x"} '
                      'select {R as row; show row}}}')

    def test_recursive_document_union_in_supplied_value(self):
        self.accepted('module A {public value Doc=null|Text|list<Doc> '
                      'public value Seed {content:Doc} requires value seed:Seed} '
                      'module Need<value S:A.Seed> {} instance app=Need<A.seed>')
        self.rejected('module Need<type V:list<list<Text>>> {} '
                      'instance wrong=Need<list<list<Integer>>>', 'E_CONSTRAINT')

    def test_projected_union_labels_are_bound_ordering_fields(self):
        self.accepted('module A {public record S {id:Text} public resource R of S '
                      '{identity(id) supplied} public query q() {select {union {'
                      'R show row,kind="one"; R show row,kind="two"} order kind,identity}}}')

    def test_adoption_context_keeps_trust_contract_and_selected_context(self):
        common = ('module Proto {public extern context Shape {flag:Boolean} '
                  'requires context Caller:Shape public profile P<target R:resource> {}} '
                  'module A {public extern context One {flag:Boolean} '
                  'public extern context Two {flag:Boolean} use context One as Caller '
                  'public record S {id:Text} public resource R of S {identity(id) supplied} ')
        self.accepted(common+'adopt R using Proto.P<R> {context Caller=Caller; export none}}')
        self.rejected(common+'adopt R using Proto.P<R> {context Caller=Two; export none}}',
                      'E_CONTEXT_IDENTITY')
        self.rejected(common.replace('extern context Two', 'context Two')+
                      'adopt R using Proto.P<R> {context Caller=Two; export none}}',
                      'E_CONTEXT_TRUST')

    def test_policy_parameter_type_keeps_definition_receiver_instance(self):
        base = ('module Domain {public record S {id:Text} public resource User of S '
                '{identity(id) supplied} public policy Allow(user:identity<User>):true} '
                'instance one=Domain instance two=Domain '
                'module Need<policy P:context(one.User)> {} ')
        self.accepted(base+'instance good=Need<one.Allow>')
        self.rejected(base+'instance wrong=Need<two.Allow>', 'E_CONSTRAINT')

    def test_explicit_closed_world_union_keeps_selected_instances(self):
        common = ('module Refs<type G> {public type Governed=G} '
                  'module Contracts<module W:Refs.Surface> {} '
                  'module Domain<module C:Contracts.Surface> {public record S {id:Text} '
                  'public resource R of S {identity(id) supplied}} assembly World {'
                  'public type Governed=identity<domain.R> instance refs=Refs<Governed> '
                  'instance contracts=Contracts<refs> instance domain=Domain<contracts>} '
                  'instance one=World instance two=World module Need<type T:one.Governed> {} ')
        self.accepted(common+'instance good=Need<one.Governed>')
        self.rejected(common+'instance wrong=Need<two.Governed>', 'E_CONSTRAINT')

    def test_object_effect_roles_are_scoped_external_links(self):
        base = ('module A {public extern resource Object {identity Text} '
                'public record S {id:Text identity original:identity<Object> {} '
                'identity rendered:identity<Object> {optional}} public resource R of S '
                '{identity(id) supplied} public operation clear(row:identity<R>) {effects {'
                'release_objects {row=input.row,roles={original,rendered}}}}}')
        self.accepted(base)
        self.rejected(base.replace('roles={original,rendered}', 'role=missing'), 'E_MEMBER')
        self.rejected(base.replace('roles={original,rendered}', 'role=id'), 'E_OBJECT_ROLE')

    def test_host_evidence_cannot_hide_in_inherited_input_field(self):
        self.rejected('module A {public extern signature Proof {method valid() returns Boolean} '
                      'public trait Hidden {proof:Proof} public record Payload conforms Hidden {} '
                      'public operation leak(payload:Payload) {}}', 'E_HOST_EVIDENCE_INPUT')

    def test_optional_modifier_is_part_of_structural_field_type(self):
        self.accepted('module A {public signature Shape {value:optional<Text>} '
                      'public record R {use Text as value {optional}} '
                      'public resource Row of R {identity(value) supplied} '
                      'public record Checked conforms Shape {use Text as value {optional}}}')
        self.rejected('module A {public signature Shape {value:Text} '
                      'public record Checked conforms Shape {use Text as value {optional}}}',
                      'E_CONFORMANCE')

    def test_optional_context_reference_projection_keeps_row_fields(self):
        self.accepted('module A {public record S {id:Text name:Text} '
                      'public resource User of S {identity(id) supplied} '
                      'public extern context Caller {identity user:identity<User> {optional}} '
                      'public query me() {select {Caller.user with name}}}')

    def test_primitive_base_and_format_codec_are_name_bindings(self):
        self.accepted('module A {public primitive Id {base Integer} '
                      'public signature Codec {method encode(value:Text) returns Bytes} '
                      'public member codec:Codec public format Doc:Text {canonical codec}}')
        self.rejected('module A {public primitive Id {base Missing}}', 'E_NAME')
        self.rejected('module A {public format Doc:Text {canonical Missing}}', 'E_NAME')
