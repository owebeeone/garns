"""Observable frontend checks through the supported command and resolved model."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from garns._snapshot import load

ROOT = Path(__file__).resolve().parents[1]


class ValidationIntegrationTests(unittest.TestCase):
    def command(self, directory, *options):
        return subprocess.run(
            [sys.executable, '-m', 'garns', 'check', str(directory), '--json', *options],
            cwd=ROOT, text=True, capture_output=True,
        )

    def test_imported_template_and_inherited_substitution(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'base.garns').write_text(
                'export module Base[type T] {public type Item=T}'
            )
            app = root / 'app.garns'
            app.write_text('import "base.garns" as p select {Base} module Child[type U] inherits Base[list[U]] {} module Grand[type V] inherits Child[V] {} create Grand[Text] as words create Grand[Integer] as numbers export words,numbers')
            result = self.command(app, '--require-complete')
            self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
            report = json.loads(result.stdout)
            self.assertTrue(report['complete'])
            self.assertEqual(report['files'], 2)
            self.assertTrue(report['template_applications'])
            # Observe the inherited type through the same constraint for each export.
            # Swapping the argument must fail even though both bindings exist.
            consumer = root / 'consumer.garns'
            for name, expected in [('words', 'Text'), ('numbers', 'Integer')]:
                for element in ('Text', 'Integer'):
                    with self.subTest(name=name, element=element):
                        consumer.write_text(
                            'import "app.garns" as A select {' + name + '} '
                            'module Verify[type T:list[' + element + ']] {} '
                            'create Verify[' + name + '.Item] as checked'
                        )
                        checked = load([consumer]).check(True)
                        self.assertEqual(checked['files'], 3)
                        self.assertEqual(checked['complete'], element == expected)
                        self.assertEqual([d['code'] for d in checked['diagnostics']],
                                         [] if element == expected else ['E_CONSTRAINT'])

    def test_checked_in_inheritance_example_is_complete(self):
        result = self.command(ROOT / 'tests/frontend_fixtures', '--require-complete')
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        self.assertTrue(json.loads(result.stdout)['complete'])

    def test_composition_example_checks_through_supported_command(self):
        result = self.command(ROOT / 'tests/composition_fixtures/application.garns')
        self.assertEqual(result.returncode, 0, result.stderr + result.stdout)
        report = json.loads(result.stdout)
        self.assertTrue(report['passed'])
        self.assertEqual(report['files'], 2)
        self.assertEqual(report['schema'], 'garns.frontend.v2')
        self.assertIn('Directory', {a['selected']['name'] for a in report['template_applications']})
        # Generic definitions still have independent obligations in this report format.
        # Successful selected roots do not erase those historical per-definition entries.

    def test_empty_directory_is_not_a_successful_validation(self):
        with tempfile.TemporaryDirectory() as directory:
            result = self.command(directory)
            self.assertEqual(result.returncode, 2)
            self.assertIn('no *.garns files', result.stderr)

    def test_unresolved_names_fail_the_check_command(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'bad.garns'
            path.write_text('module Example {public type Item=Misspelled}')
            result = self.command(path)
            self.assertEqual(result.returncode, 1, result.stderr)
            report = json.loads(result.stdout)
            self.assertTrue(any(d['code'] == 'E_NAME' for d in report['diagnostics']))

    def test_missing_import_is_an_input_failure(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'bad.garns'
            path.write_text('import "absent.garns" as p')
            result = self.command(path)
            self.assertEqual(result.returncode, 2)
            self.assertIn('E_IMPORT_LOAD', result.stderr)

    def test_open_template_is_not_complete_instantiation(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'generic.garns'
            path.write_text('module Generic[module Dependency] {public type Item=Dependency.Future}')
            result = self.command(path)
            self.assertEqual(result.returncode, 0, result.stderr)
            report = json.loads(result.stdout)
            self.assertTrue(report['passed'])
            self.assertFalse(report['complete'])
            self.assertTrue(report['dependent_obligations'])
            strict = self.command(path, '--require-complete')
            self.assertEqual(strict.returncode, 3)

    def test_cache_does_not_supply_another_source_tree(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / 'model.garns'
            cache = root / 'cache'
            path.write_text('module Example {public type Item=Text}')
            self.assertEqual(self.command(path, '--cache-dir', str(cache)).returncode, 0)
            path.write_text('module Example {public type Item=Unknown}')
            result = self.command(path, '--cache-dir', str(cache))
            self.assertEqual(result.returncode, 1)
            self.assertIn('E_NAME', result.stdout)


if __name__ == '__main__':
    unittest.main()
