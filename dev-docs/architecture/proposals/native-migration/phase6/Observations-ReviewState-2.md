# Observations — STATE-AXIS REVIEW

**Review object:** Phase 6 observationsrepair.gyld.py, candidate GWZ c48c71d2879cf8e38a1ee179314b5bce44682528 / garns 58d88a979011fa4e0cacdcb1f546a4f306d1c596  
**Baseline:** GWZ 24a15f280e2e417485425b4452c00ac01fd58935 / garns 4c9d8350c5656d46059be58861a2dae270a794b1, `git show` and `git diff`.  
**Date:** 2026-12-24 UTC  
**Axis:** Observable assertions and inventory integrity. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — both prior State findings closed. No new findings.

---

## 0. Evidence base

Verified both cumulative tuples and GWZ pins at entry and exit. Read Observations-RemPlan.md, observationsrepair.gyld.py and the test diff from 825af242. Replayed both counterexamples through the isolated candidate wheel. Both revised tests passed in migratedlog. All 57 focused Rust tests passed.

## Problem, requirement provenance, and scope

The owner requires observable migration while preserving Python-specific checks. Existing native reports support both remedies within test-only scope. Compiler and dependencies remain reference-only.

## 1. Prior finding closure

| Finding | Result | Reproduction |
|---|---|---|
| P3-1 | Closed | `test_candidate_contracts.py:78–83` supplies the missing import. Fixture 153 changed from E_IMPORT_MISSING plus E_NAME to clean, then E_NAME after adding `type Bad=id`. |
| P3-2 | Closed | Lines 676–684 compare every application path. Adding explicit Name creation changed `[selected]` to `[selected, other]`. |

## 2. Invariant analysis

All 354 distinct legacy IDs match the index and remain disjoint from 1,278 retained IDs. Rehearsal discovery matches retained exactly.

## 3. Risks and next action

Confirm cumulative runs before acceptance. Preserve legacy and existing retirement holds. Published paths establish observable creation behavior only.
