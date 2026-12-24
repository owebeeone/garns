"""Regression tests for import chains outside the installed runtime."""
from pathlib import Path, PurePosixPath
import unittest

from tools.audit_compiler_consumers import sources, witnesses


class ConsumerAuditTests(unittest.TestCase):
    def test_helpers_cycles_package_initializers_and_lazy_loads(self):
        files = {
            'tests/test_entry.py': 'from helper import check',
            'tests/helper.py': 'import test_entry\nfrom tools.audit import call',
            'tools/audit.py': 'def call():\n    from garns.frontend import Resolver',
            'tools/__init__.py': 'import garns.values as old',
            'tools/indirect.py': 'from importlib import import_module as get\n'
                                 'if False: get("garns.resolved_graph.adapter")',
            'garns/frontend/__init__.py': 'from garns import values',
            'tests/test_clean.py': 'from garns import parse_document',
        }
        found = witnesses({PurePosixPath(k): v for k, v in files.items()})
        self.assertEqual(found[PurePosixPath('tests/test_entry.py'), 'garns.frontend'],
                         ('tests/test_entry.py:1', 'tests/helper.py:2', 'tools/audit.py:2',
                          'garns.frontend'))
        self.assertIn((PurePosixPath('tests/test_entry.py'), 'garns.values'), found)
        self.assertIn((PurePosixPath('tools/indirect.py'), 'garns.resolved_graph.adapter'), found)
        self.assertFalse(any(p.name == 'test_clean.py' or p.parts[0] == 'garns'
                             for p, _ in found))

    def test_migrated_suites_stay_independent(self):
        root = Path(__file__).resolve().parents[1]
        migrated = {
            'backend_constructor', 'candidate_carryover', 'concepts_analysis',
            'export_instances', 'frontend', 'frontend_native_templates', 'import_paths',
            'named_inheritance', 'native_candidate', 'native_type_roles', 'protocols',
            'renamer_syntax', 'report_harness', 'representations', 'specialization',
            'square_brackets', 'syntax_migration', 'validation_cli', 'values',
        }
        files = dict(sources(root))
        expected = {PurePosixPath(f'tests/test_{name}.py') for name in migrated}
        self.assertFalse(expected - files.keys())
        self.assertEqual([chain for (path, _), chain in witnesses(files).items()
                          if path in expected], [])
