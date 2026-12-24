# Inspection remediation 1 — STATE-AXIS REVIEW

**Review object:** `inspectionrepair.gyld.py`, GWZ `aa1da62f1e596167ebcc82b2ff89deed9b37adc3`, garns `336684ce919cad26b015771487353ef5b6a56453`  
**Baseline:** GWZ `c9f6ece4416494abc6454578044c165c0188f56c`, garns `0df24f2baf0538bbf541ce03315c213ece357626`, git show/diff  
**Date:** 2026-12-24 AEDT  
**Axis:** State. Independent, adversarial, read-only. No reliance on parallel review. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2 blocks scoped landing.

## 0. Evidence base

Verified tuples and pins twice. Read Phase 6 entry, PrivateAudit, migration and verdict records, remediation plan, prior State report, probe, discovery and audit changes. Ran release probe with in-memory sources.

## Problem, requirement provenance, and scope

Owner requires private inspection and active separate legacy coverage. `Revision.selection` includes required and optional relationship declarations. Correct inspection locally. Compiler and dependencies remain reference-only.

## 1. Findings

### [P2-4] Resource-body relationships escape inspection

`inspect_selection.rs:181–188` examines only row fields. In `test_selection_inspection.py` modifier fixture replace Links contents with

```garns
public record Link {id: Text}
public resource Rows of Link {
    identity(id) supplied
    identity owner: right.Rows
}
```

Probe returns complete success, empty references and only left reachable for that family. `check_public_inventory.py:614–626` therefore passes the stray owner. Resource members explicitly allow `relationship_decl`. Inspect resource clauses too or fail closed when unresolved. Assert one reference and `E_REFERENCE_FAMILY` for right, success for left, including optional syntax.

## 2. Invariant analysis

Fresh replacement reviewer reran original counterexamples.

| Prior | Closure evidence |
|---|---|
| P2-1 closed | Required row owner recovered alone and alongside nested identity |
| P2-2 closed | `Main.app` reaches left, excludes right |
| P2-3 closed | Two qualified owners, ambiguous path null |

1,156 retained IDs byte-match dry discovery. Adding 354 legacy gives 1,510 unique passes. All 54 renamed IDs reconcile. Recounts total 1,495 selections and 2,101 references.

## 3. Risks and next action

Repair P2-4 and recheck. Retirement remains separately blocked by diagnostic fidelity, mixed assertions and outstanding tooling consumers.
