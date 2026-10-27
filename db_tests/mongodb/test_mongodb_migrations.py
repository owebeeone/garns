"""Explicit mongodb integration suite; a configured server is required."""
from dataclasses import replace
import os
import unittest
from garns.migrations import MigrationError, Snapshot, Token, Column, Table
from live_database_support import mongo_database
from live_migration_contract import SharedLiveContract
from migration_support import snapshot, table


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


if __name__ == "__main__":
    unittest.main()
