"""Real-file tests for the initial physical migration API and its state guards."""
from dataclasses import replace
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import unittest

from garns.migrations import Column, MigrationError, Snapshot, Table, Token, SQLiteMigrator, plan
from garns.migrations.sqlite import META_SQL


def table(identity='company', name='companies', seeds=((1, 'initial'),)):
    return Table(identity, name, (Column('id', 'INTEGER', primary=True),
                                 Column('name', 'TEXT')), seeds)


def snapshot(revision='v1', tables=None, binding='test/crm'):
    return Snapshot(binding, revision, (table(),) if tables is None else tables)


class ModelTests(unittest.TestCase):
    def test_round_trip_canonical_order_and_hash_domains(self):
        a, b = table(), table('user', 'users')
        first = snapshot(tables=(a, b))
        second = snapshot(tables=(b, a))
        self.assertEqual(first.dumps(), second.dumps())
        self.assertEqual(Snapshot.loads(first.dumps()), first)
        self.assertEqual(first.token, second.token)
        changed_revision = replace(first, revision='v2')
        self.assertNotEqual(first.token.revision, changed_revision.token.revision)
        self.assertEqual(first.token.physical, changed_revision.token.physical)
        seeded = snapshot(tables=(replace(a, seeds=((1, 'other'),)), b))
        self.assertNotEqual(first.token.revision, seeded.token.revision)
        self.assertEqual(first.token.physical, seeded.token.physical)

    def test_rejects_unknown_noncanonical_saved_format(self):
        text = snapshot().dumps()
        for broken in ['{}', text+' ', text.replace('garns-physical-v1', 'future'),
                       text.replace('"primary":true', '"primary":1')]:
            with self.subTest(broken=broken), self.assertRaises(MigrationError):
                Snapshot.loads(broken)

    def test_identifiers_duplicate_ids_and_names(self):
        for name in ['bad";DROP TABLE x;', '_garns_state', 'sqlite_users', '', 'two words']:
            with self.subTest(name=name), self.assertRaises(MigrationError):
                table(name=name)
        for tables in [(table(), table()), (table(), table('other', 'COMPANIES'))]:
            with self.assertRaises(MigrationError):
                snapshot(tables=tables)
        with self.assertRaises(MigrationError):
            Table('x', 'xs', (Column('Id', 'TEXT', primary=True), Column('id', 'TEXT')))

    def test_seed_types_keys_and_presence(self):
        for rows in [((True, 'x'),), ((2**63, 'x'),), ((1, None),), ((1, 'x'), (1, 'y')),
                     ((1,),), ((None, 'x'),), ((1, 2),)]:
            with self.subTest(rows=rows), self.assertRaises(MigrationError):
                table(seeds=rows)
        for columns in [(), (Column('a', 'TEXT'),),
                        (Column('a', 'TEXT', primary=True), Column('b', 'TEXT', primary=True))]:
            with self.assertRaises(MigrationError):
                Table('x', 'xs', columns)
        nullable = Table('x', 'xs', (Column('id', 'TEXT', primary=True),
                                    Column('value', 'TEXT', nullable=True)), (('x', None),))
        self.assertIsNone(nullable.seeds[0][1])

    def test_only_supported_transitions_are_classified(self):
        first = snapshot()
        self.assertEqual(plan(None, first).kind, 'bootstrap')
        self.assertEqual(plan(first, first).kind, 'noop')
        self.assertEqual(plan(first, replace(first, revision='v2')).kind, 'null')
        added = snapshot('v2', (table(), table('user', 'users')))
        self.assertEqual(plan(first, added).kind, 'additive')
        for next_state in [snapshot('v2', ()), snapshot('v2', (table(name='new_name'),)),
                           snapshot('v2', (table(seeds=((2, 'different'),)),)),
                           replace(first, binding='production/crm'),
                           snapshot('v2', (replace(table(), columns=(Column('id', 'TEXT', primary=True),
                                                                    Column('name', 'TEXT')),
                                                   seeds=(('1', 'initial'),)),))]:
            with self.subTest(next_state=next_state), self.assertRaises(MigrationError):
                plan(first, next_state)


class SQLiteMigrationTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.path = str(Path(self.tmp.name)/'application.sqlite')
        self.db = sqlite3.connect(self.path)
        self.runner = SQLiteMigrator(self.db)
        self.first = snapshot()

    def tearDown(self):
        self.db.close()
        self.tmp.cleanup()

    def install(self):
        return self.runner.apply(self.first, bootstrap=True)

    def names(self):
        return [r[0] for r in self.db.execute('SELECT name FROM sqlite_master')]

    def test_bootstrap_returns_real_mapping_and_is_durable(self):
        applied = self.install()
        self.assertEqual(applied.kind, 'bootstrap')
        self.assertEqual(applied.mappings, (('company', 'companies'),))
        self.assertEqual(self.db.execute('SELECT * FROM companies').fetchall(), [(1, 'initial')])
        with sqlite3.connect(self.path) as other:
            self.assertEqual(SQLiteMigrator(other).check(self.first.token), self.first.token)

    def test_noop_and_null_never_replay_seed_or_overwrite_user_edits(self):
        self.install()
        self.db.execute("UPDATE companies SET name='user edit'")
        self.db.commit()
        self.assertEqual(self.runner.apply(self.first, expected=self.first.token).kind, 'noop')
        next_state = replace(self.first, revision='v2')
        self.assertEqual(self.runner.apply(next_state, expected=self.first.token).kind, 'null')
        self.assertEqual(self.db.execute('SELECT name FROM companies').fetchone()[0], 'user edit')
        with self.assertRaises(MigrationError):
            self.runner.check(self.first.token)
        self.runner.check(next_state.token)

    def test_additive_initializes_only_new_tables(self):
        self.install()
        self.db.execute('DELETE FROM companies')
        self.db.commit()
        next_state = snapshot('v2', (table(), table('user', 'users', ((1, 'Alice'), (2, 'Bob')))))
        result = self.runner.apply(next_state, expected=self.first.token)
        self.assertEqual(result.kind, 'additive')
        self.assertEqual(len(result.mappings), 2)
        self.assertEqual(self.db.execute('SELECT * FROM companies').fetchall(), [])
        self.assertEqual(self.db.execute('SELECT name FROM users ORDER BY id').fetchall(), [('Alice',), ('Bob',)])
        self.runner.apply(next_state, expected=next_state.token)
        self.assertEqual(self.db.execute('SELECT count(*) FROM users').fetchone()[0], 2)

    def test_missing_wrong_stale_and_other_binding_baselines_refused(self):
        with self.assertRaises(MigrationError):
            self.runner.apply(self.first)
        self.install()
        for expected in [None, Token(self.first.binding, 'wrong', self.first.token.physical),
                         Token('other', self.first.token.revision, self.first.token.physical)]:
            with self.subTest(expected=expected), self.assertRaises(MigrationError):
                self.runner.apply(replace(self.first, revision='v2'), expected=expected)
        with self.assertRaises(MigrationError):
            self.runner.apply(self.first, bootstrap=True)
        with self.assertRaises(MigrationError):
            self.runner.apply(replace(self.first, binding='other'), expected=self.first.token)
        self.runner.check(self.first.token)

    def test_bootstrap_does_not_adopt_conflicting_objects(self):
        self.db.execute('CREATE TABLE companies (id INTEGER)')
        self.db.commit()
        with self.assertRaises(MigrationError):
            self.install()
        self.assertNotIn('_garns_state', self.names())
        self.assertEqual(self.db.execute('PRAGMA table_info(companies)').fetchall()[0][2], 'INTEGER')

    def test_unrelated_tables_can_coexist(self):
        self.db.execute('CREATE TABLE unrelated (id INTEGER)')
        self.db.commit()
        self.install()
        self.assertIn('unrelated', self.names())

    def test_corrupt_or_missing_metadata_is_not_bootstrap(self):
        self.db.execute(META_SQL)
        self.db.commit()
        with self.assertRaises(MigrationError):
            self.install()
        self.assertEqual(self.db.execute('SELECT count(*) FROM _garns_state').fetchone()[0], 0)

    def test_manifest_hash_mismatch_fails_closed(self):
        self.install()
        self.db.execute("UPDATE _garns_state SET revision_hash='wrong'")
        self.db.commit()
        with self.assertRaises(MigrationError):
            self.runner.check(self.first.token)

    def test_existing_contract_change_or_mapping_rename_is_rejected(self):
        self.install()
        for candidate in [snapshot('v2', ()), snapshot('v2', (table(name='companies_new'),)),
                          snapshot('v2', (table(seeds=((1, 'reseed'),)),))]:
            with self.assertRaises(MigrationError):
                self.runner.apply(candidate, expected=self.first.token)
        self.runner.check(self.first.token)

    def test_managed_schema_drift_blocks_even_null_transition(self):
        self.install()
        self.db.execute('ALTER TABLE companies ADD COLUMN unexpected TEXT')
        self.db.commit()
        with self.assertRaises(MigrationError):
            self.runner.apply(replace(self.first, revision='v2'), expected=self.first.token)

    def test_injected_trigger_or_index_is_drift(self):
        self.install()
        self.db.execute('CREATE INDEX surprise ON companies(name)')
        self.db.commit()
        with self.assertRaises(MigrationError):
            self.runner.check(self.first.token)
        self.db.execute('DROP INDEX surprise')
        self.db.execute('CREATE TRIGGER surprise AFTER INSERT ON companies BEGIN DELETE FROM companies; END')
        self.db.commit()
        with self.assertRaises(MigrationError):
            self.runner.check(self.first.token)

    def test_addition_name_collision_rolls_back_without_publishing(self):
        self.install()
        self.db.execute('CREATE VIEW users AS SELECT id FROM companies')
        self.db.commit()
        candidate = snapshot('v2', (table(), table('user', 'users')))
        with self.assertRaises(MigrationError):
            self.runner.apply(candidate, expected=self.first.token)
        self.runner.check(self.first.token)

    def test_insert_failure_rolls_back_ddl_seeds_and_metadata(self):
        # Force a real driver failure after CREATE and INSERT, not a preflight refusal.
        self.install()
        candidate = snapshot('v2', (table(), table('user', 'users')))
        def deny_insert(action, arg1, arg2, db, trigger):
            return sqlite3.SQLITE_DENY if action == sqlite3.SQLITE_INSERT and arg1 == 'users' else sqlite3.SQLITE_OK
        self.db.set_authorizer(deny_insert)
        with self.assertRaises(sqlite3.DatabaseError):
            self.runner.apply(candidate, expected=self.first.token)
        self.db.set_authorizer(None)
        self.assertNotIn('users', self.names())
        self.runner.check(self.first.token)
        self.runner.apply(candidate, expected=self.first.token)

    def test_failed_bootstrap_leaves_no_marker_or_application_table(self):
        def deny_publish(action, arg1, arg2, db, trigger):
            return sqlite3.SQLITE_DENY if action == sqlite3.SQLITE_INSERT and arg1 == '_garns_state' else sqlite3.SQLITE_OK
        self.db.set_authorizer(deny_publish)
        with self.assertRaises(sqlite3.DatabaseError):
            self.install()
        self.db.set_authorizer(None)
        self.assertEqual(self.names(), [])
        self.install()

    def test_stale_competing_transition_and_session_fence(self):
        self.install()
        other = sqlite3.connect(self.path, timeout=0)
        self.addCleanup(other.close)
        contender = SQLiteMigrator(other)
        candidate = replace(self.first, revision='v2')
        with self.runner.session(self.first.token) as session:
            self.assertEqual(session.execute('SELECT count(*) FROM companies').fetchone()[0], 1)
            with self.assertRaises(sqlite3.OperationalError):
                contender.apply(candidate, expected=self.first.token)
        contender.apply(candidate, expected=self.first.token)
        with self.assertRaises(MigrationError):
            self.runner.apply(replace(self.first, revision='v3'), expected=self.first.token)
        with self.assertRaises(MigrationError):
            with self.runner.session(self.first.token):
                self.fail('stale application was allowed into guarded work')

    def test_session_failure_rolls_back_application_work(self):
        self.install()
        with self.assertRaises(RuntimeError):
            with self.runner.session(self.first.token) as session:
                session.execute('DELETE FROM companies')
                raise RuntimeError('aborted app request')
        self.assertEqual(self.db.execute('SELECT count(*) FROM companies').fetchone()[0], 1)

    def test_rejects_caller_transactions_temp_shadow_and_unsafe_flags(self):
        self.db.execute('BEGIN')
        with self.assertRaises(MigrationError):
            self.install()
        self.db.rollback()
        self.db.execute('CREATE TEMP TABLE companies (id INTEGER)')
        with self.assertRaises(MigrationError):
            self.install()
        self.db.execute('DROP TABLE temp.companies')
        for pragma in ['writable_schema', 'ignore_check_constraints']:
            self.db.execute('PRAGMA '+pragma+'=ON')
            # Some SQLite builds prohibit enabling unsafe pragmas altogether.
            if not self.db.execute('PRAGMA '+pragma).fetchone()[0]:
                continue
            with self.assertRaises(MigrationError):
                self.install()
            self.db.execute('PRAGMA '+pragma+'=OFF')

    @unittest.skipUnless(sys.version_info >= (3, 12), 'autocommit keyword requires Python 3.12')
    def test_autocommit_connection_explicit_transactions_are_durable(self):
        self.db.close()
        self.db = sqlite3.connect(self.path, autocommit=True)
        self.runner = SQLiteMigrator(self.db)
        self.install()
        with sqlite3.connect(self.path) as other:
            SQLiteMigrator(other).check(self.first.token)

    def test_isolation_level_none_explicit_transactions_are_durable(self):
        self.db.close()
        self.db = sqlite3.connect(self.path, isolation_level=None)
        self.runner = SQLiteMigrator(self.db)
        self.install()
        with sqlite3.connect(self.path) as other:
            SQLiteMigrator(other).check(self.first.token)

    def test_application_row_factory_does_not_change_internal_verification(self):
        self.db.row_factory = sqlite3.Row
        self.install()
        self.runner.apply(self.first, expected=self.first.token)
        next_state = replace(self.first, revision='v2')
        self.runner.apply(next_state, expected=self.first.token)
        added = snapshot('v3', (table(), table('user', 'users')))
        self.runner.apply(added, expected=next_state.token)
        self.runner.check(added.token)
        with self.runner.session(added.token) as session:
            row = session.execute('SELECT name FROM companies').fetchone()
            self.assertIsInstance(row, sqlite3.Row)
            self.assertEqual(row['name'], 'initial')
        self.assertIs(self.db.row_factory, sqlite3.Row)
        self.db.execute('ALTER TABLE companies ADD COLUMN unexpected TEXT')
        self.db.commit()
        with self.assertRaises(MigrationError):
            self.runner.check(added.token)

    def test_failed_commit_does_not_publish_candidate(self):
        self.install()
        candidate = snapshot('v2', (table(), table('user', 'users')))
        def deny_commit(action, arg1, arg2, db, trigger):
            return sqlite3.SQLITE_DENY if action == sqlite3.SQLITE_TRANSACTION and arg1 == 'COMMIT' else sqlite3.SQLITE_OK
        self.db.set_authorizer(deny_commit)
        with self.assertRaises(sqlite3.DatabaseError):
            self.runner.apply(candidate, expected=self.first.token)
        self.db.set_authorizer(None)
        self.assertNotIn('users', self.names())
        self.runner.check(self.first.token)

    def test_unsafe_durability_configuration_is_refused(self):
        self.db.execute('PRAGMA synchronous=OFF')
        with self.assertRaises(MigrationError):
            self.install()
        self.db.execute('PRAGMA synchronous=FULL')
        self.db.execute('PRAGMA journal_mode=MEMORY')
        with self.assertRaises(MigrationError):
            self.install()

    def test_attached_database_is_refused(self):
        self.db.execute("ATTACH DATABASE ':memory:' AS other")
        with self.assertRaises(MigrationError):
            self.install()

    def test_process_death_before_commit_leaves_no_partial_bootstrap(self):
        code = '''import os, sqlite3, sys
from garns.migrations import Column, Table, Snapshot, SQLiteMigrator
c=sqlite3.connect(sys.argv[1])
def interrupt(action, a, b, db, trigger):
    if action == sqlite3.SQLITE_INSERT and a == '_garns_state':
        os._exit(17)
    return sqlite3.SQLITE_OK
c.set_authorizer(interrupt)
s=Snapshot('test/crm', 'v1', (Table('company', 'companies', (Column('id', 'INTEGER', primary=True),), ((1,),)),))
SQLiteMigrator(c).apply(s, bootstrap=True)
'''
        result = subprocess.run([sys.executable, '-c', code, self.path], capture_output=True)
        self.assertEqual(result.returncode, 17, result.stderr)
        self.assertEqual(self.names(), [])
        self.install()


if __name__ == '__main__':
    unittest.main()
