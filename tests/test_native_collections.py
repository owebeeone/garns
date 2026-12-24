"""Typed read-only relations, exact selected keys and dependency closure regressions."""
import unittest

import test_frontend as fixtures


class CollectionTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    def source(self, field='Text'):
        return ('module M {public record R {id:'+field+'; name:Text} '
                'public source S of R {key(id)} ')

    def view(self, extra='', query='from S as s show id=s.id,name=s.name'):
        return 'public '+extra+'view V of R {key(id) select {'+query+'}} '

    def test_unique_right_join_and_resource_identity_projection(self):
        source = (self.source() + 'public resource Config of R {identity(id) supplied} '
                  'public record Output {id:identity[Config]; descriptor:R} '
                  'public view V of Output {key(id) select {from S as s join Config as c '
                  'on s.id == c.id show id=c,descriptor=s}}}')
        _, report = self.accepted(source)
        rows = {row['relation']['name']: row for row in report['relation_checks']}
        self.assertEqual(rows['V']['keys'], [['key', '(', 'id', ')']])
        self.assertEqual(rows['V']['row_type']['name'], 'Output')
        self.assertEqual(rows['Config']['keys'], [['identity', '(', 'id', ')', 'supplied']])
        selected = source + (' world App {public create M as data} create App as app '
                             'build mainBuild {world app}')
        result = self.resolve(selected)[0].analyze('/virtual/test.garns')
        self.assertEqual(result['diagnostics'], [])
        view, = [r for r in result['relation_checks'] if r['relation']['name'] == 'V']
        self.assertEqual(view['keys'], rows['V']['keys'])
        contract, = view['data_contracts']
        self.assertEqual([f['name'] for f in contract['fields']], ['id', 'descriptor'])
        # A unique right key alone cannot make c a key for the result.
        self.rejected(source.replace('s.id == c.id', 's.name == c.id'),
                      'E_COLLECTION_KEY_PRESERVATION')

    def test_nonunique_and_conditional_unique_right_rejected(self):
        query = self.view(query='from S as s join Config as c on s.name == c.name '
                          'show id=s.id,name=c.name')
        for suffix in ('', ' unique(name) when false'):
            with self.subTest(suffix=suffix):
                self.rejected(self.source() + 'public resource Config of R {identity(id) supplied'
                              + suffix + '} ' + query + '}', 'E_COLLECTION_JOIN', 'unconditional')
        self.accepted(self.source() + 'public resource Config of R {identity(id) supplied '
                      'unique(name)} ' + query + '}')

    def test_join_requires_full_composite_key(self):
        prefix = self.source() + 'public resource Config of R {identity(id,name) supplied} '
        def program(condition):
            return prefix + self.view(query='from S as s join Config as c on ' + condition +
                                      ' show id=s.id,name=c.name') + '}'
        for part in ('s.id == c.id', 's.name == c.name'):
            self.rejected(program(part), 'E_COLLECTION_JOIN', 'complete')
        self.accepted(program('s.id == c.id and s.name == c.name'))

    def test_default_row_alias(self):
        self.accepted(self.source()+self.view(query='from S show id=row.id,name=row.name')+'}')

    def test_stable_scalar_and_resource_keys(self):
        for scalar in ['Text', 'Integer', 'Boolean', 'Bytes', 'ExactNumber']:
            with self.subTest(scalar=scalar):
                self.accepted(self.source(scalar)+'}')
        self.accepted('module M {public record Data {id:Text} public resource R of Data {identity(id) supplied} public record Row {id:identity[R]} public source S of Row {key(id)}}')

    def test_recursive_source_data_only_contract(self):
        for contract in ['extern context Evidence {allowed:Boolean}',
                         'extern signature Evidence {function allowed() : Boolean}']:
            with self.subTest(contract=contract):
                self.rejected('module M {public '+contract+' public record Nested {e:Evidence} public record Row {id:Text; nested:optional list[Nested]} public source S of Row {key(id)}}', 'E_COLLECTION_DATA')

    def test_projection_fields_and_types(self):
        for query in ['from S as s show id=s.id',
                      'from S as s show id=s.id,name=s.name,extra=s.name',
                      'from S as s show id=s.id,id=s.id,name=s.name']:
            self.rejected(self.source()+self.view(query=query)+'}', 'E_COLLECTION_PROJECTION')
        self.rejected(self.source()+self.view(query='from S as s show id=s.id,name=true')+'}',
                      'E_COLLECTION_PROJECTION_TYPE')
        self.rejected(self.source()+self.view(query='from S as s where s.name show '
                      'id=s.id,name=s.name')+'}', 'E_COLLECTION_TYPE')

    def test_output_key_must_be_preserved(self):
        self.rejected(self.source()+self.view(query='from S as s show id=s.name,name=s.name')+'}',
                      'E_COLLECTION_KEY_PRESERVATION')

    def test_depends_transitive_cover_and_extra_roots(self):
        source = self.source()+self.view()+'public source Extra of R {key(id)} '
        self.accepted(source+'public query read() {depends {V;Extra} select {V}}}')
        self.rejected(source+'public query read() {depends {Extra} select {V}}}',
                      'E_DEPENDS_MISSING')
        self.rejected(source+'public query read() {depends {R} select {V}}}', 'E_DEPENDS_ROOT')

    def test_trusted_context_not_an_input(self):
        self.rejected(self.source()+'public extern context Caller {allowed:Boolean} '
                      'public query read(caller:Caller) {select {S}}}', 'E_HOST_EVIDENCE_INPUT')

    def test_dependency_cycles(self):
        self.rejected(self.source()+self.view(query='from Other as s show id=s.id,name=s.name')+
                      'public view Other of R {key(id) select {from V as s '
                      'show id=s.id,name=s.name}}}', 'E_COLLECTION_CYCLE')

    def test_no_source_or_view_mutations(self):
        for target in ['S', 'V']:
            for effect in ['new '+target+' {id="x",name="y"}',
                           'set '+target+' {name="y"}', 'remove '+target,
                           'upsert '+target+' by(id) {id="x",name="y"}',
                           'patch '+target+' {name="y"}']:
                with self.subTest(effect=effect):
                    self.rejected(self.source()+self.view()+
                                  'public operation write() {effects {'+effect+'}}}',
                                  'E_COLLECTION_READ_ONLY')

    def test_operation_and_effectful_helper_not_callable_in_view(self):
        prefix = self.source()+'public operation effect() {returns {true}} '
        self.rejected(prefix+self.view(query='from S as s where effect() '
                      'show id=s.id,name=s.name')+'}', 'E_COLLECTION_CALL')
        self.rejected(prefix+'public contextual hidden()=effect() '+self.view(
                      query='from S as s where hidden() show id=s.id,name=s.name')+'}',
                      'E_COLLECTION_CALL')

    def test_live_collection_reads_require_bound(self):
        self.rejected(self.source()+'public question read() {select {S}}}',
                      'E_COLLECTION_LIVE_BOUND')
        self.accepted(self.source()+'public question read() {select {S bounded 10}}}')
        for composite in ['union {S bounded 5; S}', 'first_of {S bounded 5; S}']:
            self.rejected(self.source()+'public question read() {select {'+composite+'}}}',
                          'E_COLLECTION_LIVE_BOUND')

    def test_named_and_bare_parameterized_helpers_rejected(self):
        prefix = self.source()+'public contextual choose(first:Text,second:Text)=first '
        self.rejected(prefix+self.view(query='from S as s show id=s.id,'
                      'name=choose(second="B",first="A")')+'}', 'E_COLLECTION_CALL')
        for helper in ['public policy Allowed(value:Text):true',
                       'requires pure function Allowed(value:Text) : Boolean']:
            self.rejected(self.source()+helper+' public view V of R {key(id) authority {Allowed} '
                          'select {from S as s show id=s.id,name=s.name}}}', 'E_COLLECTION_CALL')

    def test_generic_specialization_and_import_alias_identity(self):
        _, report = self.accepted({
            'a.garns': ('export module F[type T]; specialize module F[Text] {public record R {id:Text} public source S of R {key(id)}} create F[Text] as one create F[Text] as two export one as First, one as Again, two as Second'),
            'b.garns': ('import "a.garns" as a select {First as X,Again as Y,Second as Z} '
                        'module M {public query read() {depends {Y.S} select {X.S}}}')})
        selected = [r['relation']['instance'] for r in report['relation_checks']
                    if r['relation']['instance']]
        self.assertEqual(len({tuple(item) for item in selected}), 2)

    def test_module_surface_keys_and_context_effect_contracts(self):
        shape = 'public record R {id:Text; tag:Text} '
        common = ('module Contract {'+shape+'public source S of R {key(id)}} '
                  'module Supplied {'+shape+'public source S of R {key(tag)}} module Need[module P:Contract.Surface] {} create Need[Supplied] as bad')
        self.rejected(common, 'E_CONSTRAINT')
        self.accepted(common.replace('key(tag)', 'key(id)'))
        view = ('public source S of R {key(id)} public view V of R {key(id) '
                'select {from S as s show id=s.id,tag=s.tag}}')
        common = ('module Contract {'+shape+view+'} module Supplied {'+shape+
                  view.replace('public view', 'public contextual view')+'} module Need[module P:Contract.Surface] {} create Need[Supplied] as bad')
        self.rejected(common, 'E_CONSTRAINT')

    def test_override_cannot_change_keys_or_widen_context(self):
        source = ('module Base {public record R {id:Text;tag:Text} '
                  'public replaceable source S of R {key(id)}} module Child inherits Base '
                  '{public override source S of R {key(tag)}}')
        self.rejected(source, 'E_OVERRIDE_CONTRACT')
        view = ('module Base {public record R {id:Text} public source S of R {key(id)} '
                'public replaceable view V of R {key(id) select {from S as s show id=s.id}}} '
                'module Child inherits Base {public override contextual view V of R '
                '{key(id) select {from S as s show id=s.id}}}')
        self.rejected(view, 'E_OVERRIDE_CONTRACT')

    def test_multiple_mutation_targets_still_reject_collections(self):
        self.rejected(self.source()+'public resource Target of R {identity(id) supplied} '
                      'public operation write() {effects {remove S,Target}}}',
                      'E_COLLECTION_READ_ONLY')

    def test_collection_key_cannot_navigate_resource_state(self):
        self.rejected('module M {public record R {id:Text; mutable:Text} public resource Target of R {identity(id) supplied} public record Row {owner:identity[Target]} public source S of Row {key(owner.mutable)}}', 'E_COLLECTION_KEY')
