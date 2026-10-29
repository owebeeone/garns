"""Gate C static-name admission through the actual public validator."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]


class StaticPathCLITests(unittest.TestCase):
    def engines(self):
        return ('python', 'native') if importlib.util.find_spec('_garns_native') else ('python',)

    def check(self, source, engine):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'static.garns'
            path.write_text(source, encoding='utf-8')
            result = subprocess.run(
                [sys.executable, '-B', '-m', 'garns', 'check', str(path), '--json'],
                cwd=ROOT, env={**os.environ, 'GARNS_PARSER_ENGINE': engine},
                capture_output=True, text=True, timeout=20)
            return result, json.loads(result.stdout) if result.stdout else None

    def test_static_suffixes_are_positioned_semantic_errors_not_host_exceptions(self):
        sources = [
            'module M {record R {x:Integer} operation P() {effects {new R {' +
            label + ' = 1}}}}' for label in ('x()', 'x[0]', 'x::<Integer>')
        ] + [
            'module A<type T> {} alias A::<Integer> as B',
            'module A {} alias A() as B',
            'module M {record R {x:Integer} resource Rows of R {identity(x()) supplied}}',
            'module M {record R {x:Integer} source S of R {key(x())}}',
            'world App {} create App as app build B {world app()}',
        ]
        for engine in self.engines():
            for source in sources:
                with self.subTest(engine=engine, source=source):
                    command, report = self.check(source, engine)
                    self.assertEqual(command.returncode, 1, command.stderr + command.stdout)
                    self.assertIsNotNone(report)
                    self.assertFalse(report['passed'])
                    self.assertTrue(report['diagnostics'])
                    for diagnostic in report['diagnostics']:
                        self.assertNotEqual(diagnostic['code'], 'E_INTERNAL')
                        self.assertGreater(diagnostic['line'], 0)
                        self.assertGreater(diagnostic['column'], 0)
                        self.assertTrue(diagnostic['file'])

    def test_ordinary_alias_and_dotted_field_binding_remain_valid(self):
        sources = [
            'module A {} alias A as B export create B as b',
            'module M {record Point {x:Integer} record R {point:Point} '
            'operation P() {effects {new R {point.x=1}}}}',
        ]
        for engine in self.engines():
            for source in sources:
                with self.subTest(engine=engine, source=source):
                    command, report = self.check(source, engine)
                    self.assertEqual(command.returncode, 0, command.stderr + command.stdout)
                    self.assertTrue(report['passed'])
                    self.assertEqual(report['diagnostics'], [])
