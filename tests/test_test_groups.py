"""Test selection must keep actual databases and slow corpus outside quick CI."""
from contextlib import redirect_stderr, redirect_stdout
import io
import os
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

    def test_repeated_groups_are_not_run_twice(self):
        self.assertEqual(run_tests.expand_groups(['unit', 'sqlite', 'unit']), ['unit', 'sqlite'])
        self.assertEqual(run_tests.expand_groups(['all']), list(run_tests.GROUPS))


if __name__ == '__main__':
    unittest.main()
