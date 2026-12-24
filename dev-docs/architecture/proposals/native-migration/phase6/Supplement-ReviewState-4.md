# Supplement revision 4 — STATE-AXIS REVIEW

**Review object:** Phase 6 `supplementprojection.gyld.py`, candidate GWZ `bb86a3b96bbcb17123eb1e8fe91be373e72b1dc1`, garns `785f6336554e86fd7cab7c93b37d05ac2afd42dd`  
**Baseline:** GWZ `ca0a7fd99b5d431400b81744387a091842f627fc`, garns `3cbdc984f095261cc2890635732a2010ceb1adc8`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph state and fail-closed import. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — All prior findings replayed and closed. No new findings.

---

## 0. Evidence base

Verified tuples and GWZ pin before and after. Reviewed the cumulative diff across rounds, `Supplement-RemPlan-3.md`, `supplementprojection.gyld.py`, `import.rs` 3235–3341 and `selected_extended.rs` 278–318. Probed the revised wheel using `supplement-d/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized eleven selected compiler cases and consistent graph references. The projection validator now rejects independent component types while preserving the enclosing result and supported receiver types. This bounded metadata correction remains within native resolver, test, Gyld and pin scope. No dependency or infrastructure changes required.

## 1. Prior-finding closure

| ID | Result | Independent replay |
|---|---|---|
| State P2-1 | Closed | Original `work.result` injection and all 246 fabricated name edges rejected. |
| State P2-2 | Closed | Original 75.1 and 87.1 mutations and all 114 path-type mutations rejected. |
| Code P2-3 | Closed | Both 80.1 instances rejected foreign record and redundant Text types on root, suffix and field label. All 12 mutations failed. Enclosing projections retained Text. |

## 2. Invariant analysis

Eleven positives, negatives, shadowing controls, repeated instances and three exercised queries behaved correctly. All 28 declaration substitutions failed. Independent existential predicate and operation projection controls round-tripped exactly.

## 3. Risks and next action

No filesystem transition changed. No new architectural root arose. Merge with independent review and suite evidence. Phase exit remains separate.
