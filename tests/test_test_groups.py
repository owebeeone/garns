"""Test selection must keep actual databases and slow corpus outside quick CI."""
from contextlib import redirect_stderr, redirect_stdout
import io
import os
import subprocess
from zipfile import ZipFile
import unittest
from unittest.mock import patch

from tools import run_tests


CORPUS_CLASSES = {
    'InventoryGenerators',
    'PublicApplicationCorpusTests',
    'ReadEvidenceTests',
    'RelationshipTranslations',
}


class TestGroupSelection(unittest.TestCase):
    def test_default_discovery_contains_no_database_or_slow_corpus_cases(self):
        with patch('sqlite3.connect', side_effect=AssertionError('discovery opened a database')):
            suite = run_tests.build_suite(['unit'])
        ids = [case.id() for case in run_tests.cases(suite)]
        self.assertTrue(any('ModelTests' in name for name in ids))
        self.assertTrue(any('TestDatabaseNames' in name for name in ids))
        self.assertFalse(any('SQLiteMigrationTests' in name for name in ids))
        self.assertFalse(any('PostgreSQLLiveTests' in name for name in ids))
        self.assertFalse(any('MongoDBLiveTests' in name for name in ids))
        self.assertEqual({name.split('.')[-2] for name in ids} & CORPUS_CLASSES, set())

    def test_groups_discover_only_their_explicit_cases(self):
        expected = {'sqlite': ('SQLiteMigrationTests', 24),
                    'postgresql': ('PostgreSQLLiveTests', 15),
                    'mongodb': ('MongoDBLiveTests', 13),
                    'corpus': (CORPUS_CLASSES, None)}
        for group, (classname, count) in expected.items():
            with self.subTest(group=group):
                ids = [case.id() for case in run_tests.cases(run_tests.build_suite([group]))]
                self.assertTrue(ids)
                classes = classname if isinstance(classname, set) else {classname}
                self.assertEqual({name.split(".")[-2] for name in ids}, classes)
                if count is not None:
                    self.assertEqual(len(ids), count)

    def test_explicit_live_group_requires_configuration_instead_of_silent_skips(self):
        for group, (variable, _) in run_tests.REQUIRES.items():
            with self.subTest(group=group), patch.dict(os.environ, {}, clear=True):
                stream = io.StringIO()
                with redirect_stderr(stream), self.assertRaises(SystemExit) as caught:
                    run_tests.main([group])
                self.assertEqual(caught.exception.code, 2)
                self.assertIn(variable, stream.getvalue())

    def test_listing_live_group_needs_no_server_or_driver_connection(self):
        with patch.dict(os.environ, {}, clear=True), redirect_stdout(io.StringIO()) as stream:
            self.assertEqual(run_tests.main(['postgresql', '--list']), 0)
        self.assertIn('PostgreSQLLiveTests', stream.getvalue())

    def test_legacy_is_isolated_and_missing_history_fails_closed(self):
        with self.assertRaisesRegex(ValueError, 'isolated'):
            run_tests.build_suite(['legacy'])
        with patch.object(run_tests.subprocess, 'run', side_effect=FileNotFoundError), \
                redirect_stderr(io.StringIO()) as errors:
            self.assertEqual(run_tests.main(['legacy', '--list']), 2)
        self.assertIn(run_tests.LEGACY_REVISION, errors.getvalue())

    def test_combined_run_propagates_legacy_failure(self):
        with patch.object(run_tests, 'run_legacy', return_value=1) as archive, \
                redirect_stderr(io.StringIO()), redirect_stdout(io.StringIO()):
            self.assertEqual(run_tests.main(['unit', 'legacy', '--pattern=test_shape_rules.py']), 1)
        archive.assert_called_once()
        self.assertEqual(archive.call_args.args[0].pattern, 'test_shape_rules.py')

    def test_combined_patterns_count_matches_across_processes(self):
        # A synthetic archive keeps ordinary discovery independent of Git history.
        real_run = subprocess.run
        child_logs = []

        def dispatch(command, **kw):
            if command[0] == 'git':
                with ZipFile(command[command.index('-o') + 1], 'w') as snapshot:
                    snapshot.writestr('tools/run_tests.py',
                                      'import unittest\n'
                                      'def build_suite(groups, pattern):\n'
                                      '    return unittest.TestLoader().discover("legacy_tests", pattern)\n'
                                      'def cases(suite):\n'
                                      '    for t in suite:\n'
                                      '        if isinstance(t, unittest.TestSuite): yield from cases(t)\n'
                                      '        else: yield t\n')
                    snapshot.writestr('legacy_tests/test_shape_legacy.py',
                                      'import unittest\nclass Legacy(unittest.TestCase):\n'
                                      '    def test_historical(self): pass\n')
                return subprocess.CompletedProcess(command, 0)
            result = real_run(command, capture_output=True, text=True, **kw)
            child_logs.append(result.stdout + result.stderr)
            return result

        with patch.object(run_tests.subprocess, 'run', side_effect=dispatch):
            for pattern, current, old in [('test_shape_rules.py', True, False),
                                          ('test_shape_legacy.py', False, True),
                                          ('test_shape*.py', True, True),
                                          ('test_no_such_suite.py', False, False)]:
                for flags in (['--list'], ['--verbose']):
                    log = io.StringIO()
                    with self.subTest(pattern=pattern, flags=flags), redirect_stdout(log), redirect_stderr(log):
                        child_logs.clear()
                        result = run_tests.main(['unit', 'legacy', '--pattern', pattern, *flags])
                        self.assertEqual(result, 0 if current or old else 2)
                        self.assertEqual('test_shape_rules.' in log.getvalue(), current)
                        self.assertEqual(len(child_logs), 1)
                        self.assertEqual('test_historical' in child_logs[0], old)

    def test_repeated_groups_are_not_run_twice(self):
        self.assertEqual(run_tests.expand_groups(['unit', 'sqlite', 'unit']), ['unit', 'sqlite'])
        self.assertEqual(run_tests.expand_groups(['all']), list(run_tests.GROUPS))


if __name__ == '__main__':
    unittest.main()
