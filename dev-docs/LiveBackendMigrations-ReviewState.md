# LiveBackendMigrations — STATE-AXIS REVIEW

**Review object:** Live PostgreSQL/MongoDB migration adapters, tests, optional dependencies and documentation at member `91275401e8e7ccb0f3557caa02a1472d4bd4bc76`.
**Baseline:** Workspace `3b545a3de5594c2466f5e8e99d442e63fee056ba`; GARNS member `91275401e8e7ccb0f3557caa02a1472d4bd4bc76`. Both HEADs verified at review start and end. Implementation and controlling brief read using `git show HEAD:`.
**Date:** 28 October 2026, Australia/Sydney.
**Axis:** Durable state, concurrency, crash recovery, physical-contract verification and cleanup safety. Independent, adversarial, read-only. Nothing here relies on the parallel reviewer’s report. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. Both are bounded PostgreSQL catalog-verification defects, not new architectural root causes. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified, subject to their regression checks and unchanged surrounding guarantees.

---

## 0. Evidence base

Read:

- Workspace/member `AGENTS.md` and workspace `AGENTS_GWZ.md`.
- Review-loop skill and canonical report template.
- `dev-docs/LiveBackendMigrations-PromptState.md` and checkpoint JSON.
- `dev-docs/LiveBackendMigrations.md`.
- `garns/migrations/postgresql.py`, particularly transaction coordination, catalog inspection and guarded execution.
- `garns/migrations/mongodb.py`, including validators, marker coordination, external-session catalog inspection and transactional publication.
- Existing migration model and SQLite executor as reference-only contracts.
- `garns/migrations/README.md`, `LIVE_BACKENDS.md`, optional requirements and live resource helpers/tests.
- Relevant physical-contract, startup-verification and initialization sections of `SchemaIdentityAndSnapshots.md` and `BackendPluginInterface.md`.

Executed the authorized gate:

```sh
GARNS_TEST_POSTGRES_DSN='dbname=postgres' \
GARNS_TEST_MONGO_URI='mongodb://127.0.0.1:27119/?replicaSet=garns_test_rs' \
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests \
/tmp/garns-relationship-check-env/bin/python -m unittest \
tests/test_migrations.py tests/test_live_migrations.py tests/test_backends.py -q
```

Result: **62 tests passed in 6.487 seconds**, with both live endpoints enabled.

Additional real-database probes used `postgres_database` and `mongo_database` ownership helpers:

- Two simultaneous PostgreSQL transitions from the same token: exactly one null transition succeeded; the other refused its stale baseline.
- SIGKILL after marker mutation and before commit: PostgreSQL bootstrap and additive recovery passed; MongoDB bootstrap recovery passed.
- MongoDB additive SIGKILL: the new collection was absent afterward; the first readiness attempt returned `TransientTransactionError` / `WriteConflict`. Eventual successful readiness was not observed in that probe.
- PostgreSQL deferred-primary-key drift and guarded duplicate/upsert behavior.
- PostgreSQL insertion-suppressing rewrite-rule drift and guarded write behavior.

Ownership helpers completed cleanup, including after the MongoDB additive probe raised. A final read-only database-name query found no remaining databases matching this review’s `state_crash` case. No repository edits, Git mutations, server configuration changes or service changes were made.

## Problem, requirement provenance, and scope

The operator authorized exercising the initial physical migration contract on the existing PostgreSQL server and an isolated MongoDB server, using conspicuous disposable resources. The requested implementation covers explicit Snapshot/Token adapters, optional drivers, real integration tests, safe cleanup and backend-specific documentation.

The existing supported route works: both engines executed the enabled live suite successfully. No broader dependency, infrastructure, general lowering, grammar, production pool or online-upgrade implementation is necessary for this increment.

The changed components fit the authorized scope. Existing SQLite/model implementation, general backend design, frontend edits, application schemas and server configuration remain reference-only. No unauthorized expansion was established.

The two findings concern the implemented PostgreSQL readiness inspector accepting concrete changes to managed physical behavior. They require localized catalog refusals, rather than complete server auditing. External DDL is used to establish drift before checking readiness; neither finding demands fencing arbitrary external DDL during application execution.

## 1. Findings

### [P2-1] Primary-key inspection discards constraint timing and admits an incompatible key

**Location:** `garns/migrations/postgresql.py:72–79`.

**Root cause:** `_shape` fetches the constraint definition but validates an application primary key using only `(contype, conkey)`. It does not verify deferrability or initial timing. The same omission affects the metadata primary-key comparison.

**Violated invariant:** Readiness must verify the supported physical key contract. The executor emits an immediate primary key, but accepts a deferred replacement under the unchanged token.

**Live reproduction:**

1. Bootstrap the standard snapshot containing `companies(id BIGINT PRIMARY KEY, name TEXT NOT NULL)`.
2. Outside the guard, commit:

   ```sql
   ALTER TABLE public.companies DROP CONSTRAINT companies_pkey;
   ALTER TABLE public.companies
       ADD PRIMARY KEY (id) DEFERRABLE INITIALLY DEFERRED;
   ```

3. `runner.check(original.token)` succeeds.
4. `runner.session(original.token)` admits application work.
5. In that session, insert a second row with `id=1`. The insert succeeds and a query observes `(1, 2)` for `id, count(*)`. Removing that duplicate before commit lets the session finish successfully.
6. Separately, an `INSERT ... ON CONFLICT (id) DO UPDATE` that succeeds before this drift fails after readiness accepts it:

   ```text
   ON CONFLICT does not support deferrable unique constraints/exclusion constraints as arbiters
   ```

**Impact:** The same pinned physical token admits changed uniqueness timing and breaks ordinary guarded upserts. The check reports compatibility where the emitted schema’s behavior is no longer preserved.

**Required correction:** Validate the supported primary-key timing explicitly, including `condeferrable` and `condeferred`; verify the corresponding index’s immediate enforcement where appropriate. Apply the check to managed application and metadata keys. Reject unsupported variants.

**Closure/regression test:** On a real disposable PostgreSQL database, show the normal primary key permits the guarded upsert, replace it with the deferred variant, and require `check`, guarded session entry and migration application to refuse before application work or marker advancement. Cover both initially immediate and initially deferred deferrable variants.

**Classification:** Bounded verification defect; not an architectural root cause.

### [P2-2] Managed table rewrite rules can suppress writes while readiness still succeeds

**Location:** `garns/migrations/postgresql.py:82–92`.

**Root cause:** `_shape` rejects unexpected triggers but does not inspect table rewrite rules or `relhasrules`. An ordinary relation with an insertion-suppressing rule passes every inspected property.

**Violated invariant:** A managed table accepted under its original physical token must retain the supported table-write behavior. Undeclared DML rewriting changes that behavior.

**Live reproduction:**

1. Bootstrap the standard snapshot.
2. Outside the guard, commit:

   ```sql
   CREATE RULE suppress AS
       ON INSERT TO public.companies
       DO INSTEAD NOTHING;
   ```

3. `runner.check(original.token)` succeeds.
4. Enter `runner.session(original.token)` and execute:

   ```sql
   INSERT INTO public.companies VALUES (2, 'silently lost');
   ```

5. The statement returns without an exception, with row count zero. The guarded session finishes successfully.
6. The table still contains only its original row.

**Impact:** Readiness accepts a managed relation whose inserts are suppressed. Application behavior changes without a token mismatch or drift refusal. This is the same practical failure surface for which unexpected managed triggers are already rejected.

**Required correction:** Reject unsupported rewrite rules on managed ordinary tables, using `pg_rewrite` or the corresponding relation flag with suitable verification. Include metadata tables. No general rule implementation or server-wide audit is needed.

**Closure/regression test:** Bootstrap, install the rule above, and require `check`, session entry and migration application to reject the drift before yielding application access or advancing the marker. Retain a normal-table positive control.

**Classification:** Bounded verification defect; not an architectural root cause.

## 2. Invariant analysis

**Atomic publication and rollback:** The enabled tests passed failure injection after marker mutation for bootstrap and additive transitions on both engines. PostgreSQL SIGKILL probes additionally recovered both transitions without adopting partial state or replaying existing seeds. MongoDB bootstrap SIGKILL recovery also succeeded.

**MongoDB crash recovery limitation:** After an additive transaction was killed before commit, the new collection was absent. Its immediate readiness attempt encountered the documented transient write conflict. The probe then unwound through ownership-checked cleanup. This supports fail-closed behavior, but does not prove the eventual successful retry path for that particular process-kill case. Catalog/cleanup operations also experienced noticeable delay during these probes; no immediate-recovery guarantee is inferred.

**Cooperating concurrency:** PostgreSQL takes its transaction advisory lock before baseline inspection. The additional two-writer probe confirmed that a waiter cannot publish from a stale expected token after another transition commits. The live suite also confirmed contention refusal while a guarded PostgreSQL session is active and MongoDB marker-write conflict behavior.

**MongoDB catalog inspection:** Existing catalog inspection occurs outside the transaction session after the shared marker write establishes the cooperating conflict boundary. New collection/index creation, initialization and marker changes use the transaction session. Documentation explicitly excludes arbitrary external DDL from the fencing guarantee and requires callers to pass the yielded session to every application operation.

**Physical values and initialization:** The suite passed required/missing/null/type/key checks, PostgreSQL signed-64-bit boundary storage, row-factory independence, no-op/null/additive behavior, seed non-replay, unsupported transition refusal and name-conflict refusal. The PostgreSQL findings show that the otherwise useful physical inspection still omits two concrete table semantics.

**Resource safety:** Allocated names are conspicuous and random. Cleanup requires the exact name and ownership marker. No prefix-based deletion was used. Cleanup remained active on exceptional probe exits.

## 3. Risks and next action

Live evidence covers PostgreSQL 18.1 and MongoDB 8.0.34 on the specified local replica set; it does not certify every admitted version or production topology. Arbitrary external writes, external DDL fencing, general repair, lowering and production application integration remain outside this increment.

MongoDB callers must handle transient transaction errors and ambiguous commit acknowledgements as documented. The additional additive SIGKILL probe did not establish eventual retry success.

**Next action:** Correct P2-1 and P2-2 in one bounded remediation patch, add their real PostgreSQL regression cases, rerun the focused gates, and return the revised tuple for verification of the original counterexamples.
