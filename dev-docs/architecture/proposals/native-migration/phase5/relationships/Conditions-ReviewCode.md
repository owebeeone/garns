# Conditions — CODE-AXIS REVIEW

**Review object:** GARNS `959d2c8a87465a5739063659656eddfad1def343`, GWZ `46de70a4d7e5fe81e1e6c0c5ecb528f4f6f08b9a`, DRAFT `phase5/relationships/conditions.gyld.py`  
**Baseline:** GARNS `d482cf6`, GWZ `641f9f4`, committed diffs  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — One local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after. Read workspace instructions, committed architecture index, Conditions and ScalarDefaults verdict, `rows.rs` 60–104, `runtime.rs` 95–722, grammar 194–232 and condition and record tests. Probed installed release using isolated Python snapshots.

## Problem, requirement provenance, and scope

The owner requested shared compiler parity. Rejected record blocks, membership and optional guards justify localized native checking, tests and records. Parser, dependencies and SQL remain reference-only. No infrastructure prerequisite or phase waiver.

## 1. Findings

### [P2-1] Transparent grouping loses record null guards

`runtime.rs` 253–263, 287–299, 656–668. Record narrowing runs only at the condition root. Recursive narrowing excludes records. In `Conditions.verify` use `record R {x:optional Integer rule {(x==null or x>0)}}`. Both modes emit `E_COLLECTION_TYPE`. Removing the outer parentheses succeeds. An equivalently grouped predicate succeeds and round-trips. Grouping the whole simple guard preserves its right operand and requires no broader flow inference. Unwrap transparent singleton groups before record guard recognition or handle narrowing recursively. Test grouped and doubly grouped cases, wrong-field rejection and sibling isolation.

## 2. Invariant analysis

Generic guarded membership retained strict obligations, accepted Integer and rejected Text bindings. Predicate and intent graphs round-tripped. Mixed concrete elements failed library checking.

## 3. Risks and next action

Correct grouping and replay. Selected record-rule publication remains separately deferred.
