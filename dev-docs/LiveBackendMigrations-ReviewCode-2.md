# LiveBackendMigrations — CODE-AXIS REVIEW

**Review object:** PostgreSQL/MongoDB physical migration adapters, live tests and ownership helpers, optional drivers, API documentation and controlling implementation brief at member `eb9daac1217996d8aaab0694a53e69e63757e1ca`.

**Baseline:** GARNS member `eb9daac1217996d8aaab0694a53e69e63757e1ca`; workspace `b60a5f8dcb1e32367a7298691db68911735d2769`. Both HEADs matched at review start and end. Committed implementation was read with `git show HEAD:path`; the reviewed executable files matched HEAD.

**Date:** 28 October 2026.

**Axis:** Code, including Surface, physical-contract compatibility and requirement provenance. Independent, adversarial, read-only. This fresh reviewer replaces the original Code reviewer following the admission-rule change and inherits both original Code findings. Nothing here relies on the current-round State report.

**Verdict: GO** — both inherited Code P2 findings are closed by independently rerunning their counterexamples against the corrected tree. No new blocking finding or architectural root cause was established.

---

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
| --- | --- | --- | --- |
| Code P2-1 | Refuse PostgreSQL nullable snapshots before publication and when loading previous state; retain MongoDB required-nullable enforcement. | The original nullable fixture now fails PostgreSQL bootstrap with the presence-encoding diagnostic, leaving no application table or marker. An additive nullable candidate also refuses while preserving the original baseline. A synthetic previously published nullable manifest refuses readiness and guarded session entry. Against MongoDB, the same fixture admits explicit null and rejects omission inside the documented guard. | **CLOSED** |
| Code P2-2 | Reject rewrite rules on managed application and metadata relations. | Independently installed the original `ON INSERT … DO INSTEAD NOTHING` rule on `companies`, then `_garns_state`. For each relation, `check`, migration application and session entry refused with the rewrite-rule diagnostic. No application operation was yielded and the marker remained unchanged. Dropping each rule restored readiness; a subsequent guarded insertion persisted. | **CLOSED** |

Closure rests on the live retraces below, not solely on the remediation claims or passing regression suite.

## Changed-range analysis

Compared member `91275401e8e7ccb0f3557caa02a1472d4bd4bc76` with the reviewed member.

Production changes are confined to `garns/migrations/postgresql.py`:

- `_admit` rejects nullable columns; both candidate admission and saved-manifest loading invoke it.
- Constraint inspection checks deferrability, initial timing and validation.
- Managed relations reject entries in `pg_rewrite`.
- Index inspection requires an immediate, ready, valid, unique primary index.

The accompanying live tests cover nullable admission, MongoDB omission/null behavior, rewrite rules on application and metadata relations, and both deferrable-primary-key timing variants.

Documentation records PostgreSQL’s narrowed admission and accurately distinguishes successful normal-abort regression coverage from incomplete MongoDB additive process-kill retry evidence. Remaining changed files contain prior reports, the merged remediation plan and replacement-review prompts.

These changes match the merged dispositions. The nullable refusal changes compatibility and justifies the fresh replacement review. It remains a bounded admission correction; the catalog checks remain bounded verification corrections. **No new architectural root cause or unauthorized implementation expansion was identified.** MongoDB, ownership helpers, optional dependency declarations and reference-only model/SQLite sources have no remediation changes.

## 0. Evidence base

Read:

- `garns/migrations/LIVE_BACKENDS.md` first, before implementation and prior reports.
- Workspace/member instructions and `AGENTS_GWZ.md`.
- Review-loop skill and its canonical prompt/report template.
- Checkpoint metadata and replacement Code prompt.
- Controlling `dev-docs/LiveBackendMigrations.md`.
- Both prior-round reports and the merged remediation plan.
- Complete committed PostgreSQL/MongoDB adapters, live tests, ownership helpers and optional requirements.
- Shared physical model, SQLite executor, migration README, backend-interface and snapshot/identity references.
- Recorded adjacent findings.

Executed the authorized gate with both live endpoints enabled:

```sh
GARNS_TEST_POSTGRES_DSN='dbname=postgres' \
GARNS_TEST_MONGO_URI='mongodb://127.0.0.1:27119/?replicaSet=garns_test_rs' \
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=.:tests \
/tmp/garns-relationship-check-env/bin/python -m unittest \
tests/test_migrations.py tests/test_live_migrations.py tests/test_backends.py -q
```

**Result: 66 tests passed in 6.632 seconds.**

Additional independent probes used these ownership-helper allocations:

| Database | Probe |
| --- | --- |
| `garns_test_e1bace1e72254307b3fafb27e5257587_c2presence` | PostgreSQL nullable bootstrap/additive refusal and saved nullable-state refusal |
| `garns_test_496f8850a3f24c5dafe972d3fa940097_c2presence` | MongoDB omitted versus explicit-null guarded writes |
| `garns_test_6f034062448f47ecbd31544c839f096d_c2rules` | Original rewrite-rule counterexample on application and metadata relations |
| `garns_test_6c5ae11907bd495e86a29287bcb563bc_c2names` | PostgreSQL explicit namespace, preserved case, text primary key, minimum signed integer and dict-row presentation |
| `garns_test_eb5ebec464d043a395c3ce10352d4217_c2raw` | MongoDB `RawBSONDocument`, preserved names, text primary key and minimum signed integer |

All five contexts completed ownership-checked cleanup. Additional presentation/name probes also completed null and verified no-op transitions.

No repository files were written, no Git mutations occurred, and no service or global configuration was changed.

## Problem, requirement provenance, and scope

The operator requested live PostgreSQL and MongoDB execution of the existing bounded physical Snapshot/Token migration contract, with disposable databases, optional drivers, conspicuous resource names and ownership-checked cleanup. The concrete gap was the absence of these live adapters beside the existing SQLite executor.

The controlling brief requires retained names, explicit baseline checks, bootstrap/null/additive transitions, one-time initialization, guarded cooperating operations and honest preservation or refusal of physical semantics. It does not authorize general lowering, grammar, renamer implementation, arbitrary transforms or production online-upgrade coordination.

The existing supported route works: the prescribed live gate and independent probes succeeded using the existing PostgreSQL endpoint and task-owned MongoDB replica set. No broader infrastructure or dependency change is necessary.

PostgreSQL’s refusal is a localized supported alternative to adding presence encoding or a typed write API. It addresses the original counterexample without weakening required-presence semantics or expanding implementation scope. The catalog corrections similarly address preexisting managed-relation drift without attempting to fence arbitrary external DDL.

Existing SQLite’s nullable-presence limitation and incomplete MongoDB additive process-kill retry evidence are separately recorded. Neither authorizes adjacent implementation work or establishes a blocker for the guarantees admitted here.

## 2. Invariant analysis

**Nullable admission and compatibility.** PostgreSQL `_admit` at lines 57–61 runs before migration writes and during saved-state loading at line 121. The independent bootstrap probe found no published objects. The additive probe preserved the old token. MongoDB continued to distinguish explicit null from omission. The documentation at `LIVE_BACKENDS.md:20–25` exposes this capability difference.

**Managed write behavior.** The `pg_rewrite` check at PostgreSQL lines 95–96 applies through `_shape` to application and metadata tables. The original insertion-suppression attack now refuses before application access or marker advancement. Removing the rule restores the positive control.

**Primary-key timing.** Changed constraint/index checks explicitly require the supported timing and index state. The enabled regression suite passed the normal upsert control and refusal cases for initially immediate/deferred deferrable keys on application and metadata relations.

**Coordination and atomicity.** PostgreSQL takes its transaction advisory lock at line 43 before namespace or baseline inspection. DDL, seeds, verification and marker publication remain inside that transaction. Enabled tests passed bootstrap/additive rollback after injected failure, guarded application rollback and competing-session exclusion.

MongoDB writes the shared marker before inspecting existing catalog properties outside the transaction session. New collection/index creation, seeds and marker publication use the transaction session. The implementation and documentation agree on this boundary and explicitly exclude arbitrary external DDL. Enabled tests passed normal abort/retry and competing-marker conflict cases.

**Names and driver presentation.** Independent probes preserved mixed-case physical names, text primary keys and signed-64-bit minimum values. PostgreSQL internal tuple reads remained independent of the caller’s dict-row factory. MongoDB bootstrap, guard, null transition, no-op and readiness worked with `RawBSONDocument`.

**Baseline and initialization.** The enabled suite passed wrong/missing/stale-token refusal, conflicting-name refusal, unsupported retained-contract changes, seed non-replay and corrupted-marker refusal.

**Surface walkthrough.** Documentation provides optional installation, module imports, caller-owned lifetimes, explicit bootstrap, pinned-token transitions and reconciliation. PostgreSQL namespace defaults and transaction restrictions are stated. MongoDB’s mandatory explicit session argument, transient conflicts and ambiguous commit behavior are visible. General repair/inverse migration is explicitly unsupported; it is not represented as an available lifecycle operation.

**Cleanup.** Helpers allocate exact random test names and verify ownership evidence before deletion. Every independent allocation completed that cleanup route.

## 3. Risks and next action

Live evidence covers PostgreSQL 18.1 and MongoDB 8.0.34 on the supplied replica set; it does not certify every admitted version or topology.

This review did not repeat process-kill testing. MongoDB additive eventual retry after process termination remains explicitly unproven; passing normal-abort tests do not close that evidence gap.

PostgreSQL nullable snapshots from the initial adapter now refuse, including existing saved state. That compatibility change is intentional, documented and independently verified.

**Next action:** Merge this GO with the independent State verdict on the same exact tuple. This report accepts only the scoped physical adapters and documented guarantees; it does not authorize broader implementation or additional Git operations.
