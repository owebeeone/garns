# Runtime948 — CODE-AXIS REVIEW

**Review object:** GARNS `16a7b803716d7de82438be411b249d14791bc4ef`, DRAFT `phase5/relationships/runtime948.gyld.py`  
**Baseline:** GARNS `5ca8c15`, GWZ `fd66b11` to `16c3a3dd8c66242fc302e62feb2263ef410d3655`. Both HEADs verified before and after.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero open findings.

## 0. Evidence base

Reviewed `Runtime948-RemPlan.md`, the committed remediation since `ebc85ee`, `calls.rs:1085–1110`, `import.rs:2323–2335`, and `tests/test_runtime_repairs.py`. Five focused tests passed. Independently reran synthetic checks using the revised isolated release.

## Problem, requirement provenance, and scope

Owner-approved parity948 requires consistent checked relationship paths and validator results. The importer previously accepted contradictory intermediate types. The validator confused declaration labels with intrinsic identity. Both corrections are local to the authorized resolver, tests and records. Existing graph transport suffices. Parser, dependencies, applications and SQL remain reference-only.

## 1. Closure table

| Finding | Result | Independent evidence |
|---|---|---|
| Code P2-1 / State P2-2 | Closed | Copied final Text type onto each `.parent` intermediate in both query variants. All three mutations returned `E_GRAPH_FORMAT`. |
| State P2-1 | Closed | A record named Boolean produced `E_TYPE` for both context and direct predicate validators in check and analyze. |

## 2. Invariant analysis

Both intact query graphs round-tripped identically. Ordinary Boolean validators passed both modes. The importer now enforces producer omission of intermediate result types.

## 3. Risks and next action

File focused acceptance. Full application parity and Phase 5 readiness require separate evidence.
