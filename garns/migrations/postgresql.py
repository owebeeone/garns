"""PostgreSQL transactional executor for the bounded physical migration model.

Optional dependency: psycopg 3. One managed binding per selected schema.
"""
from contextlib import contextmanager

from psycopg import Connection
from psycopg.pq import TransactionStatus
from psycopg.rows import tuple_row

from .model import MigrationError, Snapshot, Token, identifier, plan
from .sqlite import Applied, quoted

META = '_garns_state'
LOCK_KEY = 0x4741524E535631


class PostgreSQLMigrator:
    def __init__(self, connection, namespace='public'):
        if not isinstance(connection, Connection):
            raise MigrationError('PostgreSQL executor requires psycopg 3 Connection')
        if connection.info.server_version // 10000 not in (17, 18):
            raise MigrationError('PostgreSQL executor admits major versions 17 and 18 only')
        identifier(namespace)
        if namespace.startswith('pg_') or namespace == 'information_schema':
            raise MigrationError('system schemas are not managed application namespaces')
        self.connection, self.namespace = connection, namespace

    def _execute(self, statement, args=()):
        cur = self.connection.cursor(row_factory=tuple_row)
        cur.execute(statement, args)
        return cur

    def _name(self, name):
        return quoted(self.namespace)+'.'+quoted(name)

    @contextmanager
    def _transaction(self):
        if self.connection.info.transaction_status != TransactionStatus.IDLE:
            raise MigrationError('finish caller transaction before migration/session')
        with self.connection.transaction():
            self._execute('SET TRANSACTION ISOLATION LEVEL READ COMMITTED')
            self._execute('SELECT pg_catalog.pg_advisory_xact_lock(%s)', (LOCK_KEY,))
            self._execute('SET LOCAL synchronous_commit = on')
            if not self._execute('SELECT 1 FROM pg_catalog.pg_namespace WHERE nspname=%s',
                                 (self.namespace,)).fetchone():
                raise MigrationError('managed schema must exist explicitly')
            yield
            if self.connection.info.transaction_status != TransactionStatus.INTRANS:
                raise MigrationError('transaction ended inside guarded work')

    def _exists(self, name):
        return self._execute('SELECT c.relkind FROM pg_catalog.pg_class c '
                             'JOIN pg_catalog.pg_namespace n ON n.oid=c.relnamespace '
                             'WHERE n.nspname=%s AND c.relname=%s', (self.namespace, name)).fetchone()

    def _admit(self, snapshot):
        for table in snapshot.tables:
            if any(c.nullable for c in table.columns):
                raise MigrationError('PostgreSQL required nullable fields need explicit presence encoding; '
                                     'unsupported in this physical adapter: '+table.name)

    def _shape(self, name, columns, metadata=False):
        if self._exists(name) != ('r',):
            raise MigrationError('missing or unexpected physical relation: '+name)
        oid = self._execute('SELECT c.oid FROM pg_catalog.pg_class c JOIN pg_catalog.pg_namespace n '
                            'ON n.oid=c.relnamespace WHERE n.nspname=%s AND c.relname=%s',
                            (self.namespace, name)).fetchone()[0]
        attrs = self._execute('SELECT a.attname, pg_catalog.format_type(a.atttypid,a.atttypmod), '
            'a.attnotnull, a.atthasdef, a.attidentity, a.attgenerated, '
            'a.attcollation=t.typcollation, a.attnum FROM pg_catalog.pg_attribute a '
            'JOIN pg_catalog.pg_type t ON t.oid=a.atttypid '
            'WHERE a.attrelid=%s AND a.attnum>0 AND NOT a.attisdropped ORDER BY a.attnum', (oid,)).fetchall()
        expected = [(c.name, 'bigint' if c.kind == 'INTEGER' else 'text', not c.nullable,
                     False, '', '', True, i+1) for i, c in enumerate(columns)]
        if attrs != expected:
            raise MigrationError('physical column drift: '+name)
        constraints = self._execute('SELECT contype, conkey, pg_catalog.pg_get_constraintdef(oid), '
            'condeferrable, condeferred, convalidated '
            "FROM pg_catalog.pg_constraint WHERE conrelid=%s AND contype <> 'n' ORDER BY contype", (oid,)).fetchall()
        if any(row[3:] != (False, False, True) for row in constraints):
            raise MigrationError('unsupported constraint timing or validation state: '+name)
        constraints = [row[:3] for row in constraints]
        key = next(i+1 for i, c in enumerate(columns) if c.primary)
        if metadata:
            valid = (len(constraints) == 2 and constraints[0] == ('c', [1], 'CHECK ((singleton = 1))')
                     and constraints[1][0:2] == ('p', [key]))
        else:
            valid = len(constraints) == 1 and constraints[0][0:2] == ('p', [key])
        if not valid:
            raise MigrationError('physical constraint drift: '+name)
        if self._execute('SELECT 1 FROM pg_catalog.pg_trigger WHERE tgrelid=%s AND NOT tgisinternal',
                         (oid,)).fetchone():
            raise MigrationError('unexpected managed trigger: '+name)
        if self._execute('SELECT 1 FROM pg_catalog.pg_rewrite WHERE ev_class=%s', (oid,)).fetchone():
            raise MigrationError('unexpected managed rewrite rule: '+name)
        indexes = self._execute('SELECT indisprimary, indisunique, indisvalid, indisready, indimmediate '
                                'FROM pg_catalog.pg_index WHERE indrelid=%s', (oid,)).fetchall()
        if indexes != [(True, True, True, True, True)]:
            raise MigrationError('unexpected managed index: '+name)
        flags = self._execute('SELECT relrowsecurity, relforcerowsecurity, relispartition, relpersistence, relhassubclass '
                             'FROM pg_catalog.pg_class WHERE oid=%s', (oid,)).fetchone()
        if flags != (False, False, False, 'p', False) or self._execute(
                'SELECT 1 FROM pg_catalog.pg_inherits WHERE inhrelid=%s', (oid,)).fetchone():
            raise MigrationError('unsupported physical table flags: '+name)

    def _meta_columns(self):
        from .model import Column
        return (Column('singleton', 'INTEGER', primary=True), Column('revision_hash', 'TEXT'),
                Column('physical_hash', 'TEXT'), Column('manifest', 'TEXT'))

    def _load(self):
        if not self._exists(META):
            return None
        self._shape(META, self._meta_columns(), metadata=True)
        rows = self._execute('SELECT singleton, revision_hash, physical_hash, manifest FROM '+self._name(META)).fetchall()
        if len(rows) != 1 or rows[0][0] != 1:
            raise MigrationError('missing or ambiguous managed state record')
        _, revision, physical, text = rows[0]
        previous = Snapshot.loads(text)
        self._admit(previous)
        if previous.token != Token(previous.binding, revision, physical):
            raise MigrationError('saved manifest/hash mismatch')
        for table in previous.tables:
            self._shape(table.name, table.columns)
        return previous

    def _require(self, expected):
        if type(expected) is not Token:
            raise MigrationError('explicit expected token required')
        previous = self._load()
        if previous is None or previous.token != expected:
            raise MigrationError('database state does not match expected baseline')
        return previous

    def apply(self, candidate, *, expected=None, bootstrap=False):
        if type(candidate) is not Snapshot or type(bootstrap) is not bool:
            raise MigrationError('validated candidate and bootstrap flag required')
        self._admit(candidate)
        with self._transaction():
            if bootstrap:
                if expected is not None or self._load() is not None:
                    raise MigrationError('bootstrap cannot replace managed state')
                previous = None
            else:
                previous = self._require(expected)
            transition = plan(previous, candidate)
            for table in transition.additions:
                if len(table.name.encode()) > 63 or any(len(c.name.encode()) > 63 for c in table.columns):
                    raise MigrationError('PostgreSQL identifier would be truncated')
                if self._exists(table.name):
                    raise MigrationError('new table name conflicts: '+table.name)
            if bootstrap:
                self._execute('CREATE TABLE '+self._name(META)+' (singleton BIGINT NOT NULL PRIMARY KEY '
                              'CHECK (singleton=1), revision_hash TEXT NOT NULL, physical_hash TEXT NOT NULL, '
                              'manifest TEXT NOT NULL)')
            for table in transition.additions:
                fields = [quoted(c.name)+(' BIGINT' if c.kind == 'INTEGER' else ' TEXT')+
                          ('' if c.nullable else ' NOT NULL')+(' PRIMARY KEY' if c.primary else '')
                          for c in table.columns]
                self._execute('CREATE TABLE '+self._name(table.name)+' ('+', '.join(fields)+')')
                with self.connection.cursor() as cur:
                    cur.executemany('INSERT INTO '+self._name(table.name)+' VALUES ('+
                                    ', '.join('%s' for _ in table.columns)+')', table.seeds)
            if transition.kind != 'noop':
                values = (candidate.token.revision, candidate.token.physical, candidate.dumps())
                if bootstrap:
                    self._execute('INSERT INTO '+self._name(META)+' VALUES (1, %s, %s, %s)', values)
                else:
                    self._execute('UPDATE '+self._name(META)+' SET revision_hash=%s, physical_hash=%s, '
                                  'manifest=%s WHERE singleton=1', values)
            self._require(candidate.token)
        return Applied(transition.kind, candidate.token,
                       tuple(sorted((t.identity, t.name) for t in candidate.tables)))

    def check(self, expected):
        with self._transaction():
            self._require(expected)
        return expected

    @contextmanager
    def session(self, expected):
        with self._transaction():
            self._require(expected)
            yield self.connection
            self._require(expected)
