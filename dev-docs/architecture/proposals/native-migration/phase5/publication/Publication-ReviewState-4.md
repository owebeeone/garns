# Phase 5 publication — STATE-AXIS REVIEW

**Review object:** GARNS `f2e7604951253271d984185255195c3407085cd6`, `phase5/publication/result.gyld.py` DRAFT  
**Baseline:** GWZ `b5427c487e529d2578ffdd7afe965210c94e58ac`, GARNS above. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-20  
**Axis:** Independent, adversarial, read-only, peer-blind State review.

**Verdict: NO-GO** — one recurring local P2 finding.

## 0. Evidence base

Read Publication-RemPlan-3 and diff since `9b6b861`. Python 3.13 passed ten publication tests, golden matrix and seventeen concept tests. Independently replayed importer mutations and SQL controls.

## Problem, requirement provenance, and scope

Owner-required equivalent checked graphs and Switch structural validation require GARNS import to preserve runtime literal edges. Correction remains local without source evaluation or dependency changes.

## 1. Findings

### [P2-6] Literal erasure remains possible for strings — local

`native/resolver/src/resolved_graph/import.rs:623–635`. In `test_callable_local_edges` replace `length(text)>3` with `text=="xyz"`. Intact Label lowers to `(("label" = E'xyz'))`. Remove the string expression’s `literal`, set `view` to `structural` and `result_type` to null. Import succeeds. Lowering fails `unsupported expression syntax string`. The optional type bypasses the literal check. Require runtime string literal edges independently of optional type outside raw binding heads. Test both mutations and control SQL.

## 2. Invariant analysis

|ID|Closure|
|---|---|
|P2-1|Closed, defaults|
|P2-2|Closed, input owners|
|P2-3|Closed, foreign parameters|
|P2-4|Closed, structural inputs|
|P2-5|Closed, orphan rejected independently|
|P2-6|Integer replay rejected, string variant open|

## 3. Risks and next action

Stop the review loop at the local exception cap. Hold Switch for owner disposition.
