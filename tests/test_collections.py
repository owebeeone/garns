"""Typed read-only relations, exact selected keys and dependency closure regressions."""
import unittest

import legacy_resolution as fixtures
import test_native_collections as native


class CollectionTests(unittest.TestCase):
    resolve = fixtures.FrontendTests.resolve
    accepted = fixtures.FrontendTests.accepted
    rejected = fixtures.FrontendTests.rejected

    source = native.CollectionTests.source

    view = native.CollectionTests.view

    def test_source_view_and_typed_ir(self):
        _, report = self.accepted(self.source()+self.view()+'public query read() {select {V}}}')
        source, view = report['relation_checks']
        self.assertTrue(source['provider']['binding_required'])
        self.assertEqual(view['query']['projection'][0]['expression']['kind'], 'member')
        self.assertEqual(view['query']['projection'][0]['expression']['value_type']['name'], 'Text')
        self.assertEqual(view['dependency_closure'][0]['root']['name'], 'S')
        self.assertTrue(view['fully_instantiated'])

    def test_invalid_keys(self):
        for field in ['Float64', 'optional Text', 'list[Text]', 'set[Text]']:
            with self.subTest(field=field):
                self.rejected(self.source(field)+'}', 'E_COLLECTION_KEY')
        self.rejected(self.source().replace('key(id)', 'key(id,id)')+'}', 'E_COLLECTION_KEY')
        self.rejected(self.source().replace('key(id)', 'key(missing)')+'}', 'E_MEMBER')

    def test_source_needs_record_and_identity_remains_resource_only(self):
        self.rejected('module M {public source S of Text {key(id)}}', 'E_COLLECTION_SHAPE')
        self.rejected(self.source()+'public type Wrong=identity[S]}', 'E_ARGUMENT_KIND')

    def test_unique_right_join_and_resource_identity_projection(self):
        source = (self.source()+'public resource Config of R {identity(id) supplied} public record Output {id:identity[Config]; descriptor:R} public view V of Output {key(id) select {from S as s join Config as c on s.id == c.id show id=c,descriptor=s}}}')
        _, report = self.accepted(source)
        view = report['relation_checks'][-1]
        self.assertTrue(view['query']['joins'][0]['left_unique'])
        self.assertEqual(view['query']['key_preservation'][0]['path'], ['@identity'])

    def test_nonunique_and_conditional_unique_right_rejected(self):
        for key in ['identity(id) supplied', 'identity(id) supplied unique(name) when false']:
            self.rejected(self.source()+'public resource Config of R {'+key+'} '+self.view(
                query='from S as s join Config as c on s.name == c.name '
                      'show id=s.id,name=c.name')+'}', 'E_COLLECTION_JOIN_UNIQUE')

    def test_join_requires_full_composite_key(self):
        source = (self.source()+'public resource Config of R {identity(id,name) supplied} ')
        self.rejected(source+self.view(query='from S as s join Config as c on s.id == c.id '
                      'show id=s.id,name=c.name')+'}', 'E_COLLECTION_JOIN_UNIQUE')
        self.accepted(source+self.view(query='from S as s join Config as c '
                      'on s.id == c.id and s.name == c.name show id=s.id,name=c.name')+'}')

    def test_join_nominal_and_selected_identity_types(self):
        self.rejected('module M {public intent A:Text public intent B:Text '
                      'public record RA {id:A} public record RB {id:B} '
                      'public source S of RA {key(id)} public source T of RB {key(id)} '
                      'public view V of RA {key(id) select {from S as s '
                      'join T as t on s.id == t.id show id=s.id}}}', 'E_COLLECTION_JOIN_TYPE')
        source = ('module Data {public record R {id:Text} public resource Entity of R {identity(id) supplied} public record Row {id:identity[Entity]} public source S of Row {key(id)}} create Data as a create Data as b module M {public view V of a.Row {key(id) select {from a.S as a join b.S as b on a.id == b.id show id=a.id}}}')
        self.rejected(source, 'E_COLLECTION_JOIN_TYPE')

    def test_join_predicate_and_alias_rejections(self):
        for condition in ['s.id != t.id', 's.id == t.id or s.name == t.name', 's.id == s.id']:
            self.rejected(self.source()+self.view(query='from S as s join S as t on '+
                          condition+' show id=s.id,name=s.name')+'}', 'E_COLLECTION_JOIN')
        self.rejected(self.source()+self.view(query='from S as s join S as s on s.id == s.id '
                      'show id=s.id,name=s.name')+'}', 'E_COLLECTION_ALIAS')

    def test_context_and_policy_dependency_inference(self):
        prefix = self.source()+'public extern context Caller {allowed:Boolean} '
        suffix = ('public policy Allowed:Caller.allowed '
                  'public contextual view V of R {key(id) depends {S;Caller} authority {Allowed} '
                  'select {from S as s show id=s.id,name=s.name}}}')
        _, report = self.accepted(prefix+suffix)
        roots = {d['root']['name'] for d in report['relation_checks'][-1]['dependency_closure']}
        self.assertEqual(roots, {'S', 'Caller'})
        self.assertEqual(report['relation_checks'][-1]['helpers'][0]['body']['kind'], 'member')
        self.rejected(prefix+suffix.replace('contextual view', 'view'), 'E_VIEW_CONTEXT')
        self.rejected(prefix+suffix.replace('depends {S;Caller}', 'depends {S}'),
                      'E_DEPENDS_MISSING')

    def test_required_context_port_is_dependency_root(self):
        _, report = self.accepted(self.source()+'public extern context Evidence {allowed:Boolean} '
            'requires context Caller:Evidence public contextual view V of R {key(id) '
            'depends {S;Caller} authority {Caller.allowed} '
            'select {from S as s show id=s.id,name=s.name}}}')
        roots = {d['root']['name'] for d in report['relation_checks'][-1]['dependency_closure']}
        self.assertEqual(roots, {'S', 'Caller'})

    def test_literal_and_builtin_contracts(self):
        for invocation in ['present()', 'matches(true,"a")', 'trim(true)', 'transaction_time()']:
            self.rejected(self.source()+self.view(query='from S as s where '+invocation+
                          ' show id=s.id,name=s.name')+'}', 'E_COLLECTION_CALL')
        source = (self.source()+'public record Output {id:Text; values:list[Text]} public view V of Output {key(id) select {from S as s show id=s.id,values=["a",true]}}}')
        self.rejected(source, 'E_COLLECTION_TYPE')
        self.accepted(source.replace('["a",true]', '["a","b"]'))

    def test_nominal_identity_wrapper_keeps_selected_resource(self):
        source = ('module D {public intent Link[target T:resource]:identity[T] public record Row {id:Text} public resource Entity of Row {identity(id) supplied} public record R {id:Link[Entity]} public source S of R {key(id)} public record Other {id:identity[Entity]} public source T of Other {key(id)} public view V of R {key(id) select {from S as s join T as t on s.id == t.id show id=s.id}}} create D as a create D as b')
        self.accepted(source)
        self.rejected(source+' module Uses {public view Bad of a.R {key(id) '
                      'select {from a.S as s join b.T as t on s.id == t.id show id=s.id}}}',
                      'E_COLLECTION_JOIN_TYPE')

    def test_inherited_read_keeps_selected_relation_instance_and_interned_refs(self):
        _, report = self.accepted(self.source()+self.view()+'} module Child inherits M {public query read() {select {V}}} create Child as one create Child as two')
        reads = [entry for entry in report['read_dependencies'] if entry['read']['instance']]
        self.assertEqual(len(reads), 2)
        for read in reads:
            roots = read['dependency_closure']
            self.assertEqual({tuple(item['root']['instance']) for item in roots},
                             {tuple(read['read']['instance'])})
        references = report['relation_references']
        for reference in references.values():
            links = [*reference.get('arguments', []), *reference.get('bindings', {}).values()]
            if reference.get('role_owner'):
                links.append(reference['role_owner'])
            self.assertTrue(all(link in references for link in links))

    def test_generic_obligations_are_not_concrete_ir(self):
        _, report = self.accepted('module M[type T] {public record R {id:T} public source S of R {key(id)}} create M[Text] as selected')
        self.assertTrue(report['dependent_obligations'])
        self.assertTrue(report['relation_checks'])
        self.assertTrue(all(r['relation']['instance'] for r in report['relation_checks']))

    def test_unsupported_view_forms_are_explicit(self):
        self.rejected(self.source()+self.view(query='S show id=row.id,name=row.name')+'}',
                      'E_COLLECTION_QUERY')
        self.rejected(self.source()+self.view(query='from S as s show id=s.id,name=s.name '
                      'bounded 5')+'}', 'E_COLLECTION_QUERY')

    def test_unlowered_data_refinements_are_explicit(self):
        for declaration, field in [
                ('public primitive Count {base Integer; minimum 0}', 'Count'),
                ('public enum Choices {a,b} public intent Only:Choices subset {a}', 'Only'),
                ('public format Data:Text {max_bytes 4}', 'Data')]:
            self.rejected('module M {'+declaration+' public record R {id:Text; data:'+field+'} '
                          'public source S of R {key(id)}}', 'E_COLLECTION_CONTRACT')
        self.rejected(self.source().replace('name:Text}', 'name:Text rule {true}}')+'}',
                      'E_COLLECTION_CONTRACT')


if __name__ == '__main__':
    unittest.main()
