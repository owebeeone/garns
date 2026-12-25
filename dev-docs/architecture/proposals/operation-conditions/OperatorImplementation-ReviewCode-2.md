# OperatorImplementation — CODE-AXIS REVIEW 2

**Review object:** `garns/` and `sre/` at `88ddf8f3543967e0394b62420cbf791be4c2d550`, DRAFT `implementation.gyld.py`  
**Baseline:** `dee2ed69ca4e5266a4f490e8fd31a63c8d08fc1b`  
**Date:** 2026-12-25  
**Axis:** Interfaces and compatibility. Independent, adversarial, read-only.

**Verdict: NO-GO** — one new P2 blocks. I pre-commit to GO on a revision resolving P2-4 as specified.

## 0. Evidence base

`git rev-parse HEAD` matched at start and end. Read `OperatorImplementation-RemPlan.gyld.py` and `git show HEAD`. Reproduced prior cases through debug `resolve_application_sources` and `from_graph_json`.

| Prior finding | Closure evidence |
|---|---|
| P2-1 | Closed. Both short-circuit guards roundtrip. Unguarded optional fails typing. |
| P2-2 | Closed. Transparent `type` and `value` parameters roundtrip in direct and calculated assignments. |
| P2-3 | Closed. Removing signature, fold and result while retaining another table fails import for parameter and projection operands. |

## Problem, requirement provenance, and scope

Owner-authorized operator implementation requires preserving legacy same-unit guard sums. The repairs remain within compiler, graph and test scope. Dependencies remain reference-only.

## 1. Findings

### [P2-4] Incomplete parameter evidence breaks unrelated same-unit guards

`build/library/analysis/calls.rs:354–358` retains only parameters participating in signatures. `import/arithmetic.rs:111–115,141–156` requires matching evidence for every v2 guard sum.

With Integer intents A and B, `r:identity[Rows]`, `r.x:A`, `a:A`, `require { a >= r.x + a }` and `set r {x = a}`, v1 roundtrips. Adding only `public operator -(B,B): B` produces v2 with untyped `a`. Import fails `missing checked arithmetic`. Reversing operands passes.

Retain sufficient nominal parameter evidence for legacy sums. Regression-test both orders with unrelated signatures and preserve P2-3 rejection.

## 2. Invariant analysis

Adding an A-based signature restores roundtrip, isolating the selective retention failure.

## 3. Risks and next action

Recheck guard compatibility after the localized repair.
