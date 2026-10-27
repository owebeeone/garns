"""Atomic SQLite bootstrap/null/additive transitions for explicit physical inputs."""
from contextlib import contextmanager
from dataclasses import dataclass
import sqlite3

from .model import MigrationError, Snapshot, Token, plan

META = '_garns_state'
META_SQL = ('CREATE TABLE "_garns_state" ("singleton" INTEGER NOT NULL PRIMARY KEY '
            'CHECK ("singleton" = 1), "revision_hash" TEXT NOT NULL, '
            '"physical_hash" TEXT NOT NULL, "manifest" TEXT NOT NULL) STRICT')


def quoted(name):
    # Names originate only in validated Column/Table objects or constants.
    return '"'+name.replace('"', '""')+'"'


def create_sql(table):
    fields = []
    for c in table.columns:
        fields.append(quoted(c.name)+' '+c.kind+('' if c.nullable else ' NOT NULL')+
                      (' PRIMARY KEY' if c.primary else ''))
    return 'CREATE TABLE '+quoted(table.name)+' ('+', '.join(fields)+') STRICT'


@dataclass(frozen=True)
class Applied:
    kind: str
    token: Token
    # (persistent relation identity, actual main-database table name)
    mappings: tuple[tuple[str, str], ...]


class SQLiteMigrator:
    """One managed binding per SQLite main database; caller owns connection lifetime.

    Use maintenance mode for migrations. `session` fences cooperating work for its
    transaction only; `check` is a point-in-time diagnostic, not a lifetime lease.
    Never share the connection concurrently or commit inside `session`.
    """

    def __init__(self, connection):
        if not isinstance(connection, sqlite3.Connection):
            raise MigrationError('SQLite executor requires a SQLite connection')
        if sqlite3.sqlite_version_info < (3, 37, 0):
            raise MigrationError('SQLite STRICT tables require SQLite 3.37.0 or later')
        # Python 3.12 autocommit=True makes Connection.commit()/rollback() no-ops.
        # This executor uses explicit SQL transaction boundaries in every mode.
        self.connection = connection

    @contextmanager
    def _transaction(self):
        c = self.connection
        if c.in_transaction:
            raise MigrationError('caller transaction must finish before migration/session')
        if c.execute('PRAGMA main.journal_mode').fetchone()[0] not in (
                'delete', 'truncate', 'persist', 'wal'):
            raise MigrationError('persistent rollback journal or WAL is required')
        if c.execute('PRAGMA main.synchronous').fetchone()[0] not in (2, 3):
            raise MigrationError('synchronous FULL or EXTRA is required')
        if any(row[1] not in ('main', 'temp') for row in c.execute('PRAGMA database_list')):
            raise MigrationError('attached databases are outside this executor scope')
        if c.execute('SELECT count(*) FROM sqlite_temp_master').fetchone()[0]:
            raise MigrationError('temporary objects may shadow managed names')
        if c.execute('PRAGMA writable_schema').fetchone()[0]:
            raise MigrationError('writable_schema must be disabled')
        if c.execute('PRAGMA ignore_check_constraints').fetchone()[0]:
            raise MigrationError('check constraints must be enabled')
        c.execute('BEGIN IMMEDIATE')
        try:
            yield
            if not c.in_transaction:
                raise MigrationError('transaction ended inside guarded work')
            c.execute('COMMIT')
        except BaseException:
            if c.in_transaction:
                c.execute('ROLLBACK')
            raise

    def _objects(self, table):
        return self.connection.execute(
            'SELECT type, name, sql FROM main.sqlite_master WHERE tbl_name = ? COLLATE NOCASE',
            (table,)).fetchall()

    def _shape(self, name, sql):
        objects = self._objects(name)
        tables = [row for row in objects if row[0] == 'table']
        if tables != [('table', name, sql)]:
            raise MigrationError('physical schema drift or missing table: '+name)
        if any(kind != 'table' and not (kind == 'index' and text is None)
               for kind, _, text in objects):
            raise MigrationError('unexpected index or trigger on managed table: '+name)

    def _load(self):
        objects = self.connection.execute(
            'SELECT type FROM main.sqlite_master WHERE name = ? COLLATE NOCASE', (META,)).fetchall()
        if not objects:
            return None
        self._shape(META, META_SQL)
        rows = self.connection.execute(
            'SELECT singleton, revision_hash, physical_hash, manifest FROM main."_garns_state"').fetchall()
        if len(rows) != 1 or rows[0][0] != 1:
            raise MigrationError('missing or ambiguous managed state record')
        _, revision, physical, text = rows[0]
        snapshot = Snapshot.loads(text)
        if snapshot.token != Token(snapshot.binding, revision, physical):
            raise MigrationError('saved manifest does not match recorded hashes')
        for table in snapshot.tables:
            self._shape(table.name, create_sql(table))
        return snapshot

    def _require(self, expected):
        if type(expected) is not Token:
            raise MigrationError('explicit expected state token required')
        previous = self._load()
        if previous is None or previous.token != expected:
            raise MigrationError('database state does not match expected baseline')
        return previous

    def apply(self, candidate, *, expected=None, bootstrap=False):
        if type(candidate) is not Snapshot or type(bootstrap) is not bool:
            raise MigrationError('validated candidate and explicit bootstrap flag required')
        with self._transaction():
            if bootstrap:
                if expected is not None or self._load() is not None:
                    raise MigrationError('bootstrap cannot replace existing managed state')
                previous = None
            else:
                previous = self._require(expected)
            transition = plan(previous, candidate)
            c = self.connection
            # Check all new names before writing, including collisions with views/indexes.
            for table in transition.additions:
                if c.execute('SELECT 1 FROM main.sqlite_master WHERE name = ? COLLATE NOCASE',
                             (table.name,)).fetchone():
                    raise MigrationError('new table name conflicts with an existing object: '+table.name)
            if bootstrap:
                c.execute(META_SQL)
            for table in transition.additions:
                c.execute(create_sql(table))
                placeholders = ', '.join('?' for _ in table.columns)
                c.executemany('INSERT INTO main.'+quoted(table.name)+' VALUES ('+placeholders+')',
                              table.seeds)
                self._shape(table.name, create_sql(table))
            if transition.kind != 'noop':
                if bootstrap:
                    c.execute('INSERT INTO main."_garns_state" VALUES (1, ?, ?, ?)',
                              (candidate.token.revision, candidate.token.physical, candidate.dumps()))
                else:
                    c.execute('UPDATE main."_garns_state" SET revision_hash=?, physical_hash=?, manifest=? '
                              'WHERE singleton=1',
                              (candidate.token.revision, candidate.token.physical, candidate.dumps()))
            self._require(candidate.token)
        return Applied(transition.kind, candidate.token,
                       tuple(sorted((t.identity, t.name) for t in candidate.tables)))

    def check(self, expected):
        """Point-in-time check. Prefer session() for fenced cooperating DB work."""
        with self._transaction():
            self._require(expected)
        return expected

    @contextmanager
    def session(self, expected):
        """Hold migration-excluding transaction around cooperating application work.

        Caller must not commit, roll back, modify metadata, or execute DDL here.
        This is not a sandbox against arbitrary SQL from the same connection.
        """
        with self._transaction():
            self._require(expected)
            yield self.connection
            self._require(expected)
