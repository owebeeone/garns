# GARNS protected ancestry correction — STATE-AXIS REVIEW

**Review object:** GARNS 04cbe3e..236ac6a, draft `phase3/bindings/result.gyld.py`  
**Baseline:** GWZ cc1c6a069caf53729daded3ee9e16be75f9cc558 and GARNS 236ac6a2c6c596d404fa13f36530c26bcf2fa7d5 verified unchanged before and after.  
**Date:** 2026-12-19  
**Axis:** State. Independent, adversarial, read-only, peer-blind.

**Verdict: GO** — zero blocking findings for this correction.

## 0. Evidence base

Read `git diff`, `git show`, all `q::Member` constructors, `reference/members.rs:58–340`, architecture README, application requirements, outcomes, Library gate, prior verdict and State report. Prebuilt extension passed 21 library tests and one native reopen test. Ran 20 additional aliased transitive probes across four reference forms and five creation orders.

| Prior State finding | Closure |
|---|---|
| Phase3-ReviewState-4 P2-9 | Closed. Text and Integer select correct protected targets in either order. External reads fail E_VISIBILITY. |

## Problem, requirement provenance, and scope

Owner authorized fixing lost requester bindings. Library and Privacy require caller isolation. Empty ancestry evaluation rejected legitimate specialization. Required requester identity and selected ancestor frames localize the repair to existing native queries. Tests and evidence fit scope. No dependencies, drivers or infrastructure changes required.

## 2. Invariant analysis

Both constructors bind the requester. Inherited and union queries preserve it. Path-local cycle detection and visited owner/environment pairs separate branches. Strict and ordinary retries stayed stable. Fixed `A[Text].P` yielded Text for applied Text and denied Integer in either order, despite separate open-definition denial. No durable writes changed.

## 3. Risks and next action

The documented open parameterized alias limitation remains separate. Rust scheduler tests were inspected, not executed independently. Record focused closure in the Phase 3 verdict.
