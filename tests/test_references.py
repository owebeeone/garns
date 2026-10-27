"""Selected usage coverage, instance isolation and diagnostic grouping."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

import test_frontend as fixtures
from garns.frontend.analysis import analyze


class ReferenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.parser = fixtures.syntax.make_parser()

    def analyze(self, source):
        source += ' create App as app build mainBuild {world app} '
        path = Path('/virtual/main.garns')
        document = fixtures.syntax.tree_document(
            fixtures.syntax.parse_text(source, self.parser), source, str(path))
        report = analyze({path: document}, path)
        self.assertEqual(report['diagnostics'], [], report['diagnostics'])
        self.assertTrue(report['complete'])
        self.assertEqual(report['coverage_status'], 'checked')
        return report

    def findings(self, report, code):
        return [group for group in report['reference_groups']
                if group['diagnostic']['code'] == code]

    def module(self, body=''):
        return ('module Data {public record Row {id:Text} '
                'public resource Rows of Row {identity(id) supplied} '+body+'} ')

    def test_unused_relation_and_fk_only_do_not_count_as_access(self):
        report = self.analyze(self.module('public record Child {identity parent:Rows} ')+
                              'world App {create Data as data}')
        self.assertEqual(len(self.findings(report, 'E_REFERENCE_RELATION')), 1)
        self.assertFalse(report['coverage_complete'])
        self.assertFalse(report['reference_inventory'][0]['accessed'])

    def test_query_access_marks_relation_and_row_type_as_used(self):
        report = self.analyze(self.module('public query read() {select {Rows}} ')+
                              'world App {create Data as data}')
        self.assertTrue(report['coverage_complete'], report['reference_groups'])
        self.assertEqual(report['reference_groups'], [])

    def test_mutation_through_identity_parameter_counts(self):
        report = self.analyze(self.module(
            'public operation removeRow(row:identity<Rows>) {effects {remove row}} ')+
            'world App {create Data as data}')
        self.assertEqual(self.findings(report, 'E_REFERENCE_RELATION'), [])

    def test_aliases_do_not_hide_unused_independent_instance(self):
        report = self.analyze(self.module()+
            'world App {public create Data as one public create Data as two '
            'alias one as same public query read() {select {same.Rows}}}')
        findings = self.findings(report, 'E_REFERENCE_RELATION')
        self.assertEqual(len(findings), 1)
        occurrences = findings[0]['occurrences']
        self.assertEqual(len(occurrences), 1)
        self.assertTrue(occurrences[0]['selection']['instance'][-1].endswith(':instance:two'))
        self.assertEqual(sum(item['accessed'] for item in report['reference_inventory']), 1)

    def test_unused_instances_group_by_declaration_without_losing_occurrences(self):
        report = self.analyze(self.module()+
            'world App {create Data as one create Data as two}')
        groups = self.findings(report, 'E_REFERENCE_RELATION')
        self.assertEqual(len(groups), 1)
        occurrences = groups[0]['occurrences']
        self.assertEqual(len(occurrences), 2)
        self.assertEqual(len({o['selection']['reference_id'] for o in occurrences}), 2)

    def test_bound_template_arguments_preserve_instance_isolation(self):
        report = self.analyze('module Data<type T> {public record R {id:T} '
            'public resource Rows of R {identity(id) supplied}} '
            'world App {create Data<Text> as one create Data<Text> as two '
            'alias one as same query read() {select {same.Rows}}}')
        findings = self.findings(report, 'E_REFERENCE_RELATION')
        self.assertEqual(len(findings), 1)
        self.assertEqual(len(findings[0]['occurrences']), 1)
        self.assertTrue(findings[0]['occurrences'][0]['selection']['instance'][-1]
                        .endswith(':instance:two'))

    def test_shared_relation_access_is_scoped_to_consumer_target(self):
        report = self.analyze(self.module()+
            'create Data as sharedData '
            'world Other {public shared inherit sharedData '
            'query read() {select {Rows}}} create Other as other '
            'deployment mainDeployment {world other} '
            'world App {public shared inherit sharedData}')
        findings = self.findings(report, 'E_REFERENCE_RELATION')
        self.assertEqual(len(findings), 1)
        self.assertEqual(findings[0]['occurrences'][0]['targets'], ['mainBuild'])

    def test_unselected_templates_and_specializations_are_excluded(self):
        report = self.analyze('module Unused<type T> {record R {id:T} '
            'resource Rows of R {identity(id) supplied}} '
            'module Choice<type T> {} '
            'specialize module Choice<Text> {record Hidden {id:Text} '
            'resource HiddenRows of Hidden {identity(id) supplied}} '
            'world App {create Choice<Integer> as selected}')
        self.assertEqual(report['reference_groups'], [])
        self.assertEqual(report['reference_inventory'], [])

    def test_selected_specialization_and_inherited_body_are_inventoried(self):
        report = self.analyze('module Choice<type T> {} '
            'specialize module Choice<Text> {public record R {id:Text} '
            'public resource Rows of R {identity(id) supplied}} '
            'module Child inherits Choice<Text> as choice {} world App {create Child as data}')
        self.assertEqual(len(self.findings(report, 'E_REFERENCE_RELATION')), 1)

    def test_view_dependency_requires_an_executable_read(self):
        source = ('module Data {public record R {id:Text} '
                  'public source Rows of R {key(id)} '
                  'public view V of R {key(id) select {from Rows as r show id=r.id}} ')
        unused = self.analyze(source+'} world App {create Data as data}')
        self.assertEqual(len(self.findings(unused, 'E_REFERENCE_RELATION')), 2)
        used = self.analyze(source+'public query read() {select {V}}} '
                            'world App {create Data as data}')
        self.assertEqual(self.findings(used, 'E_REFERENCE_RELATION'), [])

    def test_unused_helpers_do_not_satisfy_required_function(self):
        source = ('module Data {requires pure function check(value:Text):Boolean '
                  'public predicate valid(value:Text)=check(value) ')
        unused = self.analyze(source+'} world App {create Data as data}')
        self.assertEqual(len(self.findings(unused, 'E_REFERENCE_FUNCTION')), 1)
        used = self.analyze(source+'public operation run() {returns {valid("x")}}} '
                            'world App {create Data as data}')
        self.assertEqual(self.findings(used, 'E_REFERENCE_FUNCTION'), [])

    def test_dependency_assertion_is_not_executable_access(self):
        report = self.analyze('module Data {record R {id:Text} '
            'public source Used of R {key(id)} public source Unused of R {key(id)} '
            'query read() {depends {Used;Unused} select {Used}}} '
            'world App {create Data as data}')
        findings = self.findings(report, 'E_REFERENCE_RELATION')
        self.assertEqual(len(findings), 1)
        self.assertIn('Unused', findings[0]['diagnostic']['message'])

    def test_change_callback_and_task_enqueue_count_as_executable_wiring(self):
        report = self.analyze('module Data {requires pure function notify(value:Text):Boolean '
            'requires task deliver(value:Text) '
            'public record R {id:Text on change {notify(row.id)}} '
            'public operation send() {effects {enqueue deliver {value="x"}}}} '
            'world App {create Data as data}')
        self.assertEqual(self.findings(report, 'E_REFERENCE_FUNCTION'), [])

    def test_default_callback_counts_context_slot_but_not_other_slot(self):
        report = self.analyze('module Data {primitive Timestamp {} '
            'signature Clock {function now():Timestamp} '
            'requires context usedClock:Clock requires context unusedClock:Clock '
            'public record R {created:Timestamp default usedClock.now()}} '
            'world App {create Data as data}')
        findings = self.findings(report, 'E_REFERENCE_FUNCTION')
        self.assertEqual(len(findings), 1)
        method = findings[0]['occurrences'][0]['selection']
        owner = report['relation_references'][method['role_owner']]
        self.assertEqual(owner['name'], 'unusedClock')

    def test_using_one_context_method_does_not_satisfy_its_other_methods(self):
        report = self.analyze('module Data {signature Context {function used():Text '
            'function unused():Text} requires context provider:Context '
            'operation run() {returns {provider.used()}}} '
            'world App {create Data as data}')
        findings = self.findings(report, 'E_REFERENCE_FUNCTION')
        self.assertEqual(len(findings), 1)
        self.assertTrue(findings[0]['diagnostic']['message'].endswith(': unused'))

    def test_validator_attached_to_referenced_type_counts_as_callback(self):
        report = self.analyze('module Data {requires pure function valid(value:Text):Boolean '
            'intent Email:Text requires valid(value) '
            'public record R {email:Email}} world App {create Data as data}')
        self.assertEqual(self.findings(report, 'E_REFERENCE_FUNCTION'), [])

    def test_templated_signature_reports_concrete_types_and_exact_used_instance(self):
        report = self.analyze('module Data<type T> {signature Contract '
            '{function accept(value:T):T} requires context worker:Contract} '
            'world App {create Data<Text> as one create Data<Integer> as two '
            'operation run() {returns {one.worker.accept("text")}}}')
        findings = self.findings(report, 'E_REFERENCE_FUNCTION')
        self.assertEqual(len(findings), 1)
        occurrence = findings[0]['occurrences'][0]
        self.assertEqual(occurrence['signature']['label'], 'accept(value: Integer): Integer')
        self.assertEqual({binding['parameter']:binding['label']
                          for binding in occurrence['bindings']},
                         {'Data.T':'Integer'})
        notes = findings[0]['diagnostic']['related'][0]['message']
        self.assertIn('Data.T=Integer', notes)
        self.assertIn('accept(value: Integer): Integer', notes)
        self.assertIn('app/two', notes)
        used = [edge for edge in report['reference_edges']
                if edge['target']['role_owner'] and edge['signature']]
        self.assertTrue(any(edge['signature']['label'] == 'accept(value: Text): Text'
                            for edge in used))

    def test_method_without_type_parameter_still_belongs_to_its_signature_instance(self):
        report = self.analyze('module Data<type T> {signature Contract '
            '{function ping():Boolean function accept(value:T):T} '
            'requires context worker:Contract} '
            'world App {create Data<Text> as one create Data<Integer> as two '
            'operation run() {returns {one.worker.ping()}}}')
        findings = self.findings(report, 'E_REFERENCE_FUNCTION')
        ping = [g for g in findings if g['diagnostic']['message'].endswith(': ping')]
        self.assertEqual(len(ping), 1)
        self.assertEqual(len(ping[0]['occurrences']), 1)
        self.assertTrue(ping[0]['occurrences'][0]['selection']['instance'][-1]
                        .endswith(':instance:two'))
        accept = [g for g in findings if g['diagnostic']['message'].endswith(': accept')]
        self.assertEqual(len(accept), 1)
        self.assertEqual(len(accept[0]['occurrences']), 2)

    def test_unused_named_types_warn_without_failing_coverage(self):
        report = self.analyze('module Data {primitive Unused {} '
            'record UnusedRow {name:Text}} world App {create Data as data}')
        self.assertTrue(report['coverage_complete'])
        warnings = self.findings(report, 'W_REFERENCE_TYPE')
        self.assertEqual(len(warnings), 2)
        self.assertTrue(all(g['diagnostic']['severity'] == 'warning' for g in warnings))

    def test_two_targets_sharing_world_have_one_occurrence(self):
        report = self.analyze(self.module()+
            'world App {create Data as data} deployment mainDeployment {world app}')
        groups = self.findings(report, 'E_REFERENCE_RELATION')
        self.assertEqual(len(groups[0]['occurrences']), 1)
        self.assertEqual(groups[0]['occurrences'][0]['targets'], ['mainBuild', 'mainDeployment'])

    def test_cli_fails_on_coverage_errors_and_emits_warning_severity(self):
        with tempfile.TemporaryDirectory() as directory:
            entry = Path(directory) / 'main.garns'
            entry.write_text(self.module()+'world App {create Data as data} '
                             'create App as app build mainBuild {world app}')
            environment = dict(os.environ, PYTHONPATH=str(Path(__file__).resolve().parents[1]))
            result = subprocess.run([sys.executable, '-m', 'garns', 'analyze', str(entry),
                                     '--json', '--diagnostic-format=jsonl'], env=environment,
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 1, result.stderr)
            report = json.loads(result.stdout)
            self.assertTrue(report['complete'])
            self.assertFalse(report['coverage_complete'])
            self.assertEqual(json.loads(result.stderr)['code'], 'E_REFERENCE_RELATION')

    def test_invalid_callable_signature_blocks_coverage_without_internal_error(self):
        source = ('module Data {requires pure function invalid(value:Missing):Missing} '
                  'world App {create Data as data} create App as app '
                  'build mainBuild {world app}')
        path = Path('/virtual/main.garns')
        document = fixtures.syntax.tree_document(
            fixtures.syntax.parse_text(source, self.parser), source, str(path))
        report = analyze({path:document}, path)
        self.assertIn('E_NAME', [diagnostic['code'] for diagnostic in report['diagnostics']])
        self.assertFalse(report['complete'])
        self.assertEqual(report['coverage_status'], 'blocked_by_incomplete_analysis')
        self.assertEqual(report['reference_groups'], [])


if __name__ == '__main__':
    unittest.main()
