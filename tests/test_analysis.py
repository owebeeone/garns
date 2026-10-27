"""Default entry discovery and fully instantiated consumer analysis."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import test_frontend as fixtures
from garns.frontend.analysis import analyze


class AnalysisTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def analyze(self, sources):
        if isinstance(sources, str):
            sources = {'main.garns': sources}
        docs = {}
        for name, source in sources.items():
            path = Path('/virtual') / name
            docs[path] = fixtures.syntax.tree_document(
                fixtures.syntax.parse_text(source, self.parser), source, str(path))
        return analyze(docs, Path('/virtual/main.garns'))

    def accepted(self, source):
        report = self.analyze(source)
        self.assertEqual(report['diagnostics'], [], report['diagnostics'])
        self.assertTrue(report['complete'], report['dependent_obligations'])
        return report

    def rejected(self, source, code):
        report = self.analyze(source)
        self.assertIn(code, [d['code'] for d in report['diagnostics']], report)
        self.assertFalse(report['complete'])
        return report

    def test_both_defaults_share_imported_world_without_recreation(self):
        report = self.accepted({
            'data.garns': 'world App {public module Data {} public create Data as data} '
                          'export create App as application',
            'main.garns': 'import "data.garns" as p select {application} '
                          'build mainBuild {world application language python} '
                          'deployment mainDeployment {world application}',
        })
        build, deployment = report['analysis_targets']
        self.assertEqual(build['name'], 'mainBuild')
        self.assertEqual(deployment['name'], 'mainDeployment')
        self.assertEqual(build['worlds'][0]['reference_id'],
                         deployment['worlds'][0]['reference_id'])
        self.assertEqual(report['files'], 2)

    def test_each_consumer_can_be_analyzed_independently(self):
        for declaration in ['build mainBuild', 'deployment mainDeployment']:
            with self.subTest(declaration=declaration):
                report = self.accepted('world App {} create App as app '+declaration+' {world app}')
                self.assertEqual(len(report['analysis_targets']), 1)

    def test_discovery_is_local_and_does_not_use_unselected_imported_defaults(self):
        self.rejected({
            'other.garns': 'export build mainBuild {}',
            'main.garns': 'import "other.garns" as other',
        }, 'E_ANALYZE_NO_TARGET')

    def test_explicitly_imported_target_alias_is_discoverable(self):
        self.accepted({
            'other.garns': 'world App {} create App as app export build Api {world app}',
            'main.garns': 'import "other.garns" as other select {Api as mainBuild}',
        })

    def test_default_kind_empty_consumer_and_unbound_targets_are_errors(self):
        for source, code in [
                ('module mainBuild {}', 'E_ANALYZE_TARGET_KIND'),
                ('build mainBuild {}', 'E_ANALYZE_NO_WORLD'),
                ('build mainBuild<type T> {}', 'E_ANALYZE_UNBOUND'),
                ('deployment mainDeployment<type T> {}', 'E_ANALYZE_UNBOUND'),
                ('world App {} build mainBuild {world App}', 'E_WORLD_INCOMPLETE')]:
            with self.subTest(source=source):
                self.rejected(source, code)

    def test_unused_open_or_invalid_definition_does_not_block_selected_target(self):
        self.accepted('module Unused<component C> {public type Item=C.Future} '
                      'module Invalid {type Value=Missing} '
                      'world App {} create App as app build mainBuild {world app '
                      'module Latent<component C> {type Item=C.Future}}')

    def test_invalid_owned_or_shared_component_is_checked(self):
        prefix = 'module Bad {public record Row {id:Missing}} '
        for world in ['world App {create Bad as data}',
                      'create Bad as data world App {public shared inherit data}']:
            with self.subTest(world=world):
                self.rejected(prefix+world+' create App as app build mainBuild {world app}',
                              'E_NAME')

    def test_templated_consumers_forward_concrete_type_into_world_and_records(self):
        source = (Path(__file__).parent / 'analysis_fixtures/main.garns').read_text()
        self.assertTrue(self.accepted(source)['coverage_complete'])
        report = self.accepted(source.replace('ApplicationDeployment<Text>',
                                              'ApplicationDeployment<Integer>'))
        build, deployment = report['analysis_targets']
        self.assertNotEqual(build['worlds'][0]['instance'], deployment['worlds'][0]['instance'])
        contracts = {tuple(check['relation']['instance']): check
                     for check in report['relation_checks']}
        self.assertEqual(len(contracts), 2)
        # The source key's resolved type records the argument after both forwarding steps.
        key_types = {contract['fields'][0]['value_type']['name']
                     for check in report['relation_checks']
                     for contract in check['data_contracts'] if contract.get('fields')}
        self.assertEqual(key_types, {'Text', 'Integer'})

    def test_same_parameter_keeps_independent_consumer_worlds_distinct(self):
        report = self.accepted('world App<type T> {} '
                              'build Api<type T> {create App<T> as app world app} '
                              'deployment Storage<type T> {create App<T> as app world app} '
                              'create Api<Text> as mainBuild '
                              'create Storage<Text> as mainDeployment')
        worlds = [target['worlds'][0] for target in report['analysis_targets']]
        self.assertNotEqual(worlds[0]['reference_id'], worlds[1]['reference_id'])

    def test_bad_forwarded_argument_and_inherited_deployment(self):
        self.rejected('world App<type T> {} '
                      'build Api<type T> {create App<Missing> as app world app} '
                      'create Api<Text> as mainBuild', 'E_NAME')
        self.accepted('world App {} create App as app deployment Base {world app} '
                      'deployment mainDeployment extends Base {}')

    def test_entry_files_choose_different_concrete_profiles_from_same_templates(self):
        definitions = '''
module Data<type T> {public record Row {id:T} public source Rows of Row {key(id)}}
world App<type T> {create Data<T> as data}
build Api<type T> {create App<T> as app world app}
deployment Storage<type T> {create App<T> as app world app}
export create Api<Text> as TextBuild
export create Storage<Text> as TextDeployment
export create Api<Integer> as IntegerBuild
export create Storage<Integer> as IntegerDeployment
'''
        for prefix in ['Text', 'Integer']:
            with self.subTest(profile=prefix):
                report = self.accepted({
                    'profiles.garns': definitions,
                    'main.garns': 'import "profiles.garns" as profiles select {'+
                                  prefix+'Build as mainBuild, '+prefix+
                                  'Deployment as mainDeployment}',
                })
                fields = [field for check in report['relation_checks']
                          for contract in check['data_contracts']
                          for field in contract.get('fields', [])]
                self.assertEqual(len(fields), 2)
                self.assertEqual({field['value_type']['name'] for field in fields}, {prefix})

    def test_command_default_file_json_and_machine_diagnostics(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'main.garns'
            path.write_text('world App {} create App as app build mainBuild {world app}')
            environment = dict(os.environ,
                               PYTHONPATH=str(Path(__file__).resolve().parents[1]))
            result = subprocess.run([sys.executable, '-m', 'garns', 'analyze', '--json'],
                                    cwd=directory, env=environment, text=True, capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout)['analysis_targets'][0]['name'], 'mainBuild')
            path.write_text('build mainBuild<type T> {}')
            result = subprocess.run([sys.executable, '-m', 'garns', 'analyze',
                                     '--diagnostic-format=jsonl'], cwd=directory, env=environment,
                                    text=True, capture_output=True)
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertEqual(json.loads(result.stderr)['code'], 'E_ANALYZE_UNBOUND')
            self.assertEqual(result.stdout, '')


if __name__ == '__main__':
    unittest.main()
