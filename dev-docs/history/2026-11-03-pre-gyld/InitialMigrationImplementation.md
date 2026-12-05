# Initial low-level migration increment

Status: implementation brief following operator authorization, 28 October 2026.

## Authority and scope

The operator authorized design review, checkpoint commits, and implementing a
suitable low-level migration increment. Deliver a typed physical-state input,
stable canonical fingerprints, explicit baseline checks and actual execution of
bootstrap, null and additive-table transitions with one-time initial rows.
Editable components: GARNS migration package, tests and supporting documentation.
The unrelated frontend/module_policies.py edit remains excluded. External
dependencies, public example schemas, current grammar and analysis entry points
are reference-only. No push or tag is authorized.

The complete schema IR and physical lowerers do not exist. Do not pretend this
increment lowers arbitrary GARNS. Accept an explicit bounded physical specification
at a Python API, preserving logical relation IDs and returned physical names. It
will be the eventual lowerer's input/output seam. Unified target syntax, scoped
imports, generated mapping modules and the full IR need later integration; this
increment does not make existing build/deployment analysis use the new mechanism.

## Supported route

Python's existing SQLite standard library is sufficient to test real durable
transitions without drivers or infrastructure changes. A feasibility probe on
SQLite 3.50.4 demonstrated CREATE TABLE plus INSERT rollback inside BEGIN IMMEDIATE.
Keep the specification/planner independent of execution and implement a SQLite
executor first. PostgreSQL/MongoDB capability profiles remain unchanged: no runtime
executor or portability certificate is claimed for them. Unsupported forms fail
explicitly rather than silently reducing semantics.

Use integer/text columns, explicit nullability, one required primary key per
table, and literal seed rows for newly created tables. No foreign keys, expressions,
generated columns, implicit defaults, external callbacks, alters/drops or arbitrary
SQL. Those remain unsupported in this bounded physical input, not in GARNS itself.
Physical names are explicit and must be retained for continued IDs. The planner
rejects removals, renamed physical tables, changed existing definitions and changed
initialization contracts. Existing initial rows are never replayed or reconciled
against later user data.

## State and execution invariants

Canonical JSON has a format discriminator and deterministic object ordering.
Physical-schema and full revision fingerprints are distinct; revision labels are
part of the latter. The saved manifest records relation IDs, names and initialization
specifications. SQLite uses a reserved metadata table with one managed application
binding per database for this first executor. An explicit expected prior token is
mandatory on an existing database; absent metadata only permits explicit bootstrap.

Acquire BEGIN IMMEDIATE before checking marker, baseline and physical shape. Reject
uncommitted caller transactions and wrong bindings. Execute DDL, seed inserts and
state publication in the same transaction; failures roll back all three. Keep
metadata on the same database connection. Compare managed table definitions against
the recorded baseline before changing state and at readiness checks. Unrelated
tables may coexist; never adopt conflicting names during bootstrap/addition.
Runtime API checks are per-call snapshots, not a fence for arbitrary application
connections; live-process coordination remains an integration requirement before
production activation. This increment must not claim otherwise.

## Verification

Use temporary on-disk SQLite databases, independent connections and synthetic
schemas. Cover successful bootstrap/returned maps, exact retry, revision-only
transition, retained names, additive seeds, no seed replay after user edits, wrong
or absent baseline, wrong binding, conflicting objects, schema drift, unsupported
alter/drop, injection-like names, duplicate IDs/physical names, failed-seed rollback
and competing stale transitions. Broader frontend checks run once after focused
migration checks pass. Then obtain independent Code/State review of the implementation
checkpoint before reporting completion. Keep design and implementation verdicts
distinct.
