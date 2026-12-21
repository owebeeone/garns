# Predicates — CODE-AXIS REVIEW

**Review object:** GWZ `4226f3723bc2d29cc0c8a79346d704fcac6ce824`, GARNS `5aa153a3237b19cee6850d673b5592c57ecf2cda`, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/predicates.gyld.py`  
**Baseline:** GWZ `4df98e6`, GARNS `16d47a0`. Focused revision `f8118ae..5aa153a`, committed blobs via `git show` and `git diff`.  
**Date:** 2026-12-22 AEDT  
**Axis:** Code, call paths and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — all four prior Code findings closed. No new findings.

---

## 0. Evidence base

Verified both HEADs unchanged before and after review. Read `Predicates-RemPlan-2.md` and the production and test diff, including `library.rs` 589–598 and 1203–1217, `analysis/runtime.rs` 91–126 and 160–177, and `tests/test_library_predicates.py` 124–153. Replayed synthetic snapshots using the corrected installed wheel under `clean/bin/python -I -B`.

### Prior finding closure

| ID | Result in both check modes |
|---|---|
| P2-1 | Closed. Open and instantiated type formal `T:Boolean` used as a predicate returned `E_TYPE` column 41. Boolean value formal passed. |
| P2-2 | Closed. `requires Text` returned `E_TYPE` column 35, also in selected analysis. |
| P2-3 | Closed. Integer `requires (N)` returned `E_TYPE` column 49. Direct and doubly grouped forms agreed. Boolean controls passed. |
| P2-4 | Closed. Forwarding `B=list[Integer]` to `P(x:A)` where `A=list[Text]` returned `E_ARGUMENT_KIND` column 91. `A` and direct `list[Text]` passed. |

### Changed-range analysis

Runtime dispatch recognizes grouped formal references. Scheduled variables require policy compatibility. Carrier unwrapping retains applied arguments. The queue follows intermediate type and intent owners without local requirements. Existing binding and publication contracts remain intact.

## Problem, requirement provenance, and scope

The owner requested whole-library predicate checking after IsLong failed. IsLong passes check and analysis. Both corrections stay within the authorized Rust checker, tests and evidence. No dependency changes or broader redesign prerequisites emerged.

## 2. Invariant analysis

Selected worlds agreed with library checks on grouped formals and nested declared carriers. Intermediate `Q[Integer]` applying `R[Integer]` failed at column 39. `Q[Text]` retained the open definition’s strict completeness obligation.

## 3. Risks and next action

File focused acceptance with the lane’s verification evidence. Broader Switch readiness remains separate.
