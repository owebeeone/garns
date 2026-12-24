# Supplement revision 2 — STATE-AXIS REVIEW

**Review object:** Phase 6 `supplementrepair.gyld.py`, candidate GWZ `2a5599595bdc8dd1279e7df7bcab8fcd6f793dc3`, garns `d6de6b5a48e67ebaab455f14b6a99fb7a02ef2e3`  
**Baseline:** GWZ `ca0a7fd99b5d431400b81744387a091842f627fc`, garns `3cbdc984f095261cc2890635732a2010ceb1adc8`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph state and fail-closed import. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — One new P2. I pre-commit to GO on a revision resolving P2-2 as specified.

---

## 0. Evidence base

Verified tuples and pin before and after. Reviewed prior evidence, `Supplement-RemPlan.md`, repair Gyld, `git diff` from `3084cf3b`, `selected_extended.rs` 1–238 and candidate wheel via `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized eleven selected forms and consistent imported references. The native publisher and importer can enforce this using existing carriers. Tests, Gyld and GWZ bookkeeping remain authorized. No dependency or other implementation changes required.

| Prior finding | Closure |
|---|---|
| State P2-1 | Closed. Original `work.result` injection failed with `redirected local label`. All 246 structural name injections failed. |

## 1. Findings

### [P2-2] Selected references accept contradictory foreign result types

`extended.rs` 108–118 checks links but ignores `e.ty`. `import.rs` 1328–1333 bypasses ordinary query validation for these paths.

In repeated-instance 75.1, change only `nodes["n-c7573f7f774423e1"].result_type` to `{"ref":"n-a67e27e46173a78b"}`. Import and re-export preserve this graph exactly. The selected `app.S.name` field declares `Text` yet its expression now claims `other.S`. The same injection succeeds on 87.1’s `work.result` despite `step work:Text`.

Reject unsupported result types on these selected paths or validate them against checked declarations. Regression-test both single-property mutations and unchanged round trips.

## 2. Invariant analysis

All eleven positives, negatives, shadowing controls, repeated instances and three exercised queries behaved correctly. All 28 existing name substitutions failed.

## 3. Risks and next action

No filesystem transition changed. Repair the result-type check and replay both mutations.
