# Supplement — CODE-AXIS REVIEW 4

**Review object:** GWZ `bb86a3b96bbcb17123eb1e8fe91be373e72b1dc1`, garns `785f6336554e86fd7cab7c93b37d05ac2afd42dd`, revised candidate  
**Baseline:** GWZ `ca0a7fd99b5d431400b81744387a091842f627fc`, garns `3cbdc984f095261cc2890635732a2010ceb1adc8`, via git diff/show  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — all prior Code findings closed. No new findings.

---

## 0. Evidence base

Verified both tuples and GWZ pin before and after. Reviewed `Supplement-RemPlan-3.md`, `supplementprojection.gyld.py`, changes since `f498d570`, `import.rs:3248–3259`, `publication.rs:750–802` and `selected_extended.rs:278–318`. Ran independent in-memory probes using `supplement-d/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized consistent publication and import for eleven selected forms. The previous importer accepted contradictory final-filter suffix metadata. The correction enforces the existing producer contract locally in the projection validator. Native resolver, tests, evidence and pin remain authorized. No dependency or external implementation changes were necessary.

## 1. Prior-finding closure

| Finding | Independent replay |
|---|---|
| Code P2-1 | Closed. All original lexical collisions round-trip. |
| Code P2-2 | Closed. Fabricated input and coordination references fail. |
| State P2-2 | Closed. Selected field and workflow result type injections fail. |
| Code P2-3 | Closed. Both 80.1 suffix mutations, including `n-995fb228743f9027` → `n-a67e27e46173a78b`, fail with `unexpected projection component type`. Both receiver and field-label mutations also fail. |

## 2. Invariant analysis

Both enclosing projections retain Text and reject substituted types. Unchanged direct parameter and inverse query projections round-trip. All eleven positives and negatives, three exercised controls, repeated-instance round trips and 28 cross-instance substitutions behaved correctly.

## 3. Risks and next action

This bounded correction introduces no new architectural root cause. Merge the independent verdicts with suite evidence. Acceptance remains limited to the selected compiler forms. Phase exit remains separate.
