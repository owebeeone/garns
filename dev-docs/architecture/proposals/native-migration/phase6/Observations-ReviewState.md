# Observations — STATE-AXIS REVIEW

**Review object:** Phase 6 observations.gyld.py, candidate GWZ ad485960a9656413b8a66900513b2d4a5e7d594e / garns 825af242244d30c1e53ffa68d4f22d05caeeb859  
**Baseline:** GWZ 24a15f280e2e417485425b4452c00ac01fd58935 / garns 4c9d8350c5656d46059be58861a2dae270a794b1, `git show` and `git diff`.  
**Date:** 2026-12-24 UTC  
**Axis:** Inventory, route independence and observable assertions. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — two P3 coverage gaps. Scoped landing only.

---

## 0. Evidence base

Verified both tuples and GWZ pins twice. Read observations:6–14, inspectionverdict:6–9, inspectionrepair:6–9, audit:109–164, migrated tests and original counterparts. Logs passed 1,630 combined, 1,276 rehearsal, 438 blocked-import wheel, 57 Rust and both seven-test public runs.

## Problem, requirement provenance, and scope

Owner requires auditing 354 legacy cases, migrating observable behavior and retaining private checks. Existing wheel supports localized controls. Tests and audit only. Compiler and dependencies remain reference-only.

## 1. Findings

### [P3-1] Missing import masks collector coverage

`legacy_tests/test_module_collector.py:100–116` maps solely to fixture 153. Wheel reports E_IMPORT_MISSING and E_NAME. Add `other.garns` containing `export module X {}`. Confirm clean resolution, then append `type Bad=id` inside M and require E_NAME. Both controls reproduced. Current fixture misses scope leakage.

### [P3-2] Selection cannot establish creation count

`tests/test_candidate_contracts.py:638–642` filters applications to Data via lines 38–50. An additional Name creation passes unnoticed. Assert created paths with a positive extra-creation control or rename the test to describe selection alone.

## 2. Invariant analysis

All 354 unique legacy IDs appear in baseline and index. Combined discovery equals disjoint retained and legacy inventories. Rehearsal IDs match retained exactly.

## 3. Risks and next action

Land the subset while retaining legacy. Diagnostic provenance, query details, private contracts and the coverage gaps preclude retirement.
