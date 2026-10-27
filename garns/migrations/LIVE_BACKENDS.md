# PostgreSQL and MongoDB live migration adapters

These optional adapters consume the same bounded physical Snapshot/Token inputs as
SQLite. They are not source-to-IR lowerers or implementations of the proposed
renamer syntax. Install optional drivers with `uv pip install -r requirements-migrations.txt`
in a disposable environment. Import adapters from their modules; ordinary GARNS
and SQLite imports do not require either driver.

```python
from garns.migrations.postgresql import PostgreSQLMigrator
from garns.migrations.mongodb import MongoDBMigrator
```

Caller owns connection/client lifetimes. One managed binding per selected PostgreSQL
schema or MongoDB database is supported. Names are explicit, with mappings returned
by apply. The shared model's INTEGER means signed 64-bit storage in this physical
API: PostgreSQL uses BIGINT; MongoDB accepts BSON int/long and rejects bool. TEXT
uses the engine's native text/string representation, not a proof of a universal
logical Text domain. Engine encoding/value restrictions can reject inserts and
must be accounted for by a future logical lowerer. MongoDB nullable fields still
must be present. PostgreSQL currently refuses nullable columns because ordinary
SQL inserts cannot distinguish omission from explicit NULL without additional
representation/API machinery. This is an explicit capability difference, not a
reason to weaken the required-presence contract. All admitted PostgreSQL columns
are required and nonnullable in this increment.

## PostgreSQL

The executor admits server majors 17 and 18; live evidence here is 18.1 only.
The namespace must already exist, defaults to public, and cannot be a system
schema. Every operation uses its own READ COMMITTED transaction and a database-wide
transaction advisory lock shared by cooperating sessions/migrations. A caller
transaction must finish first. synchronous_commit is enabled locally. DDL, seeds,
verification and marker publication commit together; exceptions roll back.

Identifiers exceeding 63 bytes refuse rather than accepting PostgreSQL's implicit
truncation. Catalog checks verify columns/types/nullability/defaults, primary key,
constraints (including immediate key timing), indexes, triggers, rewrite rules,
inheritance/partition and RLS flags. This is a
bounded physical-contract inspection, not complete server-drift or authorization
proof. Query result row factories remain application-controlled.

`with runner.session(token) as connection:` fences cooperating work. Do not end
the transaction, modify metadata or run DDL within it. Other connections bypassing
the lock are not fenced; use maintenance mode where integration is absent. The
executor does not change server durability, cluster configuration, users or databases.

## MongoDB

The executor admits MongoDB major 8 on an unsharded replica set. Standalone and
mongos profiles refuse. Live evidence is 8.0.34 on a single-node replica set, not
a certificate for every production topology. Local-read/primary and majority plus
journaled writes are explicit transaction settings; local read concern is needed
for transactional collection/index creation. Collections use strict validators,
required declared fields and a unique primary-field index; extra application
fields are rejected. MongoDB's auxiliary `_id` is an ObjectId, separate from the
supplied logical primary field.

The metadata document is written within each cooperating transaction to serialize
against migrations; checks may advance its internal coordination counter without
changing revision/physical fingerprints. A concurrent writer can get a transient
transaction error rather than wait successfully. The caller must reconcile/retry
using pinned tokens; the adapter does not automatically rerun application effects.
An ambiguous commit result can mean success: inspect the pinned candidate state
before deciding whether to retry. Never re-bootstrap because an acknowledgement
was lost.

Actual process-kill probes recovered PostgreSQL bootstrap/additive and MongoDB
bootstrap. A MongoDB additive process-kill probe observed the new collection absent
but its first readiness retry returned a transient write conflict; that probe did
not establish eventual successful retry. Server cleanup/catalog operations can
wait for transaction expiry after a dead client. No immediate crash-recovery or
immediate cleanup guarantee is made. The normal exception/abort paths are covered
by live regression tests.

MongoDB forbids listCollections/listIndexes inside transactions. The adapter checks
existing catalog properties outside the transaction session after acquiring the
shared marker's transaction write conflict boundary, then uses transactional DDL
for new collections/indexes, data and marker updates. The guarantee assumes all
managed DDL follows this protocol; arbitrary external DDL is outside it. No marker
is published before the transaction commits. Existing validators and indexes are
rechecked on subsequent readiness/session entry.

Use `with runner.session(token) as session:` and pass `session=session` explicitly
to **every** application database operation. Omitting it bypasses transaction and
coordination semantics. Do not commit/abort manually, change metadata or use DDL.
`check` is a point-in-time check, not an application lifetime lease. Unrelated
collections may coexist, but conflicting names are never adopted.

## Live tests and resource safety

Opt in explicitly:

```sh
GARNS_TEST_POSTGRES_DSN='dbname=postgres' GARNS_TEST_MONGO_URI='mongodb://127.0.0.1:27119/?replicaSet=garns_test_rs' python tools/run_tests.py postgresql mongodb -v
```

The groups live outside default unit discovery. Each may run independently; an
explicit live run requires its endpoint and optional driver and fails configuration
checks when either is absent. It does not silently skip the requested backend.
SQLite has its own `python tools/run_tests.py sqlite` group and needs no server.

Only an admin connection creates/drops test databases. Every database has the
format `garns_test_<32-hex-run-token>_<case>`, under 64 characters. Cleanup requires
an exact allocated name and its random ownership marker, not merely a matching
prefix. PostgreSQL stores ownership in the database comment; MongoDB uses an
unrelated `_garns_test_owner` collection. Tests clean up after exceptions. If
ownership changes, cleanup refuses and leaves an identifiable database for manual
inspection. No automatic enumerate-and-drop-prefix command is provided. User-
supplied admin endpoints must intentionally identify the intended test server.

The task-owned Docker container is garns_test_mongo_27119, bound only to loopback.
Setup/ownership-checked cleanup information is stored locally in
/tmp/garns-mongo-live-setup.json, not required by library clients or committed as
host-specific executable configuration. PostgreSQL is the pre-existing MacBook
server and is never stopped/reconfigured by tests.

Sources: PostgreSQL [advisory transaction locks](https://www.postgresql.org/docs/18/functions-admin.html#FUNCTIONS-ADVISORY-LOCKS)
and MongoDB [transaction operation restrictions](https://www.mongodb.com/docs/manual/core/transactions-operations/).
Both explain actual engine differences; no arbitrary SQL or document command is
accepted as a substitute for an unsupported transition in the shared planner.
