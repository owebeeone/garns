# Initial physical migration API

This is a low-level Python API for explicit physical specifications, **not a GARNS
lowerer or a general schema IR**. The parser's separate build/deployment syntax is
unchanged. There is no migration CLI, scoped-import syntax or generated mapping
module yet. See [implementation scope](../../dev-docs/history/2026-11-03-pre-gyld/InitialMigrationImplementation.md)
and [reviewed design](../../dev-docs/history/2026-11-03-pre-gyld/SchemaIdentityAndSnapshots.md).

`Column`, `Table` and `Snapshot` are frozen dataclasses. A table has a persistent
relation identity, an explicit physical name, INTEGER/TEXT columns, one required
primary key and optional literal seed rows. A snapshot has a managed binding and
revision label. Canonical versioned JSON round-trips through `dumps`/`loads`;
`token` contains separate revision and physical-contract SHA-256 digests. Explicit
names are returned from application in `Applied.mappings`; this API does not allocate
names or infer rename intent. Paths/template arguments are not used as identities.

```python
import sqlite3
from dataclasses import replace
from garns.migrations import Column, Table, Snapshot, SQLiteMigrator

state = Snapshot('development/crm', 'release-1', (
    Table('company-relation', 'companies', (
        Column('id', 'INTEGER', primary=True),
        Column('name', 'TEXT'),
    ), ((1, 'Example Company'),)),
))
connection = sqlite3.connect('application.sqlite')
runner = SQLiteMigrator(connection)
created = runner.apply(state, bootstrap=True)  # explicit FIRST installation only
print(created.mappings)  # (('company-relation', 'companies'),)

next_state = replace(state, revision='release-2')
runner.apply(next_state, expected=state.token)  # null migration, metadata only
with runner.session(next_state.token) as database:
    rows = database.execute('SELECT * FROM companies').fetchall()
connection.close()
```

Choose bootstrap through explicit operator workflow; do not catch missing metadata
and retry automatically as bootstrap. A lost-success acknowledgement is reconciled
with `check(candidate.token)` and the pinned candidate. Do not fetch an arbitrary
current token from the database and use it as the expected baseline: supply the
baseline pinned by the intended release. Tokens are fingerprints, not credentials.

Supported transitions:

- Bootstrap explicitly creates missing managed objects and seeds, then publishes
  state. Conflicting existing names are refused; unrelated tables may coexist.
- An identical state is a verified no-op.
- A changed revision with identical physical/initialization contracts advances
  only the marker through a null migration.
- An additive snapshot retains all prior tables exactly and creates/seeds only
  the new ones. Initial rows are a one-time action, never startup reconciliation.

Removing/renaming existing objects, changing columns, changing prior seed contracts,
foreign keys, defaults, generated columns, arbitrary SQL and seed references are
not supported. The full GARNS language is not restricted by this bounded API.
Primary-key values are seed identities; supply every column. Values are validated
before database writes; integers must fit signed 64-bit and booleans are rejected
as integers. No callback or application code executes during migration.

## SQLite executor and guards

The default executor supports SQLite (3.37.0+ for STRICT tables). Optional
[PostgreSQL and MongoDB executors](LIVE_BACKENDS.md) use the same bounded physical
inputs and have separate driver, topology and coordination requirements. One
managed application binding per main database is supported by SQLite;
that binding is checked explicitly. Multiple bindings in one database need a later
namespace/ownership design. The reserved `_garns_state` table stores canonical
snapshot JSON and its hashes. Do not edit it manually. The snapshot contains seed
values: do not supply secrets. An external private configuration/secret mechanism
is outside this increment.

An explicit SQL `BEGIN IMMEDIATE` encloses baseline checks, DDL, initial inserts,
verification and marker publication. Any exception rolls back. The same applies
with Python's `autocommit=True`. A persistent rollback journal or WAL and
`synchronous=FULL/EXTRA` are required. Disable `writable_schema` and
`ignore_check_constraints`; do not use attached databases or temporary objects.
The connection must have no active caller transaction. Normal connection factories
and SQLite's ordinary durability assumptions are expected; custom authorizers,
functions or concurrent connection use are not a security boundary.

`check(token)` checks the marker and managed physical definitions at one point in
time. `session(token)` holds a transaction around cooperating application work and
excludes competing migration writers. Every application operation must use this
guard (or an equivalent external maintenance/fencing system); a startup check does
not protect a running process. Sessions serialize writers and are an intentionally
simple initial route, not a high-throughput pool design. Do not commit/rollback,
modify metadata or execute DDL inside the session. This is a trusted in-process
API, not a sandbox against arbitrary SQL on the same connection. Other processes
bypassing the protocol are not fenced. Use maintenance mode before activating
migrations in an application not integrated with these guards.

Schema inspection rejects changed/missing managed tables and unexpected indexes
or triggers. It does not inspect business-data contents or prove freedom from
out-of-band edits. Equivalent manually recreated DDL may be conservatively refused;
the exact emitted declaration is retained as the supported physical contract.
There is no general repair, inverse migration or automatic downgrade. Keep prior
snapshots and normal database backups; the hashes do not replace either.

Reference: SQLite documents [write transaction locking](https://www.sqlite.org/lang_transaction.html)
and [STRICT table semantics/version support](https://www.sqlite.org/stricttables.html).

Pure model tests: `python tools/run_tests.py unit --pattern test_migrations.py`.
SQLite integration tests: `python tools/run_tests.py sqlite`. Only the latter uses
temporary on-disk databases, injected driver/commit failures, competing connections
and a subprocess terminated before publication. Default discovery excludes them.
