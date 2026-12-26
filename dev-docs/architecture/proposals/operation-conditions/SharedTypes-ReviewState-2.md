# SharedTypes — STATE-AXIS REVIEW 2

**Review object:** `shared-types.gyld.py` DRAFT remediation at `a175e3685106945095b487dbc96e6e777a916fa6`  
**Baseline:** `2d80e0a0e65edc5ee9b8b6a1f224561e626fb54c`, GARNS `241b0d9`  
**Date:** 2026-12-25 UTC  
**Axis:** Independent, peer-blind, read-only retained-state review.

**Verdict: NO-GO** — one new P2.

## 0. Evidence base

HEAD matched before and after. Read `SharedTypes-RemPlan.gyld.py`, snapshot diff and member diff. Ran synthetic probes through `run-garns-tests` with updated debug build.

## Problem, requirement provenance, and scope

Owner requested retained cross-module identities and round trips. GARNS publication and import suffice. Dependencies remain reference-only.

## 1. Findings

### [P2-3] Erasing both links bypasses replay

`import/enums.rs:161–168` accepts unresolved paths with absent variant links. `import/insertions.rs:52–59` then skips destination validation. Export `set event {stage = Shared.Stage.Ready}`. On both variant path and module head, remove `name_details`, set `view` to `structural` and `result_type` to null. Import succeeds despite losing checked variant identity. Require importer rejection using retained destination and syntax. Regression-test canonical, package-qualified and renamed imports.

## 2. Invariant analysis

| Finding | Closure evidence |
|---|---|
| P2-1 | Closed. Both aliases round-trip byte-identically. |
| P2-2 | Closed. Redirecting `stage` to `backup`’s enum fails `E_GRAPH_FORMAT`. |

## 3. Risks and next action

Close P2-3 before acceptance.
