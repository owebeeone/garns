"""Concept conditions through supported parse/check/analyze subprocess routes."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]


class ConceptsEntrypointsTests(unittest.TestCase):
    def command(self, source, *arguments):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'main.garns'
            path.write_text(source, encoding='utf-8')
            environment = dict(os.environ, PYTHONPATH=str(ROOT))
            return subprocess.run([sys.executable, '-B', '-m', 'garns', *arguments],
                                  cwd=directory, env=environment, text=True,
                                  capture_output=True, timeout=30)

    def records(self, result):
        self.assertNotIn('Traceback', result.stderr, result.stderr)
        records = [json.loads(line) for line in result.stderr.splitlines() if line.strip()]
        self.assertFalse(any(record['code'] == 'E_INTERNAL' for record in records), records)
        return records

    def test_parse_accepts_named_concept_and_preserves_mode_nodes(self):
        source = ('concept Positive<value N:Integer> = evaluate(N > 0) '
                  'module Data<value N:Integer> requires evaluate(Positive::<N>) {} '
                  'export create Data::<1> as data')
        result = self.command(source, 'parse', '--dump-tree', 'main.garns')
        self.assertEqual(result.returncode, 0, result.stderr)
        document = json.loads(result.stdout)
        self.assertEqual(document['schema'], 'garns.cst.v2')
        def kinds(node):
            yield node.get('node')
            for child in node.get('children', []):
                yield from kinds(child)
        self.assertIn('concept_decl', set(kinds(document['root'])))
        self.assertIn('evaluate_expr', set(kinds(document['root'])))
        self.assertIn('template_requires_clause', set(kinds(document['root'])))

    def test_check_named_concept_true_and_false_machine_diagnostics(self):
        prefix = ('concept Positive<value N:Integer> = evaluate(N > 0) '
                  'module Data<value N:Integer> requires evaluate(Positive::<N>) {} ')
        for actual, succeeds in [('1', True), ('0', False)]:
            with self.subTest(actual=actual):
                source = prefix + 'export create Data::<' + actual + '> as data'
                result = self.command(source, 'check', '--json', '--diagnostic-format=jsonl', 'main.garns')
                self.assertEqual(result.returncode, 0 if succeeds else 1, result.stderr)
                report = json.loads(result.stdout)
                records = self.records(result)
                self.assertEqual(not report['diagnostics'], succeeds, report)
                if succeeds:
                    # Generic definitions can retain obligations in check mode;
                    # concrete selected-world completeness is tested separately.
                    self.assertFalse(records)
                else:
                    self.assertIn('E_TEMPLATE_REQUIREMENT', {r['code'] for r in records})
                    self.assertTrue(all(r.get('location') for r in records))

    def test_pending_generic_check_is_incomplete_and_require_complete_exits_three(self):
        source = 'module F<value N:Integer> requires evaluate(N > 0) {}'
        result = self.command(source, 'check', '--json', '--diagnostic-format=jsonl', 'main.garns')
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertFalse(report['complete'])
        self.assertTrue(any(o['reason'] == 'pending template requirement' for o in report['dependent_obligations']))
        self.assertEqual(self.records(result), [])
        result = self.command(source, 'check', '--require-complete', '--diagnostic-format=jsonl', 'main.garns')
        self.assertNotIn('Traceback', result.stderr, result.stderr)
        self.assertEqual(result.returncode, 3, result.stderr)
        records = self.records(result)
        self.assertTrue(records)
        self.assertEqual({r['code'] for r in records}, {'E_INCOMPLETE'})
        self.assertTrue(all(r.get('location') for r in records))
        self.assertEqual(result.stdout, '')

    def test_analyze_selected_world_named_guard_true_and_false(self):
        prefix = ('concept Positive<value N:Integer> = evaluate(N > 0) '
                  'module Data<value N:Integer> requires evaluate(Positive::<N>) {} ')
        for actual, succeeds in [('1', True), ('0', False)]:
            source = (prefix + 'world App {public create Data::<' + actual + '> as data} '
                      'create App as app build mainBuild {world app}')
            with self.subTest(actual=actual):
                result = self.command(source, 'analyze', '--json', '--diagnostic-format=jsonl')
                self.assertEqual(result.returncode, 0 if succeeds else 1, result.stderr)
                report = json.loads(result.stdout)
                records = self.records(result)
                self.assertEqual(not report['diagnostics'], succeeds, report['diagnostics'])
                self.assertEqual(report['complete'], succeeds, report['dependent_obligations'])
                self.assertEqual(report['analysis_targets'][0]['name'], 'mainBuild')
                if succeeds:
                    self.assertTrue(report['analysis_targets'][0]['worlds'])
                else:
                    self.assertIn('E_TEMPLATE_REQUIREMENT', {r['code'] for r in records})

    def test_analyze_ignores_unselected_invalid_guarded_generic(self):
        source = ('module Unused<component C> requires supports(C.Future) {public type Item=Missing} '
                  'concept Positive<value N:Integer> = evaluate(N > 0) '
                  'module Data<value N:Integer> requires evaluate(Positive::<N>) {} '
                  'world App {public create Data::<1> as data} '
                  'create App as app build mainBuild {world app}')
        result = self.command(source, 'analyze', '--json', '--diagnostic-format=jsonl')
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(result.stdout)
        self.assertEqual(report['diagnostics'], [])
        self.assertTrue(report['complete'], report['dependent_obligations'])
        self.assertFalse(any(r['code'].startswith('E_') for r in self.records(result)))


if __name__ == '__main__':
    unittest.main()
