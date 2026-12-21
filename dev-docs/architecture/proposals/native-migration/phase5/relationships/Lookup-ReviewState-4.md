# Lookup — STATE-AXIS REVIEW 4

**Review object:** GARNS 215a79ff55ab38b7d39ed0aa656e996d3769512b, `phase5/relationships/lookup.gyld.py` draft  
**Baseline:** GARNS 9bbce3d64776d15a3cd5766da51953dc30271072, GWZ 76737143efae13e92c28bae83f158d1f2f3c3196. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Selection and restoration. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — no open findings.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| State P2-1 | Explicit projection | Stripped field and inverse rejected | Closed |
| Code P2-1 | Continue without row | Both spellings passed | Closed |
| State P2-2 | Preserve aliases | Aliases restored, stripped xyz rejected | Closed |
| Code P2-2 | Remove inference | Both collisions rejected | Closed |
| State P2-3 | Traverse unnamed shared clauses | Original single and competing provider cases independently replayed | Closed |

## Changed-range analysis

`git diff 9bbce3d..HEAD` contains the local provider correction, its regression and review records. No wire or architectural change.

## 0. Evidence base

Read Lookup-RemPlan-3.md, navigation.rs 48–215 and test_inverse_lookup.py 162–180. All 91 assigned tests passed against the rebuilt extension.

## Problem, requirement provenance, and scope

The owner requires exact visible matches. Missing unnamed shared selections silently chose a competing provider. Rust traversal now uses the existing scheduler and preserves creation identity. This fits the authorized scope without external prerequisites.

## 2. Invariant analysis

Original, derived and combined named/unnamed providers each yielded exactly `p.Children` live and restored. Re-exporting p preserved that dependency. Adding second produced E_INVERSE_AMBIGUOUS identifying both sites in check and analyze, no dependency and failed resolution. External private, protected and default controls passed.

## 3. Risks and next action

Accept focused lookup only. External enumeration ordering remains separately blocked. Historical Python recursed on inherited protected access, limiting comparison there.
