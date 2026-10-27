"""Opt-in real backend migrations. Every case owns a conspicuous disposable DB."""
from dataclasses import replace
import os
import unittest

from garns.migrations import MigrationError, Snapshot, Token, Column, Table
from live_database_support import postgres_database, mongo_database, test_name, owned_name
from test_migrations import snapshot, table


class TestDatabaseNames(unittest.TestCase):
    def test_distinct_conspicuous_names_and_exact_cleanup_check(self):
        a, b = test_name('bootstrap'), test_name('bootstrap')
        self.assertTrue(a.startswith('garns_test_'))
        self.assertNotEqual(a, b)
        owned_name(a, a)
        for name, expected in [('postgres', 'postgres'), (b, a), ('garns_test_production', 'garns_test_production')]:
            with self.assertRaises(ValueError):
                owned_name(name, expected)


class SharedLiveContract:
    def test_bootstrap_null_additive_and_no_seed_replay(self):
        first = snapshot()
        self.assertEqual(self.runner.apply(first, bootstrap=True).kind, 'bootstrap')
        self.assertEqual(self.values('companies'), [(1, 'initial')])
        self.update_name('companies', 'user change')
        self.assertEqual(self.runner.apply(first, expected=first.token).kind, 'noop')
        null = replace(first, revision='v2')
        self.assertEqual(self.runner.apply(null, expected=first.token).kind, 'null')
        added = snapshot('v3', (table(), table('user', 'users')))
        self.assertEqual(self.runner.apply(added, expected=null.token).mappings,
                         (('company', 'companies'), ('user', 'users')))
        self.assertEqual(self.values('companies'), [(1, 'user change')])
        self.assertEqual(self.values('users'), [(1, 'initial')])
        self.runner.check(added.token)

    def test_missing_wrong_and_stale_baselines_are_errors(self):
        first = snapshot()
        with self.assertRaises(MigrationError):
            self.runner.apply(first)
        self.runner.apply(first, bootstrap=True)
        for token in [None, replace(first.token, revision='bad'), replace(first.token, binding='other')]:
            with self.assertRaises(MigrationError):
                self.runner.apply(replace(first, revision='v2'), expected=token)
        with self.assertRaises(MigrationError):
            self.runner.apply(first, bootstrap=True)
        next_state = replace(first, revision='v2')
        self.runner.apply(next_state, expected=first.token)
        with self.assertRaises(MigrationError):
            self.runner.check(first.token)

    def test_removal_rename_and_seed_replacement_are_unsupported(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        for next_state in [snapshot('v2', ()), snapshot('v2', (table(name='new_name'),)),
                           snapshot('v2', (table(seeds=((2, 'replacement'),)),))]:
            with self.assertRaises(MigrationError):
                self.runner.apply(next_state, expected=first.token)
        self.runner.check(first.token)

    def test_schema_drift_is_rejected(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        self.add_drift()
        with self.assertRaises(MigrationError):
            self.runner.check(first.token)

    def test_guarded_application_error_rolls_back(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        with self.assertRaises(RuntimeError):
            with self.runner.session(first.token) as session:
                self.delete_in_session(session)
                raise RuntimeError('abort user operation')
        self.assertEqual(self.values('companies'), [(1, 'initial')])
        with self.assertRaises(MigrationError):
            with self.runner.session(replace(first.token, revision='wrong')):
                self.fail('stale application was allowed')

    def test_failed_creation_rolls_back_tables_seeds_and_marker(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        added = snapshot('v2', (table(), table('user', 'users')))
        with self.assertRaises(RuntimeError):
            self.apply_with_failure(added, first.token)
        self.assertFalse(self.has_table('users'))
        self.runner.check(first.token)
        self.runner.apply(added, expected=first.token)
        self.assertEqual(self.values('users'), [(1, 'initial')])

    def test_failed_bootstrap_leaves_no_objects_or_success_marker(self):
        with self.assertRaises(RuntimeError):
            self.apply_with_failure(snapshot(), None, bootstrap=True)
        self.assertFalse(self.has_table('_garns_state'))
        self.assertFalse(self.has_table('companies'))
        self.runner.apply(snapshot(), bootstrap=True)

    def test_corrupted_hash_never_counts_as_ready(self):
        self.runner.apply(snapshot(), bootstrap=True)
        self.corrupt_hash()
        with self.assertRaises(MigrationError):
            self.runner.check(snapshot().token)

    def test_conflicting_new_name_is_not_adopted(self):
        self.create_unrelated('companies')
        with self.assertRaises(MigrationError):
            self.runner.apply(snapshot(), bootstrap=True)
        self.assertFalse(self.has_table('_garns_state'))


@unittest.skipUnless(os.environ.get('GARNS_TEST_POSTGRES_DSN'), 'set GARNS_TEST_POSTGRES_DSN for disposable live databases')
class PostgreSQLLiveTests(SharedLiveContract, unittest.TestCase):
    def setUp(self):
        import psycopg
        from garns.migrations.postgresql import PostgreSQLMigrator
        self.resources = postgres_database(os.environ['GARNS_TEST_POSTGRES_DSN'], 'postgres')
        self.name, self.dsn = self.resources.__enter__()
        self.addCleanup(self.resources.__exit__, None, None, None)
        self.connection = psycopg.connect(self.dsn)
        self.addCleanup(self.connection.close)
        self.runner = PostgreSQLMigrator(self.connection)

    def values(self, name):
        with self.connection.transaction():
            return self.connection.execute('SELECT id, name FROM public."'+name+'" ORDER BY id').fetchall()

    def update_name(self, name, value):
        with self.connection.transaction():
            self.connection.execute('UPDATE public."'+name+'" SET name=%s', (value,))

    def add_drift(self):
        with self.connection.transaction():
            self.connection.execute('ALTER TABLE public.companies ADD COLUMN extra TEXT')

    def delete_in_session(self, session):
        session.execute('DELETE FROM public.companies')

    def create_unrelated(self, name):
        with self.connection.transaction():
            self.connection.execute('CREATE TABLE public."'+name+'" (id BIGINT)')

    def has_table(self, name):
        with self.connection.transaction():
            return bool(self.connection.execute('SELECT 1 FROM pg_catalog.pg_tables '
                        "WHERE schemaname='public' AND tablename=%s", (name,)).fetchone())

    def corrupt_hash(self):
        with self.connection.transaction():
            self.connection.execute("UPDATE public._garns_state SET revision_hash='wrong'")

    def apply_with_failure(self, candidate, expected, bootstrap=False):
        original = self.runner._execute
        def injected(statement, args=()):
            result = original(statement, args)
            if statement.startswith(('UPDATE ', 'INSERT ')) and '_garns_state' in statement:
                raise RuntimeError('after marker update, before commit')
            return result
        self.runner._execute = injected
        try:
            return self.runner.apply(candidate, expected=expected, bootstrap=bootstrap)
        finally:
            self.runner._execute = original

    def test_second_connection_cannot_pass_guard_while_migration_guard_active(self):
        import psycopg
        from garns.migrations.postgresql import PostgreSQLMigrator
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        with psycopg.connect(self.dsn, autocommit=True) as other:
            other.execute("SET lock_timeout='100ms'")
            contender = PostgreSQLMigrator(other)
            with self.runner.session(first.token):
                with self.assertRaises(psycopg.errors.LockNotAvailable):
                    contender.apply(replace(first, revision='v2'), expected=first.token)
            contender.apply(replace(first, revision='v2'), expected=first.token)
        with self.assertRaises(MigrationError):
            self.runner.check(first.token)

    def test_row_factory_and_supported_integer_range(self):
        from psycopg.rows import dict_row
        self.connection.row_factory = dict_row
        big = snapshot(tables=(table(seeds=((2**63-1, 'max'),)),))
        self.runner.apply(big, bootstrap=True)
        with self.runner.session(big.token) as c:
            self.assertEqual(c.execute('SELECT id FROM public.companies').fetchone()['id'], 2**63-1)

    def test_postgres_identifier_truncation_is_error(self):
        with self.assertRaises(MigrationError):
            self.runner.apply(snapshot(tables=(table(name='x'*64),)), bootstrap=True)
        self.assertFalse(self.has_table('_garns_state'))

    def assert_state_refuses(self, first):
        with self.assertRaises(MigrationError):
            self.runner.check(first.token)
        with self.assertRaises(MigrationError):
            with self.runner.session(first.token):
                self.fail('drifted relation was yielded to application')
        with self.assertRaises(MigrationError):
            self.runner.apply(replace(first, revision='v2'), expected=first.token)

    def test_required_nullable_representation_is_rejected_before_bootstrap(self):
        first = Snapshot('test/presence', 'v1', (Table('t', 'items', (
            Column('id', 'INTEGER', primary=True), Column('name', 'TEXT', nullable=True)), ((1, None),)),))
        with self.assertRaisesRegex(MigrationError, 'presence encoding'):
            self.runner.apply(first, bootstrap=True)
        self.assertFalse(self.has_table('items'))
        self.assertFalse(self.has_table('_garns_state'))

    def test_rewrite_rules_on_application_and_metadata_are_drift(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        for name in ('companies', '_garns_state'):
            with self.subTest(name=name):
                with self.connection.transaction():
                    self.connection.execute('CREATE RULE suppress AS ON INSERT TO public."'+name+'" DO INSTEAD NOTHING')
                self.assert_state_refuses(first)
                with self.connection.transaction():
                    self.connection.execute('DROP RULE suppress ON public."'+name+'"')
                self.runner.check(first.token)

    def test_deferrable_primary_keys_are_drift_for_tables_and_metadata(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        with self.runner.session(first.token) as c:
            c.execute("INSERT INTO public.companies VALUES (1, 'upsert') ON CONFLICT(id) DO UPDATE SET name=excluded.name")
        for name, key in [('companies', 'id'), ('_garns_state', 'singleton')]:
            for timing in ('IMMEDIATE', 'DEFERRED'):
                with self.subTest(name=name, timing=timing):
                    with self.connection.transaction():
                        self.connection.execute('ALTER TABLE public."'+name+'" DROP CONSTRAINT "'+name+'_pkey", '
                                                'ADD PRIMARY KEY ('+key+') DEFERRABLE INITIALLY '+timing)
                    self.assert_state_refuses(first)
                    with self.connection.transaction():
                        self.connection.execute('ALTER TABLE public."'+name+'" DROP CONSTRAINT "'+name+'_pkey", '
                                                'ADD PRIMARY KEY ('+key+')')
                    self.runner.check(first.token)


@unittest.skipUnless(os.environ.get('GARNS_TEST_MONGO_URI'), 'set GARNS_TEST_MONGO_URI for disposable live databases')
class MongoDBLiveTests(SharedLiveContract, unittest.TestCase):
    def setUp(self):
        from pymongo import MongoClient
        from garns.migrations.mongodb import MongoDBMigrator
        self.client = MongoClient(os.environ['GARNS_TEST_MONGO_URI'], serverSelectionTimeoutMS=3000)
        self.addCleanup(self.client.close)
        self.resources = mongo_database(self.client, 'mongodb')
        self.name, self.database = self.resources.__enter__()
        self.addCleanup(self.resources.__exit__, None, None, None)
        self.runner = MongoDBMigrator(self.database)

    def values(self, name):
        return [(r['id'], r['name']) for r in self.database[name].find().sort('id')]

    def update_name(self, name, value):
        self.database[name].update_many({}, {'$set': {'name': value}})

    def add_drift(self):
        self.database.command('collMod', 'companies', validationAction='warn')

    def delete_in_session(self, session):
        self.database.companies.delete_many({}, session=session)

    def create_unrelated(self, name):
        self.database.create_collection(name)

    def has_table(self, name):
        return name in self.database.list_collection_names()

    def corrupt_hash(self):
        self.database['_garns_state'].update_one({'_id': 1}, {'$set': {'revision': 'wrong'}})

    def apply_with_failure(self, candidate, expected, bootstrap=False):
        original = self.runner._require
        def injected(token, session):
            result = original(token, session)
            if token == candidate.token:
                raise RuntimeError('after marker update, before commit')
            return result
        self.runner._require = injected
        try:
            return self.runner.apply(candidate, expected=expected, bootstrap=bootstrap)
        finally:
            self.runner._require = original

    def test_validator_rejects_missing_null_wrong_type_and_duplicate_key(self):
        from pymongo.errors import WriteError, DuplicateKeyError
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        for row in [{'id': 2}, {'id': 2, 'name': None}, {'id': True, 'name': 'x'},
                    {'id': 2, 'name': 'x', 'extra': 'not in model'}]:
            with self.assertRaises(WriteError):
                self.database.companies.insert_one(row)
        with self.assertRaises(DuplicateKeyError):
            self.database.companies.insert_one({'id': 1, 'name': 'duplicate'})

    def test_conflicting_marker_writer_aborts_instead_of_publishing(self):
        from pymongo.errors import OperationFailure
        from garns.migrations.mongodb import MongoDBMigrator
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        contender = MongoDBMigrator(self.database)
        with self.runner.session(first.token):
            with self.assertRaises(OperationFailure):
                contender.apply(replace(first, revision='v2'), expected=first.token)
        self.runner.check(first.token)
        contender.apply(replace(first, revision='v2'), expected=first.token)

    def test_extra_index_is_drift(self):
        first = snapshot()
        self.runner.apply(first, bootstrap=True)
        self.database.companies.create_index('name')
        with self.assertRaises(MigrationError):
            self.runner.check(first.token)

    def test_required_nullable_field_distinguishes_omission_from_explicit_null(self):
        from pymongo.errors import WriteError
        first = Snapshot('test/presence', 'v1', (Table('t', 'items', (
            Column('id', 'INTEGER', primary=True), Column('name', 'TEXT', nullable=True)), ((1, None),)),))
        self.runner.apply(first, bootstrap=True)
        with self.assertRaises(WriteError):
            with self.runner.session(first.token) as session:
                self.database.items.insert_one({'id': 2}, session=session)
        with self.runner.session(first.token) as session:
            self.database.items.insert_one({'id': 2, 'name': None}, session=session)
        self.assertEqual(self.database.items.find_one({'id': 2})['name'], None)


if __name__ == '__main__':
    unittest.main()
