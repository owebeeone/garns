# GARNS Phase 4 — STATE-AXIS REVIEW

**Review object:** GARNS `7675a97ea41704a8f9c37ad9f7dad33ac6d800c9..c1e0141439a60b28a740ef423aa5fc3c3be1f781`, DRAFT `dev-docs/architecture/proposals/native-migration/phase4/result.gyld.py`  
**Baseline:** GWZ `f75e1f385e16e0f087f2b9d8852c3f6be4fbe1e5`, GARNS `c1e0141439a60b28a740ef423aa5fc3c3be1f781`, verified before and after.  
**Date:** 19 December 2026  
**Axis:** State and failure containment. Independent, adversarial, read-only, peer blind. Filed verbatim by the lane owner.

**Verdict: GO** — no open findings. Prior State approval holds.

## 0. Evidence base

Read `Phase4-RemPlan-3.md` and the native and selected-test delta since `7675a97`. Inspected `analysis.rs:493–531,660–670,712–769` and `analysis/calls.rs:170–177,239,419,486`. Rebuilt extension passed 18 selected and 21 library tests.

## Problem, requirement provenance, and scope

Owner-authorized Rust selected analysis must contain failed dependencies under Targets and CompleteVsPassed. The local correction restores existing closure depth accounting across queued relation and component work. No architectural change, external prerequisite or Phase 5 switch.

## 1. Closure

| Finding | Verification |
|---|---|
| Depth P2-1 | The 18-relation chain returns `E_CREATION_LIMIT` at depth 3, complete coverage at 128 and identical failure at 3. |
| Prior State P2-1/2 | Cycle, uniqueness and healthy-control regressions remain green. |

## 2. Invariant analysis

Independent external read and identity-removal probes at depths 2, 3, 4, 5, 128 and 2 consistently blocked incomplete analysis without proposals at shallow limits. Both passed at 5 and 128. Initial and final reports matched. Earlier alias-depth failures also remained contained.

## 3. Risks and next action

No new local or architectural blockers observed. Record this focused verdict alongside the independent review.
