"""Fixed selected contracts, independent of the Python semantic frontend."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import _garns_native as native

HERE = Path(__file__).resolve().parent
ROOT = ' create App as app build mainBuild {world app}'
DATA = ('module Data[type T] {public record Row {id:T} '
        'public resource Rows of Row {identity(id) supplied}} ')
DEPLOY = ('deployment mainDeployment {create App as application world application '
          'store main=backend("postgresql","18") import "names.garns" as m select {Names}}')
MAPPING = 'export renamer Names {proposal "review.garns"}'


def snapshot(text, *others):
    return native.parse_application_documents([('main.garns', text), *others])


def selected(text, *others):
    return snapshot(text, *others).analyze('main.garns')


def codes(report):
    return [d['code'] for d in report['diagnostics']]


class NativeSelected(unittest.TestCase):
    def test_dependent_base_replays_once_bound(self):
        for definitions, base in [
            ('module A[type T] {public type P=T} alias Base[type V]=A[V]', 'Base[U]'),
            ('module Outer[type T] {public module Mid {public type P=T}}', 'Outer[U].Mid'),
        ]:
            for member in ['P', 'Missing']:
                source = (definitions + ' module B[type U] inherits ' + base +
                          ' {public type X=' + member + '}')
                doc = snapshot(source)
                self.assertEqual(doc.check()['exit_code'], 0)
                self.assertEqual(doc.check(True)['exit_code'], 3)
                self.assertIn('base', [o['role'] for o in doc.check()['dependent_obligations']])
                doc = snapshot(source + ' world App {create B[Text] as t create B[Integer] as i}' + ROOT)
                report = doc.analyze('main.garns')
                if member == 'Missing':
                    self.assertIn('E_NAME', codes(report))
                    self.assertFalse(doc.check()['passed'])
                else:
                    self.assertEqual(report['exit_code'], 0, report['diagnostics'])
                    self.assertCountEqual([d['resolved']['target']['name']
                                           for d in report['declarations'] if d['name'] == 'X'],
                                          ['Text', 'Integer'])
                    self.assertTrue(doc.check()['passed'])
                    self.assertEqual(report, doc.analyze('main.garns'))

    def test_both_targets_and_each_alone(self):
        source = (HERE / 'analysis_fixtures/main.garns').read_text()
        definitions, build, deployment = source.strip().rsplit('\n', 2)
        for roots, expected in [
                ([build], ['mainBuild']), ([deployment], ['mainDeployment']),
                ([build, deployment], ['mainBuild', 'mainDeployment'])]:
            doc = snapshot('\n'.join([definitions, *roots]))
            report = doc.analyze('main.garns')
            self.assertEqual(report, doc.analyze('main.garns'))
            self.assertEqual((report['exit_code'], report['complete'], report['coverage_complete']),
                             (0, True, True))
            targets = report['analysis_targets']
            self.assertEqual([t['name'] for t in targets], expected)
            self.assertEqual([t['worlds'][0]['path'] for t in targets],
                             [[name, 'application'] for name in expected])
            self.assertEqual(len({t['worlds'][0]['reference_id'] for t in targets}), len(expected))
            self.assertEqual([(item['selection']['path'], item['accessed_targets'])
                              for item in report['reference_inventory']],
                             [([name, 'application', 'data', relation], [name])
                              for name in expected for relation in ('Rows', 'Input')])
            self.assertEqual({item['data_contracts'][0]['fields'][0]['value_type']['name']
                              for item in report['relation_checks']}, {'Text'})

    def test_library_and_selected_are_separate(self):
        doc = snapshot('module Bad {type Item=Missing} world App {}' + ROOT)
        self.assertEqual(codes(doc.check()), ['E_NAME'])
        self.assertEqual(doc.analyze('main.garns')['exit_code'], 0)
        self.assertEqual(codes(doc.check()), ['E_NAME'])

    def test_shared_world_and_local_discovery(self):
        other = ('lib.garns', 'world App {} export create App as app export build Api {world app}')
        source = ('import "lib.garns" as lib select {Api as mainBuild, app} '
                  'deployment Base {world app} deployment mainDeployment extends Base {}')
        report = selected(source, other)
        self.assertEqual(report['exit_code'], 0, report['diagnostics'])
        first, second = report['analysis_targets']
        self.assertEqual(first['worlds'], second['worlds'])
        self.assertEqual(codes(selected('import "lib.garns" as lib',
                                        ('lib.garns', 'export build mainBuild {}'))),
                         ['E_ANALYZE_NO_TARGET'])

    def test_failed_selection_never_claims_coverage(self):
        for source, code in [
            ('module Other {}', 'E_ANALYZE_NO_TARGET'),
            ('module mainBuild {}', 'E_ANALYZE_TARGET_KIND'),
            ('build mainBuild {}', 'E_ANALYZE_NO_WORLD'),
            ('build mainBuild[type T] {}', 'E_ANALYZE_UNBOUND'),
            ('world App {} build mainBuild {world App}', 'E_WORLD_INCOMPLETE'),
            ('world App {record R {id:Missing}}' + ROOT, 'E_NAME'),
            ('module Broken {type Bad=Missing} create Broken as bad '
             'world App {shared inherit bad}' + ROOT, 'E_NAME'),
            ('world App {requires pure function bad(x:Missing):Missing}' + ROOT, 'E_NAME'),
            ('world App {resource R {identity Missing}}' + ROOT, 'E_NAME'),
            ('world App {query read() {depends {Missing} select {Missing}}}' + ROOT, 'E_NAME'),
        ]:
            with self.subTest(source=source):
                report = selected(source)
                self.assertIn(code, codes(report))
                self.assertEqual(report['exit_code'], 1)
                self.assertFalse(report['complete'] or report['coverage_complete'])
                self.assertEqual(report['coverage_status'], 'blocked_by_incomplete_analysis')
                self.assertEqual(report['reference_groups'], [])
                self.assertEqual(report['renamer_proposals'], [])
        mixed = selected('module mainBuild {} deployment mainDeployment {}')
        self.assertEqual(codes(mixed), ['E_ANALYZE_TARGET_KIND', 'E_ANALYZE_NO_WORLD'])

    def test_alias_and_target_isolation(self):
        source = (DATA + 'world App {create Data[Text] as one create Data[Text] as two '
                  'alias one as same query read() {select {same.Rows}}}' + ROOT)
        report = selected(source)
        self.assertTrue(report['complete'])
        self.assertEqual(report['exit_code'], 1)
        self.assertEqual([i['accessed'] for i in report['reference_inventory']], [True, False])
        self.assertEqual(report['reference_groups'][0]['occurrences'][0]['selection']['path'],
                         ['app', 'two', 'Rows'])
        report = selected(DATA + 'create Data[Text] as d world App {shared inherit d} '
                          'world Other {shared inherit d query read() {select {Rows}}} '
                          'create Other as other deployment mainDeployment {world other}' + ROOT)
        self.assertEqual(report['reference_inventory'][0]['accessed_targets'], ['mainDeployment'])
        self.assertEqual(report['reference_groups'][0]['occurrences'][0]['targets'], ['mainBuild'])

    def test_relationship_and_attachments(self):
        report = selected('module Tag[value N:Text] {} module Data {record R {id:Text} '
                          'public resource Rows of R target_name Tag["row"] {identity(id) supplied} '
                          'record Child {parent:identity[Rows] inverse children deletion cascade}} '
                          'world App {create Data as d target_scope Tag["scope"]}' + ROOT)
        self.assertTrue(report['complete'], report['diagnostics'])
        self.assertEqual([(a['owner_path'], a['arguments']) for a in report['naming_attachments']],
                         [(['app', 'd'], ['scope']), (['app', 'd', 'Rows'], ['row'])])
        edge, = report['relationships']
        self.assertEqual(edge['target'], report['reference_inventory'][0]['selection'])
        self.assertEqual(edge['properties']['inverse'], 'children')
        self.assertFalse(report['coverage_complete'])

    def test_renamer_and_output(self):
        text = DATA + 'world App {public create Data[Text] as data} ' + DEPLOY
        report = selected(text, ('names.garns', MAPPING))
        self.assertEqual(codes(report), ['E_RENAMER_INCOMPLETE'])
        proposal, = report['renamer_proposals']
        self.assertTrue(proposal['writable'])
        self.assertFalse(proposal['naming_valid'] or proposal['baseline_verified'])
        self.assertEqual([(e['path'], e['value']) for e in proposal['entries']],
                         [('mainDeployment.application.data.Rows', 'application_data_rows'),
                          ('mainDeployment.application.data.Rows.id', 'id')])
        accepted = proposal['text'].replace('state proposed', 'state accepted').replace(
            'state unmapped', 'state resolved')
        replay = selected(text, ('names.garns', accepted))
        self.assertTrue(replay['renamer_proposals'][0]['naming_valid'])
        self.assertFalse(replay['coverage_complete'])
        broken = selected(text.replace('id:T', 'id:Missing'), ('names.garns', accepted))
        self.assertFalse(broken['renamer_proposals'])
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'names.garns').write_text(MAPPING)
            entry = root / 'main.garns'
            entry.write_text(text)
            command = [sys.executable, '-B', '-S', '-m', 'garns.selected', str(entry),
                       '--write-renamer-proposals']
            def run():
                result = subprocess.run(command, cwd=HERE.parent, capture_output=True, text=True)
                self.assertEqual(result.returncode, 1, result.stderr)
                return json.loads(result.stdout)
            output = run()['renamer_proposals'][0]['text']
            self.assertEqual((root / 'review.garns').read_text(), output)
            self.assertIn('E_RENAMER_OUTPUT', codes(run()))
            self.assertEqual((root / 'names.garns').read_text(), MAPPING)

    def test_bound_slots_and_coverage(self):
        text = ('module Data[type T] {signature Contract {function accept(value:T):T} '
                'requires context worker:Contract} world App {create Data[Text] as one '
                'create Data[Integer] as two operation run() {returns {one.worker.accept("x")}}}')
        report = selected(text + ROOT)
        self.assertTrue(report['complete'], report['diagnostics'])
        group, = report['reference_groups']
        self.assertEqual(group['diagnostic']['code'], 'E_REFERENCE_FUNCTION')
        occurrence, = group['occurrences']
        self.assertEqual(occurrence['signature']['label'], 'accept(value: Integer): Integer')
        self.assertEqual(report['reference_edges'][0]['signature']['label'],
                         'accept(value: Text): Text')
        bad = selected(text.replace('accept("x")', 'accept(Missing)') + ROOT)
        self.assertFalse(bad['complete'])
        self.assertFalse(bad['coverage_complete'])

    def test_view_and_mutation_access(self):
        prefix = ('module D {public record R {id:Text} public source Rows of R {key(id)} '
                  'public view V of R {key(id) select {from Rows as r show id=r.id}} ')
        suffix = '} world App {create D as d}' + ROOT
        self.assertFalse(selected(prefix + suffix)['coverage_complete'])
        self.assertTrue(selected(prefix + 'query q() {select {V}}' + suffix)['coverage_complete'])
        mutation = DATA[:-2] + ' operation deleteRow(r:identity[Rows]) {effects {remove r}}} '
        self.assertTrue(selected(mutation + 'world App {create Data[Text] as d}' + ROOT)
                        ['coverage_complete'])

    def blocked(self, source):
        report = selected(source + ROOT)
        self.assertEqual(report['exit_code'], 1, report)
        self.assertFalse(report['complete'])
        self.assertEqual(report['coverage_status'], 'blocked_by_incomplete_analysis')
        self.assertFalse(report['renamer_proposals'])
        return codes(report)

    def test_external_relation_and_inherited_identity(self):
        source = (DATA + 'create Data[Text] as d world App {query q() {select {d.Rows}}}')
        self.assertIn('E_NAME', self.blocked(source.replace('id:T', 'id:Missing')))
        report = selected(source + ROOT)
        self.assertEqual(report['exit_code'], 0, report['diagnostics'])
        self.assertEqual(report['reference_inventory'][0]['selection']['path'], ['d', 'Rows'])
        self.assertEqual(report['reference_edges'][0]['target'],
                         report['reference_inventory'][0]['selection'])
        source = (DATA + 'module Sub inherits Data[Text] as stored {} world App {create Sub as one '
                  'create Sub as two query q() {select {one.Rows}}}')
        report = selected(source + ROOT)
        self.assertEqual([(r['selection']['path'], r['accessed'])
                          for r in report['reference_inventory']],
                         [(['app', 'one', 'stored', 'Rows'], True), (['app', 'two', 'stored', 'Rows'], False)])

    def test_call_permissions_and_named_binding(self):
        source = ('module D {requires pure function f():Boolean private predicate bad()=f()} '
                  'world App {create D as d operation run() {returns {d.bad()}}}')
        self.assertIn('E_VISIBILITY', self.blocked(source))
        self.assertEqual(selected(source.replace('private', 'public') + ROOT)['exit_code'], 0)
        source = ('module D {requires pure function f(x:Text,y:Integer):Text} '
                  'world App {create D as d operation run() {returns {d.f(y=1,x="a")}}}')
        self.assertEqual(selected(source + ROOT)['exit_code'], 0)
        self.blocked(source.replace('y=1', 'bad=1'))
        self.blocked(source.replace('y=1', 'x="b"'))

    def test_view_proof_and_unchecked_rules(self):
        source = ('world App {record R {id:Text} record O {id:Text} source Rows of R {key(id)} '
                  'view V of O {key(id) select {from Rows as r show id=r.id}} '
                  'query q() {select {V}}}')
        self.assertEqual(selected(source + ROOT)['exit_code'], 0)
        for invalid in (source.replace(' show', ' where Missing show'),
                        source.replace(' select', ' depends {Missing} select', 1),
                        source.replace('O {key(id)', 'O {key(bogus)'),
                        source.replace('O {id:Text}', 'O {id:Integer}'),
                        source.replace('O {id:Text}', 'O {id:Text more:Text}'),
                        'world App {resource Rows {identity Text rule:Missing} query q(){select {Rows}}}'):
            with self.subTest(invalid=invalid):
                self.blocked(invalid)

    def test_invalid_renamer_scalar_is_never_none(self):
        text = DATA + 'world App {public create Data[Text] as data} ' + DEPLOY
        proposal = selected(text, ('names.garns', MAPPING))['renamer_proposals'][0]
        accepted = proposal['text'].replace('state proposed', 'state accepted').replace(
            'state unmapped', 'state resolved')
        broken = accepted.replace('= "id"', r'= "\uD800"')
        self.assertNotEqual(accepted, broken)
        invalid = selected(text, ('names.garns', broken))
        self.assertIn('E_RENAMER_FORMAT', codes(invalid))
        self.assertFalse(invalid['renamer_proposals'])

    def test_external_identity_removal_checks_owner(self):
        source = (DATA + 'create Data[Text] as d world App {operation deleteRow(r:identity[d.Rows]) '
                  '{effects {remove r}}}')
        self.assertIn('E_NAME', self.blocked(source.replace('id:T', 'id:Missing')))
        report = selected(source + ROOT)
        self.assertEqual(report['exit_code'], 0, report['diagnostics'])
        item, = report['reference_inventory']
        self.assertEqual(item['selection']['path'], ['d', 'Rows'])
        self.assertTrue(item['accessed'])

    def test_view_dependency_cycles_and_chains(self):
        source = ('world App {record R {id:Text} source S of R {key(id)} '
                  'view V of R {key(id) select {from W as r show id=r.id}} '
                  'view W of R {key(id) select {from S as r show id=r.id}} '
                  'query q() {select {V}}}')
        self.assertTrue(selected(source + ROOT)['coverage_complete'])
        for target in ('W', 'V'):
            self.assertIn('E_COLLECTION_CYCLE', self.blocked(source.replace('from S', 'from ' + target)))

    def test_unique_paths_and_guards(self):
        for body in ('resource Rows {identity Text unique(missing)}',
                     'record R {id:Text} resource Rows of R {identity(id) supplied unique(id) when Missing}',
                     'record R {id:Text} resource Rows of R {identity(id) supplied unique(missing)}'):
            source = 'world App {' + body + ' query q(){select {Rows}}}'
            self.blocked(source)
            report = selected(source + DEPLOY, ('names.garns', MAPPING))
            self.assertFalse(report['renamer_proposals'])
            self.assertFalse(report['coverage_complete'])
        good = 'world App {resource Rows {identity Text unique(key)} query q(){select {Rows}}}'
        self.assertEqual(selected(good + ROOT)['exit_code'], 0)

    def test_external_view_chain_respects_depth(self):
        source = ('module M0 {public record R {id:Text} public source V of R {key(id)}} '
                  'create M0 as m0 ')
        for i in range(1, 18):
            source += (f'module M{i} {{public record R {{id:Text}} public view V of R '
                       f'{{key(id) select {{from m{i-1}.V as r show id=r.id}}}}}} '
                       f'create M{i} as m{i} ')
        doc = snapshot(source + 'world App {query q() {select {m17.V}}}' + ROOT)
        shallow = doc.analyze('main.garns', max_depth=3)
        self.assertIn('E_CREATION_LIMIT', codes(shallow))
        self.assertEqual(shallow['exit_code'], 1)
        self.assertFalse(shallow['complete'] or shallow['coverage_complete'])
        self.assertFalse(shallow['renamer_proposals'])
        full = doc.analyze('main.garns', max_depth=128)
        self.assertEqual(full['exit_code'], 0, full['diagnostics'])
        self.assertEqual(len(full['reference_inventory']), 18)
        self.assertTrue(full['coverage_complete'])
        self.assertEqual(doc.analyze('main.garns', max_depth=3), shallow)
