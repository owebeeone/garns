# InitialMigration — STATE-AXIS RE-REVIEW

**Review object:** Initial low-level migration implementation, remediation round 1.
**Baseline:** GARNS member `fa1b9ccc993ab3fb8ddc38218c0e0a6a8f87a283`; workspace `f275bbdc0fd33864ce65f8e1d344ebc757d26c72`. Both HEADs verified at review start and end; neither moved.
**Date:** 28 October 2026.
**Axis:** Durable-state semantics, transaction boundaries, failure recovery and concurrency. Independent, adversarial, read-only. Nothing here relies on the parallel reviewer’s current report. Filed verbatim by the lane owner.

**Verdict: GO** — no State findings. The prior State GO remains valid on the corrected tuple.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
| --- | --- | --- | --- |
| State review: no findings | Preserve prior GO after focused re-review | Changed execution path and retained recovery invariants checked through focused tests and independent probes | GO retained |

Code findings P2-1 and P3-1 are described in the committed remediation plan. Their originating closure belongs to the Code reviewer; this report assesses the correction’s state consequences independently.

## Changed-range analysis

Compared member `c3cd2d1e361dde6a664396792bed82d791564cf3` with `fa1b9ccc993ab3fb8ddc38218c0e0a6a8f87a283` for `garns/migrations/sqlite.py` and `tests/test_migrations.py`.

The executor adds `_execute`, which creates an internal cursor and sets its `row_factory` to `None`. Catalog reads, metadata operations and transaction statements now use that helper. Seed insertion retains `Connection.executemany`. Application sessions still yield the caller’s connection.

The change preserves transaction ordering, locking scope, baseline comparisons, metadata encoding and durable publication boundaries. It adds no public API or persistent format.

Tests add application-row-factory coverage and `isolation_level=None` coverage, gate the Python 3.12 `autocommit` keyword case, accommodate builds that prohibit unsafe pragmas, and use MEMORY journal mode for the unsafe-journal refusal case. These are bounded corrections within the remediation scope. No new architectural root cause was identified.

## 0. Evidence base

Read the committed `dev-docs/InitialMigration-RemPlan.md` and the specified source/test diff. Retained the original review’s evidence for unchanged model validation, canonical fingerprints, immutable physical contracts and documented scope.

Ran:

```text
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests /tmp/garns-relationship-check-env/bin/python -m unittest tests/test_migrations.py -q
```

Result: **29 tests passed**.

Independent probes used temporary databases outside the repository:

- With `sqlite3.Row` enabled, terminated child processes immediately after additive table creation, seed insertion, metadata update and COMMIT. Reopened each database and checked the appropriate pinned token and table presence.
- Used a dictionary-producing application row factory with `isolation_level=None`. Verified bootstrap, additive application, readiness and guarded application reads.
- Verified that the dictionary factory remained installed and continued producing application dictionaries.
- Corrupted the saved revision hash under that configuration and verified readiness refusal.

No repository writes or Git mutations occurred. The current parallel Code report was not inspected. Python 3.11 execution was not independently repeated during this State re-review.

## Problem, requirement provenance, and scope

The authorized outcome remains a bounded low-level migration route with explicit mapping identity, baseline guards, bootstrap/null/additive transitions and one-time initialization. Authorized components remain the GARNS migration package, tests and supporting documentation; frontend implementation, grammar, external dependencies and other database adapters remain outside this increment.

The remediation addresses an ordinary caller connection configuration: application row presentation previously interfered with internal schema comparisons. Isolating internal cursors is a localized correction using the existing SQLite interface. Independent dictionary-factory and `sqlite3.Row` probes demonstrate its feasibility without dependency, infrastructure or public-interface changes.

The test compatibility changes support the repository’s stated Python baseline without changing production migration semantics. No broader prerequisite or scope expansion was introduced.

## 2. Invariant analysis

**Application row presentation cannot redefine internal state evidence.**  
Internal cursors produce tuples independently of the connection’s application factory. The focused regression covers bootstrap, retry, null/additive transitions, checks, sessions and schema-drift refusal with `sqlite3.Row`. Independent dictionary-factory probes also passed, including corrupted-hash refusal.

**The correction preserves application connection behavior.**  
A guarded session still returned application dictionaries in the independent probe. The connection’s factory remained unchanged after migration and readiness operations.

**Crash recovery retains the same closed outcomes.**  
Actual process termination after table creation, insertion or metadata update recovered the complete previous state, with the added table absent. Termination after COMMIT recovered the complete candidate. These probes exercised the revised cursor path with `sqlite3.Row` enabled.

**State publication remains inside the original transaction boundary.**  
The helper changes cursor presentation, not database connection ownership or SQL ordering. BEGIN IMMEDIATE still precedes baseline inspection, and schema creation, seeds, metadata publication and final verification precede COMMIT. The focused rollback and competing-writer tests passed.

**Initialization and stale-baseline behavior remain intact.**  
The 29-test suite retained passing coverage for seed non-replay, user-data preservation, wrong/stale tokens, competing sessions and failed publication. The remediation introduces no new insertion or retry path.

## 3. Risks and next action

The original limitations remain: ordinary SQLite durability assumptions apply; sessions coordinate cooperating callers; arbitrary SQL and application connections bypassing the protocol are outside that guarantee. These limitations remain accurately documented.

**Next action:** combine this retained State GO with the originating Code reviewer’s re-verdict on the same tuple.
