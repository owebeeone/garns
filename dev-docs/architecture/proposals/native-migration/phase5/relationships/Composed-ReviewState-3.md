# Composed — STATE-AXIS REVIEW 3

**Review object:** DRAFT `garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/composed.gyld.py`, GARNS `cfebe70c467a495f7ad412d57302dacdb863e7be`, GWZ `0e940b6433a4baf3bffc0d67ed42343af1d421b5`.  
**Baseline:** GARNS `09ebbaf`, GWZ `13234157`. Committed remediation diff from `d0967e8`.  
**Date:** 2026-12-23 AEDT  
**Axis:** State. Independent, adversarial, read-only and peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero open State findings.

## 0. Evidence base

Verified both SHAs before and after. Read `Composed-RemPlan-2.md`, changed runtime and composed checker, `tests/test_composed.py` 127–182 and installed `t3` (14 passed). Ran 40 isolated installed cases and negative controls.

## Problem, requirement provenance, and scope

Owner requires deferred unbound checks and independent invalid-expression rejection. Local Rust operand selection and regression tests address premature Integer commitment. No infrastructure, dependency or external changes required.

## 1. Closure

| Finding | Independent verification |
|---|---|
| P2-1 original | Closed. Both arm orders defer direct annotations and sibling reads. |
| P2-1 subsequent | Closed. `d+z`, `z+d` and `d+d` defer identically. |

## 2. Invariant analysis

Repeated reports matched exactly across selection and library reuse. Float64 selections completed. Integer and Text failed. Missing names and lossy literals failed independently. Mixed constant/runtime host arguments round-tripped identical graph JSON.

## 3. Risks and next action

Both corrections are local. Reconcile the outstanding aggregate rerun before broader acceptance.
