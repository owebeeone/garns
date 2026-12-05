# Initial physical migrations — CODE-AXIS RE-REVIEW

**Review object:** `garns/migrations/`, `tests/test_migrations.py`, `README.md` and `dev-docs/InitialMigrationImplementation.md` at GARNS `fa1b9ccc993ab3fb8ddc38218c0e0a6a8f87a283`.
**Baseline:** GARNS `fa1b9ccc993ab3fb8ddc38218c0e0a6a8f87a283`; workspace `f275bbdc0fd33864ce65f8e1d344ebc757d26c72`. Committed implementation, remediation plan and controlling brief read with `git show`; changes examined against the original reviewed member revision `c3cd2d1e361dde6a664396792bed82d791564cf3`. Both HEADs matched at the start and end.
**Date:** 28 October 2026.
**Axis:** Code, including public Python API surface, compatibility, validation and execution contracts. Independent, adversarial, read-only. Nothing here relies on the other reviewer’s current report. Filed verbatim by the lane owner.

**Verdict: GO** — both prior findings are closed. No new findings.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
| --- | --- | --- | --- |
| P2-1 | Internal cursors explicitly use `row_factory=None`, preserving application row presentation | Re-ran original bootstrap and existing-database check counterexamples with `sqlite3.Row`; both passed. Lifecycle regression also passed, including retained application `Row` results and real drift refusal. | Closed |
| P3-1 | Gate the Python 3.12-only keyword test; add `isolation_level=None` coverage | Independently ran the complete focused suite on Python 3.11.16 and 3.12.12. Python 3.11 passed with the unavailable keyword case skipped; Python 3.12 passed all tests. | Closed |

## Changed-range analysis

The examined implementation diff introduces `_execute`, which creates an internal cursor and explicitly disables its inherited row factory. Catalog reads, metadata reads and single-statement executor operations now use that helper. Seed insertion retains `executemany`; it does not inspect returned rows.

The change preserves public signatures, snapshot/token formats, transaction boundaries, planner behavior and durable publication order. It does not modify the caller’s connection-level row factory.

Tests add the requested row-factory lifecycle/drift regression, gate the unavailable Python 3.12 keyword, and cover `isolation_level=None`. Two existing configuration tests accommodate SQLite builds that prohibit unsafe settings: unavailable unsafe pragmas are not falsely treated as enabled, and MEMORY journal mode supplies an available rejected durability configuration.

These changes fit the remediation dispositions. No new architectural root cause or scope expansion was identified.

## 0. Evidence base

Read at the revised checkpoint:

- Complete committed `garns/migrations/sqlite.py`.
- Committed `dev-docs/InitialMigration-RemPlan.md`.
- Committed controlling `dev-docs/InitialMigrationImplementation.md`.
- Diff from `c3cd2d1e361dde6a664396792bed82d791564cf3` to `fa1b9ccc993ab3fb8ddc38218c0e0a6a8f87a283` for `sqlite.py` and `tests/test_migrations.py`.

The original review’s cold public-interface reading, model analysis and controlling-reference examination remain applicable because those contracts were not changed by this correction.

Executed independently on Python 3.12.12:

```text
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests /tmp/garns-relationship-check-env/bin/python -m unittest tests/test_migrations.py -q

Ran 29 tests in 0.076s
OK
```

Executed independently on Python 3.11.16:

```text
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests:/tmp/garns-relationship-check-env/lib/python3.12/site-packages /Users/owebeeone/.asdf/installs/python/3.11.16/bin/python3.11 -m unittest tests/test_migrations.py -q

Ran 29 tests in 0.089s
OK (skipped=1)
```

The additional import path reused the existing pure Python Lark dependency; no dependency installation or modification occurred.

An independent temporary-database probe retraced the original P2-1 counterexamples:

```text
original bootstrap counterexample: bootstrap
same connection check: True
application row: Row
original existing database counterexample: True
```

The final check reopened the installed database on another connection configured with `sqlite3.Row`.

No repository writes, builds or git mutations were performed.

## Problem, requirement provenance, and scope

The original authorization permits a bounded low-level migration implementation providing physical specifications, stable fingerprints, explicit baselines, returned mappings, and SQLite bootstrap, null and additive transitions with one-time initial rows.

The correction addresses two demonstrated problems within that authorized implementation: standard application row presentation caused false schema-drift refusal, and the focused test suite used an API unavailable on the documented minimum Python version.

Both remedies are localized to the migration executor and its tests. The existing SQLite standard-library route remains sufficient, as demonstrated by the independently passing focused suites. No dependency or infrastructure changes became prerequisites.

Parser, analysis, public schemas, general lowerers and external dependencies remain reference-only. General ALTER/DROP, non-SQLite execution and online coordination remain deferred. The remediation plan does not supply authority for broader work, and none was required for these corrections.

## 1. Findings

No open or new findings.

## 2. Invariant analysis

- **Internal versus application row presentation:** Internal catalog and metadata reads now produce tuples regardless of the connection’s application row factory. The original false-refusal sequences pass, while session queries retain `sqlite3.Row`.
- **Physical drift detection:** The new regression changes a managed table after successful row-factory lifecycle operations and confirms `check` still refuses it. Normalizing result presentation has not weakened schema comparison.
- **Supported Python versions:** Both minimum-version and Python 3.12 focused suites pass. The Python 3.12-specific keyword case is skipped only where unavailable; `isolation_level=None` supplies explicit-transaction coverage on Python 3.11.
- **Transaction and recovery behavior:** The changed call path retains the same explicit BEGIN, COMMIT and ROLLBACK statements. Existing focused tests continue to pass for failed insertion, failed publication, commit refusal, stale writers and process death before publication.
- **Identity, baselines and seed contracts:** The model and planner are unchanged. Focused tests continue to establish retained-name enforcement, explicit expected-token refusal, null transitions and absence of seed replay.
- **Public surface:** No API signature, default, lifecycle promise or serialization contract changed during remediation.

## 3. Risks and next action

The original bounded-executor limitations remain: cooperating sessions or external maintenance fencing are required; general repair, inverse migrations and other database executors are not implemented. These documented limits do not block this increment.

The Code gate is satisfied at the exact revised tuple. The lane owner can combine this verdict with the independent State verdict and record acceptance if both approve the same checkpoint.
