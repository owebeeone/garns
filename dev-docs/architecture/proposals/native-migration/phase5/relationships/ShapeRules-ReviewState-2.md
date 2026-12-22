# ShapeRules — STATE-AXIS REVIEW 2

**Review object:** `phase5/relationships/shaperules.gyld.py` DRAFT and combined remediation  
**Baseline:** GWZ `7da97a8..f983dedd535069523f583b424c453382be719689`, GARNS `63bdce4..2cc51b1bce466dff34c69072647e8fa02bd5c241`. Verified unchanged before and after.  
**Date:** 2026-12-22  
**Axis:** Fail-closed checking and session state. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero open State findings.

## 0. Evidence base

Read committed remediation diff from `887c76d`, `ShapeRules-RemPlan.md`, DRAFT, `test_shape_rules.py` lines 72–95 and `test_test_groups.py` lines 18–38. Focused log passed nine tests. Groups log passed ten and eight tests. Replayed synthetic cases using `shapes2/clean/bin/python -I -B`.

## Problem, requirement provenance, and scope

Owner requires rejection of malformed matching records alongside JSON and consistent inverse checks. Local Rust admission and modifier fixes address observed failures. Corpus selection assertions now require exactly both translated corpus classes and exclude both from unit discovery. Runner, applications and dependencies remain unchanged.

## 1. Closure table

| Finding | Disposition | Evidence |
|---|---|---|
| State P2-1 | Closed, local | `defaults.rs:878–882` rejects disproved integer arms individually. `test_union_constraint` and fresh-wheel replay passed. |

## 2. Invariant analysis

Original `J|S` case with `n=0` failed consistently with `E_CONSTRAINT` across check → analyze → check in both Positive/Text orders. `1` and `"abc"` succeeded. `Positive|Integer` admitted zero. Direct Positive and Positive/null rejected zero. Block-form Integer inverse failed in both modes. Library checking rejected `optional[list[T]]` inverse and retained incomplete status for unresolved `T`.

## 3. Risks and next action

Merge focused verdicts after checking remaining suite receipts. Broader Phase 5 readiness remains separate.
