# NullableDefaults — STATE-AXIS REVIEW

**Review object:** DRAFT `nullabledefaults.gyld.py`, GARNS adad0a5a7549847a58a0b7c7a16e3f5d884f7a9a, GWZ 0e48a0134fdf892a31c528fad1bfd01abd1e19fd.  
**Baseline:** GARNS 38676f7, GWZ 5d23726, committed diffs.  
**Date:** 2026-12-22  
**Axis:** State. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — both local blockers closed. No new findings.

## 0. Evidence base

Verified both HEADs twice. Reviewed remediation plan, prior reports, `analysis/defaults.rs:464–580`, `tests/test_nullable_defaults.py:58–77`. Replayed original counterexamples using isolated installed snapshots.

## Problem, requirement provenance, and scope

Owner authorized existing-rule Rust default corrections. Transparent alias equivalence and constant plan step 6 require carrier preservation and checking independent siblings. Local resolver and regression changes suffice. Dependencies remain reference-only.

## 1. Closure

| Finding | Result |
|---|---|
| State P2-1 | Closed. `list[O]`, `L`, `optional[L]` accepted `["s"]` across check/analyze/check. `[1]` failed at columns 63, 72, 82 respectively. |
| Code P2-1 | Closed. `[a,1]` and `[1,a]` failed at columns 69 and 67 on ordinary and complete checks. |

## 2. Invariant analysis

`[a,"x"]` retained exits 0/3/0. `[1,a,2]` reported both mismatches in order. `[a,missing]` retained E_NAME. `[null]` remained unsupported.

## 3. Risks and next action

Reconcile pending suite results before acceptance. Graph publication remains separate.
