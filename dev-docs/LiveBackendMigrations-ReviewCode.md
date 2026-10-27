# LiveBackendMigrations — Code-AXIS REVIEW

**Review object:** PostgreSQL/MongoDB migration adapters, live-test helpers/tests, optional drivers, API documentation and controlling implementation brief at member `91275401e8e7ccb0f3557caa02a1472d4bd4bc76`.

**Baseline:** GARNS member `91275401e8e7ccb0f3557caa02a1472d4bd4bc76`; workspace `3b545a3de5594c2466f5e8e99d442e63fee056ba`. Both HEADs matched the checkpoint at review start and end. Implementation sources were read with `git show HEAD:path`; relevant working-tree files had no differences from HEAD.

**Date:** 28 October 2026.

**Axis:** Code, including Surface: architecture, interfaces, physical-contract compatibility and documented usage. Independent, adversarial, read-only. Nothing here relies on the parallel State review.

**Verdict: NO-GO** — two P2 findings block. Both have bounded remedies; neither requires broader lowerer or infrastructure work.

---

## 0. Evidence base

Read:

- `garns/migrations/LIVE_BACKENDS.md` first, before implementation/design inspection.
- `dev-docs/LiveBackendMigrations.md`, checkpoint metadata and Code review prompt.
- Workspace/member `AGENTS.md` and workspace `AGENTS_GWZ.md`.
- Review-loop skill and canonical report template.
- Complete committed `postgresql.py`, `mongodb.py`, `tests/live_database_support.py`, `tests/test_live_migrations.py` and `requirements-migrations.txt`.
- Shared migration model, SQLite executor and migration README as references.
- `BackendPluginInterface.md`, `InitialMigrationImplementation.md` and relevant identity/snapshot requirements.

Ran the prescribed command with both real endpoints enabled:

```text
GARNS_TEST_POSTGRES_DSN='dbname=postgres'
GARNS_TEST_MONGO_URI='mongodb://127.0.0.1:27119/?replicaSet=garns_test_rs'
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests
/tmp/garns-relationship-check-env/bin/python -m unittest \
  tests/test_migrations.py tests/test_live_migrations.py tests/test_backends.py -q
```

Result: **62 tests passed in 6.222 seconds**.

Additional live probes used only ownership-helper allocations:

- PostgreSQL rewrite-rule probe: `garns_test_3d6f3eee34634eb3b8d39317eb330f33_coderules`.
- MongoDB `RawBSONDocument` probe: `garns_test_b45c54f70bcf4fe8ae60aabbebfab91e_coderaw`.
- PostgreSQL missing/null probe: `garns_test_d300167e2c874d4891272bf43b7a806d_codenull`.
- MongoDB missing/null probe: `garns_test_da5f71517b484416871f2d7300d22e6c_codenull`.

All four helper contexts completed ownership-checked cleanup successfully. No repository writes, git mutations or global service changes were performed.

## Problem, requirement provenance, and scope

The authorized outcome is a bounded physical Snapshot/Token executor for PostgreSQL and MongoDB, exercised against disposable databases, with optional drivers, safe resource cleanup and documented engine differences. The observed gap was that the existing low-level migration implementation had SQLite execution but no corresponding live adapters.

The controlling brief explicitly requires preserving missing/null/type/key rules and baseline refusal, atomic schema/data/marker changes, retained physical names and guarded cooperating operations. These requirements come from the operator scope recorded in the review prompt and implementation brief, rather than from the reviewer introducing a general logical lowerer requirement.

The existing PostgreSQL server and isolated MongoDB replica set demonstrably support this bounded route: the prescribed live suite passed. No dependency or infrastructure expansion is necessary to address either finding.

Editable scope is limited to the new adapters, their tests/helpers, optional dependency declarations and related documentation. Existing model/SQLite code, frontend edits, general lowering, grammar, renamer work and server configuration remain reference-only. I found no implementation expansion into those excluded components.

The corrections below concern the admitted physical contract and inspection of managed relations. They do not require general ALTER/DROP support, arbitrary operation lowering or protection against concurrent external DDL.

## 1. Findings

### [P2-1] PostgreSQL admits nullable fields while silently converting omitted fields to null

**Location:** `garns/migrations/postgresql.py:142–146`; contract at `garns/migrations/LIVE_BACKENDS.md:20–21`; contrasting MongoDB enforcement at `garns/migrations/mongodb.py:20–26`.

**Violated invariant:** The live API says nullable fields must still be present and Missing is not silently treated as null. The controlling brief requires preserving missing/null rules. PostgreSQL emits an ordinary nullable column without a presence-enforcement mechanism, which does not preserve that distinction during guarded application writes.

**Reproduction:** Construct a valid snapshot containing:

```python
Table('t', 'items', (
    Column('id', 'INTEGER', primary=True),
    Column('name', 'TEXT', nullable=True),
))
```

Bootstrap it, then execute within the documented guard:

```python
with runner.session(state.token) as connection:
    connection.execute('INSERT INTO public.items(id) VALUES (1)')
```

The operation commits. The live probe returned:

```text
PG missing nullable accepted [(1, None)]
```

The corresponding guarded MongoDB insertion of `{'id': 1}` raised `WriteError`; insertion of `{'id': 1, 'name': None}` succeeded.

**Impact:** Two adapters accept the same Snapshot while enforcing different presence contracts. PostgreSQL reports successful guarded work after converting an omitted field into null, contrary to the shared documentation. This is reachable through ordinary documented application usage, without metadata modification or external DDL.

**Required correction:** Make PostgreSQL admission and execution honest about this requirement. Preserve explicit field presence, or explicitly refuse the nullable configuration when that guarantee cannot be provided within this bounded API. If the intended shared guarantee concerns seed input only, obtain an explicit requirement disposition and document PostgreSQL application-write semantics separately; the current unconditional guarantee must not remain.

**Closure/regression test:** Run the same nullable-field fixture against both live adapters. Distinguish omitted field from explicit null. The former must refuse before successful publication/application, while explicit null must remain accepted for an admitted nullable contract.

**Root classification:** Bounded adapter admission/contract defect. No general logical IR or lowerer implementation is required to refuse an unsupported representation.

### [P2-2] PostgreSQL readiness accepts rewrite rules that silently discard guarded writes

**Location:** `garns/migrations/postgresql.py:57–92`, particularly the trigger/index checks at lines 82–87.

**Violated invariant:** Readiness/session admission must establish the supported managed physical relation contract. PostgreSQL rewrite rules can change a table's write behavior just as triggers can, but `_shape` never inspects `pg_rewrite` or the corresponding relation rule state.

**Reproduction:**

1. Bootstrap the standard `companies` fixture.
2. In a separate completed transaction, create:

   ```sql
   CREATE RULE lose_insert AS ON INSERT TO public.companies
   DO INSTEAD NOTHING;
   ```

3. Call `runner.check(state.token)`: it succeeds.
4. Enter `runner.session(state.token)` and insert `(2, 'lost')`.
5. The guard exits successfully; the row is absent.

The live probe returned a successful readiness token and subsequently:

```text
PG rows [(1, 'initial')]
```

The attempted second row was silently discarded.

**Impact:** A preexisting managed-table behavior change survives both readiness and session checks, allowing ordinary guarded application writes to succeed without storing their data. This reproduction does not race external DDL against the advisory lock: the alteration is complete before readiness inspection begins. The exclusion of external writers from fencing therefore does not resolve the inspection defect.

The documentation appropriately disclaims a complete server-drift proof, but rewrite rules directly alter the supported relation's basic write semantics. Rejecting triggers while admitting an equivalent write-rewrite mechanism leaves that physical-contract boundary incomplete.

**Required correction:** Reject unexpected rewrite rules on every managed application and metadata relation during `_shape`. Keep this a localized catalog check; no rule execution or migration support is needed.

**Closure/regression test:** Bootstrap, add an `ON INSERT ... DO INSTEAD NOTHING` rule outside the guard, and require `check`, session entry and subsequent migration application to refuse before application writes execute. Cover the metadata relation as well.

**Root classification:** Bounded catalog-inspection omission, not a new architectural root.

## 2. Invariant analysis

The prescribed live suite supports bootstrap, verified no-op, null and additive transitions; stale/missing/wrong-baseline refusal; one-time seeds; name-conflict refusal; rollback after injected failures; physical drift detection; and cooperating-writer exclusion/conflict behavior.

Additional attacks and inspection established:

- PostgreSQL acquires its transaction advisory lock before namespace, marker and baseline inspection.
- Internal PostgreSQL reads force tuple rows, preserving caller-controlled result presentation. The existing dict-row test passed.
- MongoDB retained `RawBSONDocument` codec options successfully through both bootstrap and readiness checking; that presentation probe did not find a defect.
- MongoDB explicitly uses the application session for transactional DDL/data/marker operations. Its existing catalog inspection occurs outside that session after marker write coordination, matching the documented transaction restriction.
- Both adapters retain explicit physical names and delegate unsupported retained-contract changes to the shared planner.
- The ownership helpers require exact allocated names and random ownership evidence before cleanup. All review allocations were removed through those helpers.

The documentation walkthrough exposes optional installation, module imports, caller-owned lifetimes, bootstrap versus pinned expected-token application, session usage and backend-specific retries/refusals. It clearly excludes general CLI/lowerer and inverse migration support. MongoDB's explicit session argument and ambiguous-commit warning are visible. The material Surface defect is the missing/null guarantee in P2-1.

## 3. Risks and next action

Evidence covers PostgreSQL 18.1 and MongoDB 8.0.34 on the supplied local replica set, not every admitted server version or production topology. Existing tests pass, but neither counterexample above is covered by them.

Next action: produce one scoped remediation patch for P2-1 and P2-2, add their live regression tests, record the revised tuple and return it for focused verification of the original counterexamples.
