# Phase 4 selected analysis — CODE-AXIS REVIEW

**Review object:** GARNS c1e0141439a60b28a740ef423aa5fc3c3be1f781, `dev-docs/architecture/proposals/native-migration/phase4/result.gyld.py`, draft  
**Baseline:** GARNS 7675a97ea41704a8f9c37ad9f7dad33ac6d800c9, GWZ f75e1f385e16e0f087f2b9d8852c3f6be4fbe1e5. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-19  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — no open findings on the focused correction.

## 0. Evidence base

Read `Phase4-RemPlan-3.md` and `git diff 7675a97 HEAD -- native tests`. Rebuilt extension passed all 18 selected and 21 library tests. Independently exercised external view chains and identity removals with repeated depth changes on loaded snapshots.

## Problem, requirement provenance, and scope

The prior correction reset relation traversal depth, bypassing the existing selected closure guard exposed through `Selected.session`. Passing the current depth through the Rust walk restores that contract. The changes stay within authorized Phase 4 internals and tests. No public interface, dependency or infrastructure changes required.

## 2. Invariant analysis

| Prior finding | Closure |
|---|---|
| Code round 3 P2-1 | Closed. Both owner and relation scheduling now increment current depth. Reads, removals, view inputs, declared dependencies, relationships and component calls propagate depth. |

The 18-relation chain failed with `E_CREATION_LIMIT` and blocked coverage at depths 3, 5, 10, 20 and 21. Depths 22 and 128 produced complete coverage and all 18 inventory entries. Returning to 3 reproduced failure. External identity removal retained one accessed relation at depth 5 and above.

## 3. Risks and next action

No local or architectural blocker remains on this correction. Record the focused verdict alongside full regression evidence. Phase 5 remains outside this review.
