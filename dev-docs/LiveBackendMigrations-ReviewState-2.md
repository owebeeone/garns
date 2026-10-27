# LiveBackendMigrations — State-AXIS REVIEW

**Review object:** PostgreSQL/MongoDB migration adapters, live integration tests and ownership helpers, optional drivers, API documentation and controlling implementation brief at member `eb9daac1217996d8aaab0694a53e69e63757e1ca`.

**Baseline:** GARNS member `eb9daac1217996d8aaab0694a53e69e63757e1ca`; workspace `b60a5f8dcb1e32367a7298691db68911735d2769`. Both HEADs matched the checkpoint at review start and end. Implementation sources were inspected using `git show HEAD:path`; the reviewed implementation files had no working-tree differences.

**Date:** 28 October 2026.

**Axis:** State, including the assigned Surface checks: durable transitions, baseline inspection, rollback, coordination and fail-closed behavior. Independent, adversarial and read-only. This is the fresh replacement State review for round 2. Nothing here relies on the current-round parallel review.

**Verdict: GO** — both inherited State P2 findings are closed. No new blocking finding or architectural root cause was established.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
| --- | --- | --- | --- |
| State P2-1 | Validate constraint deferrability, initial timing and validation status, plus primary-index enforcement flags, on application and metadata relations | Independently reran the original key-replacement attack on `companies` and `_garns_state`, with both `DEFERRABLE INITIALLY IMMEDIATE` and `DEFERRABLE INITIALLY DEFERRED`. Every variant refused `check`, guarded session entry and migration application. Normal guarded upsert succeeded before drift. Restoring immediate primary keys restored readiness. Marker hashes remained unchanged after refusals. The committed regression also passed. | **Closed** |
| State P2-2 | Reject managed rewrite rules, including metadata rules | Independently installed `ON INSERT ... DO INSTEAD NOTHING` rules on `companies` and `_garns_state`. Each refused all three entry points before application access or marker advancement. Removing each rule restored readiness; subsequent guarded insertion and null migration succeeded. The committed regression also passed. | **Closed** |

These closures come from rerunning the original counterexamples as the replacement reviewer, rather than accepting the implementer’s disposition or relying solely on the suite result.

## Changed-range analysis

Compared with initial member `91275401e8e7ccb0f3557caa02a1472d4bd4bc76`, implementation changes are confined to `postgresql.py`, its live regressions and backend documentation. Additional changed files record prior reports, remediation, findings and replacement review prompts.

The PostgreSQL changes:

- Refuse nullable snapshots before applying them and when loading a saved baseline.
- Inspect constraint deferrability, initial timing and validation status.
- Reject managed rewrite rules.
- Verify primary-index uniqueness, validity, readiness and immediate enforcement.

The nullable refusal changes admission compatibility, justifying the fresh replacement pair. It follows the prior report’s bounded refusal option and preserves the required-presence requirement rather than weakening it. I independently verified refusal before bootstrap objects exist and refusal when loading a previously stored nullable manifest.

MongoDB implementation, ownership helpers, optional dependency declarations and shared model/SQLite implementation are unchanged by remediation. The documentation now distinguishes observed crash evidence from unproven MongoDB additive process-kill retry behavior.

No change outside the stated dispositions or authorized component boundary was established. No new architectural root cause was found.

## 0. Evidence base

Read or inspected:

- `garns/migrations/LIVE_BACKENDS.md` before implementation/design inspection.
- Workspace/member instructions and workspace `AGENTS_GWZ.md`.
- Review-loop skill and canonical reviewer/report template.
- Checkpoint, controlling brief, both prior-round reports, merged remediation plan and separate findings document.
- Complete committed PostgreSQL/MongoDB adapters, live tests, ownership helpers and optional requirements.
- Shared physical model and relevant SQLite, migration README, backend-interface and identity/snapshot references.
- Changed implementation range from the initial checkpoint.

Ran the prescribed gate with both real endpoints enabled:

```text
GARNS_TEST_POSTGRES_DSN='dbname=postgres'
GARNS_TEST_MONGO_URI='mongodb://127.0.0.1:27119/?replicaSet=garns_test_rs'
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests
/tmp/garns-relationship-check-env/bin/python -m unittest
tests/test_migrations.py tests/test_live_migrations.py tests/test_backends.py -q
```

Result: **66 tests passed in 6.579 seconds**, with neither live backend skipped.

Independent probes allocated these exact databases through the ownership helpers:

| Engine | Database | Purpose |
| --- | --- | --- |
| PostgreSQL | `garns_test_73881cca0a3845f28dbc87f8d96d5eb1_statekeys` | Original timing and rewrite counterexamples, metadata coverage, positive controls and unchanged markers |
| PostgreSQL | `garns_test_f6829f0a20374d43a227158dee3e610e_statepresence` | Nullable bootstrap refusal and refusal of a saved nullable baseline |
| MongoDB | `garns_test_21426641612d463ba0b3d38cb4f80fd7_statepresence` | Required nullable omission refusal and explicit-null acceptance |
| PostgreSQL | `garns_test_fbfda476132b4d9ab805ccdd73181fb1_statevalidate` | Unvalidated metadata CHECK refusal and successful readiness after validation |

All four contexts completed ownership-checked cleanup. No repository writes, git mutations, global configuration changes or unrelated database operations were performed.

## Problem, requirement provenance, and scope

The operator requested real PostgreSQL and MongoDB execution of the existing bounded physical Snapshot/Token migration contract, using disposable, conspicuously named resources. The concrete gap was the absence of those live adapters alongside the existing SQLite executor.

Authorized deliverables are the adapters, optional drivers, integration tests, ownership-checked provisioning/cleanup and related documentation. General lowering, grammar, renaming, transforms, production integration, existing server configuration and unrelated frontend changes remain outside scope. Existing model/SQLite behavior is reference-only unless demonstrated necessity requires otherwise; this revision does not change it.

The existing supported route is feasible: the prescribed suite passes against the supplied PostgreSQL server and isolated MongoDB replica set. No broader infrastructure or dependency change is necessary to deliver this increment or resolve the inherited findings.

The fixes address specific managed-relation semantics through localized admission and catalog checks. Rejecting an unsupported nullable representation is within the original requirement to preserve presence semantics and refuse unsupported contracts. It does not require a general typed-write API or logical lowerer.

The separate findings document records the adjacent SQLite nullable-presence limitation and incomplete MongoDB additive process-kill retry evidence. Neither observation was silently converted into implementation scope or a prerequisite for this bounded deliverable.

## 1. Findings

No open P0, P1, P2 or P3 findings established.

## 2. Invariant analysis

**Primary-key semantics:** The corrected inspector checks timing and validation before discarding catalog fields. The original deferred-duplicate and upsert counterexamples now stop at admission. Both application and metadata keys were tested with initially immediate and initially deferred deferrable constraints. Normal guarded upsert remained successful.

The additional metadata probe replaced its CHECK with an equivalent `NOT VALID` constraint. Readiness refused with `unsupported constraint timing or validation state: _garns_state`; validation restored readiness.

**Rewrite behavior:** The inspector now checks `pg_rewrite` for every inspected managed relation. Application and metadata insertion-suppression rules refused readiness, session entry and migration application. The guarded body was never yielded. Marker hashes remained at the original baseline, and removing drift restored normal operation.

**Presence semantics:** PostgreSQL refused the nullable fixture before creating any public tables. A manually constructed prior nullable manifest also refused readiness and session entry. MongoDB accepted the same nullable fixture, refused omission during guarded insertion and accepted explicit `None`. The documented capability difference matches these results.

**Atomic transitions and initialization:** The enabled suite passed bootstrap, no-op, null and additive transitions, seed non-replay, unsupported-transition refusal, name-conflict refusal, marker corruption refusal, guarded application rollback and injected bootstrap/additive failures. Normal abort paths preserved the old baseline and allowed subsequent successful application.

**Coordination:** PostgreSQL takes its transaction advisory lock before namespace, marker and baseline checks; the live contention regression passed. MongoDB establishes its cooperating write-conflict boundary through the metadata document before inspecting existing catalog state. Its contention regression passed. Catalog inspection remains outside the transaction session, while supported creation, initialization and marker publication use the transaction session.

Documentation explicitly excludes arbitrary external DDL from this fencing guarantee and requires MongoDB callers to pass the yielded session to every application operation.

**Surface:** The documentation identifies optional installation, module imports, caller-owned lifetimes, expected-token use, guarded sessions, supported transitions, refusal conditions and backend-specific retry responsibilities. The prescribed tests exercised bootstrap, null, additive, failure and retry paths. There is no promised general CLI or reverse-migration lifecycle.

**Resource ownership:** Helpers generate exact random `garns_test_` names and require ownership evidence before cleanup. Independent probes used only those helpers and completed cleanup successfully.

## 3. Risks and next action

Live evidence covers the supplied PostgreSQL 18.1 server and MongoDB 8.0.34 replica set, not every admitted version or production topology.

MongoDB additive process-kill eventual retry remains explicitly uncertified. This review did not repeat the long crash probe or infer eventual recovery from normal rollback tests. Ambiguous commit outcomes and transient transaction conflicts retain the documented caller reconciliation requirements.

The next action is to merge this State GO with the independent current-round Code verdict at the same tuple. This report accepts only the bounded live-adapter increment reviewed here.
