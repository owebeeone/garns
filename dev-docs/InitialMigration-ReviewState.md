# InitialMigration — STATE-AXIS REVIEW

**Review object:** Initial low-level migration implementation: `garns/migrations/`, `tests/test_migrations.py`, `README.md` and `dev-docs/InitialMigrationImplementation.md`.
**Baseline:** GARNS member `c3cd2d1e361dde6a664396792bed82d791564cf3`; workspace `2448b15ae98958bd67528007b3d27772ecc25a14`. Implementation and controlling member documents read through `git show` at the pinned member SHA. Both HEADs verified at review start and end; neither moved.
**Date:** 28 October 2026.
**Axis:** Durable-state semantics, transaction boundaries, failure recovery and concurrency. Independent, adversarial, read-only. The other axis runs in parallel; nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no P0, P1, P2 or P3 findings.

---

## 0. Evidence base

Read:

- `garns/migrations/model.py`, lines 1–181: input validation, canonical serialization, fingerprint domains, immutable relation contracts and transition classification.
- `garns/migrations/sqlite.py`, lines 1–174: connection preconditions, transaction ownership, physical-schema inspection, metadata integrity, application, readiness checks and cooperating sessions.
- `garns/migrations/__init__.py`.
- All of `tests/test_migrations.py`.
- Package API README, repository README migration declaration and controlling implementation brief.
- Committed `dev-docs/BackendPluginInterface.md` and `dev-docs/BackendSchemaIRSlice.md`.
- Workspace `docs/MigrationArchitecture.md` as a draft reference. The attempted workspace `git show` reported that this path does not exist at the pinned workspace commit; the on-disk reference was read instead. It supplies context, not additional mandatory implementation requirements.
- Applicable member/workspace agent instructions, review-loop skill and canonical report template. No other current reviewer report was inspected.

Ran the authorized focused command:

```text
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests /tmp/garns-relationship-check-env/bin/python -m unittest tests/test_migrations.py -q
```

Result: **27 tests passed**.

Independent Python probes used temporary on-disk databases outside the repository:

- Injected exceptions immediately after additive table creation, seed insertion, metadata update and successful SQL COMMIT. Reopened each database and verified its expected baseline, table presence and retry behavior.
- Terminated independent child processes immediately after those same four boundaries. Reopening recovered the old complete state at every precommit cut and the complete new state after COMMIT.
- Applied bootstrap/additive transitions and verified reopened state under DELETE, TRUNCATE, PERSIST and WAL journal modes.
- Replaced saved manifests with malformed, noncanonical, unknown-format and invalid-boolean variants. Readiness refused all four and did not repair or overwrite the invalid metadata.

No repository files or Git state were modified.

## Problem, requirement provenance, and scope

The operator-authorized outcome is a suitable initial low-level migration implementation with stable mapping continuity, explicit database fingerprints, bootstrap/null/additive transitions and one-time initial rows. The concrete implementation gap is the absence of an executable migration route; existing analysis and backend capability declarations do not execute durable schema changes.

The implementation brief confines changes to the GARNS migration package, tests and supporting documentation. Parser/analysis components, public example schemas and dependencies remain reference-only. The unrelated `garns/frontend/module_policies.py` edit is excluded.

The bounded physical dataclass seam is consistent with that authorization: it exposes explicit relation IDs and physical names without claiming a complete GARNS lowerer. General ALTER/DROP/transforms, frontend integration, other database adapters and online upgrade choreography remain explicit deferrals.

No dependency or infrastructure expansion is necessary or introduced by this object. The brief records a SQLite transaction feasibility probe, and the focused suite plus independent probes demonstrate that the existing standard-library route supports the requested bounded transitions. No unsupported prerequisite or unauthorized component expansion was identified.

## 2. Invariant analysis

**State publication is atomic with schema and seeds.**  
`sqlite.py:124–154` performs baseline checks, DDL, inserts and marker publication within the explicit transaction established at lines 70–79. Both injected exceptions and actual process termination before commit recovered the complete previous state. Termination after commit recovered the complete candidate, including seeds. No partial state was accepted as ready.

**Lost acknowledgements do not require replaying initialization.**  
The post-COMMIT exception probe produced a committed candidate despite the caller receiving an exception. Reopening and checking the pinned candidate token established success. Applying that candidate with its own expected token returned `noop` without inserting seeds again, matching the documented reconciliation route.

**Stale writers cannot publish over an intervening migration.**  
`BEGIN IMMEDIATE` precedes baseline loading. The focused competing-connection test demonstrated exclusion while a cooperating session held the transaction, successful application after release, and refusal of subsequent stale migration/session tokens. Baseline checking and publication share the same write-lock scope.

**Corrupt or missing metadata fails closed.**  
`sqlite.py:95–118` checks metadata shape, singleton cardinality, canonical manifest decoding, saved hashes, expected binding/token and managed physical definitions. Independent malformed-manifest probes refused without modifying the record. Focused tests additionally cover absent state, empty metadata, hash mismatch and wrong bindings.

**Continued relation identity retains its physical and initialization contract.**  
`model.py:165–181` rejects removals and changes to retained table definitions, physical names or seed contracts. New physical-name conflicts are checked before writes. The planner does not infer rename continuity or adopt existing objects.

**Initialization remains a creation-time action.**  
Only `transition.additions` reaches seed insertion. Noop/null transitions retain user-edited data, and additive transitions do not recreate deleted prior seed rows. The focused tests demonstrate both behaviors.

**Connection readiness assumptions are bounded and checked.**  
The transaction entry path rejects caller transactions, unsupported durability settings, attached databases, temporary objects, writable-schema mode and disabled check constraints. Explicit SQL COMMIT/ROLLBACK also works with Python `autocommit=True`, covered by the focused suite. All four admitted journal modes survived independent reopen checks.

**Schema drift is checked before readiness and publication.**  
Managed declarations must match the emitted SQL, with unexpected explicit indexes or triggers refused. This conservatively rejects equivalent manually recreated definitions; that policy is documented. Business-data reconciliation is deliberately absent.

**The recovery grammar remains bounded.**  
For the admitted route, durable outcomes are the complete prior state or the complete candidate state. Missing/corrupt metadata and schema drift are refusal states requiring operator diagnosis. The implementation does not automatically reinterpret those states as bootstrap permission.

## 3. Risks and next action

The evidence covers the bounded SQLite route under ordinary SQLite filesystem and durability assumptions. Process termination probes do not certify storage hardware against power loss. Arbitrary SQL, custom connection behavior, manual metadata edits and application connections bypassing the protocol remain outside the documented coordination guarantee.

The API accurately distinguishes a point-in-time `check` from a transaction-scoped cooperating `session`. Production activation still requires application integration or external maintenance fencing, as documented; that is not a blocker for this low-level increment.

**Next action:** merge this independent GO with the other axis’s verdict for the same pinned tuple.
