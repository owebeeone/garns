"""MongoDB 8 replica-set executor; explicit collections, validators and seed rows.

Optional dependency: PyMongo 4. Uses local-read/majority-journaled transactions so
collection/index creation is permitted. No sharded or standalone profile admitted.
"""
from contextlib import contextmanager

from pymongo import MongoClient
from pymongo.database import Database
from pymongo.read_concern import ReadConcern
from pymongo.read_preferences import Primary
from pymongo.write_concern import WriteConcern

from .model import MigrationError, Snapshot, Token, plan
from .sqlite import Applied

META = '_garns_state'


def validator(table):
    properties = {'_id': {'bsonType': 'objectId'}}
    for c in table.columns:
        kinds = ['int', 'long'] if c.kind == 'INTEGER' else ['string']
        properties[c.name] = {'bsonType': kinds+(['null'] if c.nullable else [])}
    return {'$jsonSchema': {'bsonType': 'object', 'required': [c.name for c in table.columns],
                           'additionalProperties': False, 'properties': properties}}


META_VALIDATOR = {'$jsonSchema': {'bsonType': 'object', 'additionalProperties': False,
    'required': ['_id', 'revision', 'physical', 'manifest', 'serial'],
    'properties': {'_id': {'enum': [1]}, 'revision': {'bsonType': 'string'},
                   'physical': {'bsonType': 'string'}, 'manifest': {'bsonType': 'string'},
                   'serial': {'bsonType': ['int', 'long']}}}}


class MongoDBMigrator:
    def __init__(self, database):
        if not isinstance(database, Database):
            raise MigrationError('MongoDB executor requires PyMongo Database')
        if database.name in ('admin', 'local', 'config'):
            raise MigrationError('system databases are not managed application databases')
        self.client = database.client
        hello = self.client.admin.command('hello')
        if not hello.get('setName') or hello.get('msg') == 'isdbgrid':
            raise MigrationError('MongoDB executor requires an unsharded replica set')
        if self.client.server_info()['versionArray'][0] != 8:
            raise MigrationError('MongoDB executor admits major version 8 only')
        self.database = database.with_options(read_preference=Primary(),
            read_concern=ReadConcern('local'), write_concern=WriteConcern('majority', j=True))

    def _shape(self, name, expected_validator, key=None):
        info = list(self.database.list_collections(filter={'name': name}))
        if len(info) != 1 or info[0]['type'] != 'collection':
            raise MigrationError('missing/unexpected physical collection: '+name)
        options = info[0]['options']
        if options != dict(validator=expected_validator, validationLevel='strict', validationAction='error'):
            raise MigrationError('collection validator/options drift: '+name)
        indexes = list(self.database[name].list_indexes())
        expected = [({'_id': 1}, False)]
        if key:
            expected.append(({key: 1}, True))
        actual = []
        for index in indexes:
            if set(index) - {'v', 'key', 'name', 'unique'}:
                raise MigrationError('unsupported index options: '+name)
            actual.append((dict(index['key']), index.get('unique', False)))
        if actual != expected:
            raise MigrationError('index drift: '+name)

    def _shapes(self, snapshot):
        # MongoDB disallows listCollections/listIndexes inside a transaction.
        # Called only for pre-existing objects after locking the shared marker.
        self._shape(META, META_VALIDATOR)
        for table in snapshot.tables:
            key = next(c.name for c in table.columns if c.primary)
            self._shape(table.name, validator(table), key)

    def _read(self, session):
        rows = list(self.database[META].find({}, session=session))
        if len(rows) != 1 or set(rows[0]) != {'_id', 'revision', 'physical', 'manifest', 'serial'}:
            raise MigrationError('missing or ambiguous managed state record')
        row = rows[0]
        if row['_id'] != 1 or isinstance(row['serial'], bool) or not isinstance(row['serial'], int):
            raise MigrationError('invalid managed metadata fields')
        snapshot = Snapshot.loads(row['manifest'])
        if snapshot.token != Token(snapshot.binding, row['revision'], row['physical']):
            raise MigrationError('saved manifest/hash mismatch')
        return snapshot

    def _require(self, expected, session):
        if type(expected) is not Token:
            raise MigrationError('explicit expected token required')
        previous = self._read(session)
        if previous.token != expected:
            raise MigrationError('database state does not match expected baseline')
        return previous

    def _lock(self, expected, session):
        previous = self._require(expected, session)
        result = self.database[META].update_one(
            {'_id': 1, 'revision': expected.revision, 'physical': expected.physical},
            {'$inc': {'serial': 1}}, session=session)
        if result.matched_count != 1:
            raise MigrationError('concurrent marker change')
        self._shapes(previous)
        return previous

    @contextmanager
    def _transaction(self):
        with self.client.start_session() as session:
            with session.start_transaction(read_concern=ReadConcern('local'),
                                           write_concern=WriteConcern('majority', j=True),
                                           read_preference=Primary()):
                yield session
                if not session.in_transaction:
                    raise MigrationError('transaction ended inside guarded work')

    def apply(self, candidate, *, expected=None, bootstrap=False):
        if type(candidate) is not Snapshot or type(bootstrap) is not bool:
            raise MigrationError('validated candidate and bootstrap flag required')
        with self._transaction() as session:
            if bootstrap:
                if expected is not None or META in self.database.list_collection_names():
                    raise MigrationError('bootstrap cannot replace managed state')
                previous = None
            else:
                previous = self._lock(expected, session)
            transition = plan(previous, candidate)
            existing = set(self.database.list_collection_names())
            if any(t.name in existing for t in transition.additions):
                raise MigrationError('new collection name conflicts with an existing object')
            if bootstrap:
                self.database.create_collection(META, session=session, check_exists=False,
                    validator=META_VALIDATOR, validationLevel='strict', validationAction='error')
            for table in transition.additions:
                self.database.create_collection(table.name, session=session, check_exists=False,
                    validator=validator(table), validationLevel='strict', validationAction='error')
                collection = self.database[table.name]
                key = next(c.name for c in table.columns if c.primary)
                collection.create_index([(key, 1)], unique=True, session=session)
                if table.seeds:
                    collection.insert_many([dict(zip((c.name for c in table.columns), row))
                                            for row in table.seeds], session=session)
            values = dict(_id=1, revision=candidate.token.revision, physical=candidate.token.physical,
                          manifest=candidate.dumps(), serial=0)
            if bootstrap:
                self.database[META].insert_one(values, session=session)
            elif transition.kind != 'noop':
                self.database[META].replace_one({'_id': 1}, values, session=session)
            self._require(candidate.token, session)
        return Applied(transition.kind, candidate.token,
                       tuple(sorted((t.identity, t.name) for t in candidate.tables)))

    def check(self, expected):
        with self._transaction() as session:
            self._lock(expected, session)
        return expected

    @contextmanager
    def session(self, expected):
        """Pass the yielded PyMongo session explicitly to EVERY application operation."""
        with self._transaction() as session:
            self._lock(expected, session)
            yield session
            self._require(expected, session)
