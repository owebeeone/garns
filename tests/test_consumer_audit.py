"""Regression tests for import chains outside the installed runtime."""
from contextlib import redirect_stderr, redirect_stdout
import json
from io import StringIO
import os
from tempfile import TemporaryDirectory
from unittest.mock import patch
from pathlib import Path, PurePosixPath
import unittest

from tools.audit_compiler_consumers import main, sources, witnesses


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

    def test_strict_scan_refuses_unreadable_directories(self):
        scandir = os.scandir
        with TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'garns').mkdir()
            (root / 'garns/__init__.py').touch()
            nested = root / 'tests'
            nested.mkdir()
            (nested / 'old.py').write_text('from garns.frontend import Resolver')
            for denied in (root, nested):
                def guarded(path):
                    if Path(path) == denied:
                        raise PermissionError(str(denied))
                    return scandir(path)

                errors = StringIO()
                with self.subTest(denied=denied), redirect_stderr(errors), patch(
                    'sys.argv', ['audit', '--strict', str(root)]
                ), patch('os.scandir', guarded), self.assertRaises(SystemExit) as caught:
                    main()
                self.assertEqual(caught.exception.code, 2)
                self.assertIn('incomplete consumer scan', errors.getvalue())
                self.assertIn(str(denied), errors.getvalue())

    def test_retired_compiler_absent_from_package_and_live_consumers(self):
        from tools.check_native_boundary import findings

        root = Path(__file__).resolve().parents[1]
        self.assertEqual(list(findings(root)), [])
        historical = PurePosixPath('dev-docs/architecture/proposals/native-migration/phase1')
        exceptions = {(historical / name, 'garns.frontend') for name in ('probe.py', 'measure.py')}
        current = witnesses(dict(sources(root)))
        self.assertEqual([chain for edge, chain in current.items()
                          if edge[1].startswith('garns.') and edge not in exceptions], [])

    def test_core_dump_requires_explicit_rust_and_preserves_reference(self):
        from tools import core_parity

        with TemporaryDirectory() as directory, redirect_stdout(StringIO()):
            source = Path(directory) / 'programs.json'
            out = Path(directory) / 'evidence.jsonl'
            source.write_text(json.dumps({'programs': [{'files': [
                {'path': 'demo.garns', 'source': 'module Demo {}'}]}]}))
            out.write_text('reference')
            with self.assertRaises(TypeError):
                core_parity.dump(source, out)
            with self.assertRaises(ValueError):
                core_parity.dump(source, out, 'python')
            for suffix in ([], ['python']):
                self.assertEqual(core_parity.main(['dump', str(source), str(out), *suffix]), 2)
            self.assertEqual(out.read_text(), 'reference')
            self.assertEqual(core_parity.dump(source, out, 'rust'), 0)
            self.assertIn('Demo', [item['name'] for item in json.loads(out.read_text())['dump']['symbols']])

    def test_migrated_suites_stay_independent(self):
        root = Path(__file__).resolve().parents[1]
        migrated = {
            'backend_constructor', 'candidate_carryover', 'candidate_contracts', 'native_observations', 'native_diagnostic_evidence', 'concepts_analysis',
            'export_instances', 'frontend', 'frontend_native_templates', 'import_paths',
            'guard_selection', 'shared_contracts', 'native_bundles', 'native_collections',
            'native_composition_revision', 'native_relationship_instances',
            'public_inventory', 'selection_inspection',
            'named_inheritance', 'native_candidate', 'native_type_roles', 'protocols',
            'renamer_syntax', 'report_harness', 'representations', 'specialization',
            'square_brackets', 'syntax_migration', 'validation_cli', 'values',
        }
        files = dict(sources(root))
        expected = {PurePosixPath(f'tests/test_{name}.py') for name in migrated}
        self.assertFalse(expected - files.keys())
        self.assertEqual([chain for (path, _), chain in witnesses(files).items()
                          if path in expected], [])
        self.assertEqual([chain for (path, family), chain in witnesses(files).items()
                          if path.parts[0] in ('tests', 'corpus_tests')
                          and family.startswith('garns.')], [])
