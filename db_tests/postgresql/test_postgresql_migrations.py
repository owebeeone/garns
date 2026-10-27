"""Explicit postgresql integration suite; a configured server is required."""
from dataclasses import replace
import os
import unittest
from garns.migrations import MigrationError, Snapshot, Token, Column, Table
from live_database_support import postgres_database
from live_migration_contract import SharedLiveContract
from migration_support import snapshot, table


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


if __name__ == "__main__":
    unittest.main()
