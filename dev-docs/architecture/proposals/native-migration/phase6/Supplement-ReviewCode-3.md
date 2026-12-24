# Supplement — CODE-AXIS REVIEW 3

**Review object:** GWZ `ef82975e4a816cf3b734c133a54d31bbcfbeb9cb`, garns `f498d57099bb8ac88933ef27f8f9dc3053e705a4`, revised candidate  
**Baseline:** GWZ `ca0a7fd99b5d431400b81744387a091842f627fc`, garns `3cbdc984f095261cc2890635732a2010ceb1adc8`, via git diff/show  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on closure of P2-3 as specified.

---

## 0. Evidence base

Verified tuples and GWZ pin before and after. Reviewed `Supplement-RemPlan-2.md`, `supplementtypes.gyld.py`, changes since `d6de6b5a`, `selected_extended.rs:240–276`, and `import.rs:3237–3335`. Replayed candidate wheel with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner requires consistent selected references across eleven forms. The importer owns result metadata consistency. The existing projection validator can enforce it locally within authorized native resolver and test scope. No external changes required.

| Prior finding | Closure |
|---|---|
| Code P2-1 | Closed. Original lexical collisions round-trip. |
| Code P2-2 | Closed. Original fabricated input references fail. |
| State P2-2 | Original 75.1 and 87.1 mutations fail. Related omission below. |

## 1. Findings

### [P2-3] Final-filter projection suffix accepts contradictory result metadata

`import.rs:3251–3257,3316–3321` validates the enclosing projection type but ignores the terminal field expression’s type. In repeated-instance 80.1, set only `nodes["n-995fb228743f9027"].result_type` to `{"ref":"n-a67e27e46173a78b"}`. Import and re-export preserve the mutation exactly. The `.id` edge references `app.S.id`, declared Text, while claiming `other.S`.

Reject unsupported independent suffix types in the projection validator. Regression-test both instance directions alongside unchanged typed parent projections.

## 2. Invariant analysis

All eleven positives, negatives, exercised controls, repeated-instance round trips and 28 declaration substitutions behaved correctly.

## 3. Risks and next action

P2-3 is a bounded omission within the existing result-metadata correction, not a third architectural root cause under the review-loop cap. Apply the focused correction and replay. Phase exit remains separate.
