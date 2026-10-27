# Initial physical migrations — CODE-AXIS REVIEW

**Review object:** `garns/migrations/`, `tests/test_migrations.py`, `README.md` and `dev-docs/InitialMigrationImplementation.md` at GARNS `c3cd2d1e361dde6a664396792bed82d791564cf3`.
**Baseline:** GARNS `c3cd2d1e361dde6a664396792bed82d791564cf3`; workspace `2448b15ae98958bd67528007b3d27772ecc25a14`. Implementation and controlling brief read with `git show` at the checkpoint. Both HEADs matched at the start and end.
**Date:** 28 October 2026.
**Axis:** Code, including public Python API surface, compatibility, validation and execution contracts. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 finding blocks; one P3 finding does not block. I pre-commit to GO on a revision that resolves P2-1 as specified.

---

## 0. Evidence base

Read:

- Package README cold, before implementation and design: `garns/migrations/README.md`, lines 1–106; root README, including its Python 3.11 requirement and migration announcement.
- Complete committed implementation: `model.py`, `sqlite.py`, `__init__.py`.
- Complete committed `tests/test_migrations.py`, lines 1–331.
- Controlling `dev-docs/InitialMigrationImplementation.md`.
- `dev-docs/BackendPluginInterface.md`, including boundary, connection verification and evidence limitations.
- `dev-docs/BackendSchemaIRSlice.md`, including identity, presence and unsupported variants.
- `../docs/MigrationArchitecture.md`, as draft reference.
- Workspace `AGENTS.md` and `AGENTS_GWZ.md`; review-loop skill and canonical report template.

Executed the authorized focused test command:

```text
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests /tmp/garns-relationship-check-env/bin/python -m unittest tests/test_migrations.py -q

Ran 27 tests in 0.072s
OK
```

The test interpreter was Python 3.12.12.

Independent Python probes used temporary on-disk databases outside the repository:

- A stock connection configured with `row_factory=sqlite3.Row` refused a valid bootstrap as physical drift.
- A database installed through the default row factory subsequently refused `check` after switching to `sqlite3.Row`.
- A TEXT primary key with a nullable INTEGER seed bootstrapped successfully.
- Deleting initial rows, then performing a revision-only transition, preserved the deletion.
- A requested table removal refused, and the previous token remained valid.

No repository writes, builds or git mutations were performed.

## Problem, requirement provenance, and scope

The requested increment establishes stable physical specifications and fingerprints, explicit expected-baseline checks, returned physical mappings, and actual bootstrap, null and additive execution with one-time initial rows. The original authorization explicitly permits this bounded low-level implementation after design review.

The concrete missing capability was durable migration execution: frontend analysis and backend capability admission do not provide a migration runner. The chosen localized remedy uses Python’s existing SQLite library and keeps parser, analysis, schemas, dependencies and the general lowering architecture reference-only. The focused integration tests provide concrete evidence that this supported route works without new drivers or infrastructure.

The reviewed components remain within the authorized migration package, tests and documentation boundary. General lowering, target syntax, other database executors, ALTER/DROP and online coordination remain explicit deferrals. Neither finding below requires expanding that boundary.

The physical API is clearly distinguished from the proposed logical schema IR. Its INTEGER/TEXT restrictions do not claim to constrain GARNS itself. No unsupported dependency prerequisite or unauthorized component expansion was identified.

## 1. Findings

### [P2-1] Schema verification depends on the caller’s row representation

**Location:** `garns/migrations/sqlite.py`, lines 81–90, particularly the direct comparison at line 89.

**Violated invariant:** A valid managed schema should pass physical verification on an otherwise supported ordinary SQLite connection. A caller’s result-row presentation must not be interpreted as database schema drift.

`_objects()` inherits `connection.row_factory`. `_shape()` compares the returned rows directly against literal tuples. Python’s standard `sqlite3.Row` supports indexed access and iteration, but does not compare equal to a tuple containing the same values.

**Reproduction:**

```python
connection = sqlite3.connect(path)
connection.row_factory = sqlite3.Row
runner = SQLiteMigrator(connection)
runner.apply(valid_snapshot, bootstrap=True)
```

Observed:

```text
MigrationError physical schema drift or missing table: t
rows after refusal: []
```

Installing with the default factory and then configuring `sqlite3.Row` produced:

```text
existing database check: MigrationError physical schema drift or missing table: _garns_state
```

This uses the standard connection class and standard library row factory. The documented restrictions do not exclude this common configuration.

**Impact:** Bootstrap, readiness checks, migration application and guarded application sessions fail on a valid database, with a misleading corruption/drift diagnosis. The session API makes this particularly relevant: callers commonly configure named result access for the same connection used for application work.

**Required correction:** Read internal migration metadata and catalog results using an explicitly controlled row representation, without changing the caller’s application-facing row factory. Internal cursors with `row_factory=None` are one suitable localized approach.

**Closure test:** Run bootstrap, identical retry, null transition, additive transition, `check` and `session` with `connection.row_factory=sqlite3.Row`. All should succeed for valid states; application queries inside the session must still return `sqlite3.Row`. Retain a real schema-drift refusal under that configuration.

### [P3-1] The new test suite unconditionally requires Python 3.12

**Location:** `tests/test_migrations.py`, lines 278–284; root `README.md` states Python 3.11 or later.

**Violated invariant:** The documented focused verification command should run on the declared minimum Python version.

`test_autocommit_connection_explicit_transactions_are_durable` unconditionally calls:

```python
sqlite3.connect(self.path, autocommit=True)
```

The `autocommit` connection parameter was introduced in Python 3.12. On Python 3.11 this raises `TypeError` before exercising the migrator.

**Reproduction:** Run the documented migration test command on Python 3.11. The test at line 280 errors. This is a static compatibility finding; the available focused-test interpreter was Python 3.12.12, so the Python 3.11 run was not executed here.

**Impact:** The newly advertised focused test command, and normal discovery including this file, fails on a supported Python version despite the executor otherwise using APIs available there.

**Required correction:** Version-gate the Python 3.12-specific test and preserve transaction coverage on Python 3.11, for example with a separate `isolation_level=None` case.

**Closure test:** Run the focused suite on Python 3.11 and 3.12+. The former should pass with only the explicitly unavailable API case skipped; the latter should exercise `autocommit=True`.

## 2. Invariant analysis

The following attacks did not reveal additional defects:

- **Canonical integrity:** Saved snapshots require the format discriminator and exact canonical serialization. Unknown fields and noncanonical inputs refuse. Physical and full revision hash domains remain distinct.
- **Identity and retained names:** Planning compares retained tables by stable identity and their complete physical/initialization contracts. Removal, rename, changed definitions and changed prior seed contracts refuse.
- **Explicit baseline:** Existing deployments require an exact `Token`; missing metadata does not automatically select bootstrap. Binding mismatch and stale state refuse.
- **Transaction ownership:** Baseline inspection, additions, seeds and marker publication occur under `BEGIN IMMEDIATE`. Explicit SQL boundaries avoid Python’s `autocommit=True` commit/rollback-method trap.
- **Failure recovery:** Authorized tests passed for insertion failure, marker-publication failure, commit refusal and process death before publication. These tests establish their exercised boundaries, not exhaustive storage-failure coverage.
- **Seed behavior:** Existing initial rows are not reconciled or replayed. The independent deletion probe confirmed a null transition preserves later application data changes.
- **Concurrent cooperating writers:** The focused tests exercise a competing migration during a guarded session and stale-baseline refusal after another writer advances the state.
- **Physical drift and unsupported forms:** Managed definition changes and added indexes/triggers refuse; conflicting names are not adopted. Unsupported schema features have no silently accepted representation in the bounded input.
- **Public surface:** Bootstrap, baseline pinning, null transitions, additive behavior and lost-acknowledgement reconciliation are documented. No CLI is promised. The absence of general inverse migrations is explicit and consistent with the deferred DROP/ALTER scope.

## 3. Risks and next action

The executor deliberately depends on cooperating application sessions or external maintenance fencing. General repair, destructive transitions, pooling and non-SQLite execution remain outside this increment; they are not prerequisites for this bounded deliverable.

Correct P2-1 and add its regression coverage, address P3-1 within the same authorized test scope, then return the revised checkpoint for verification of the original counterexample.
