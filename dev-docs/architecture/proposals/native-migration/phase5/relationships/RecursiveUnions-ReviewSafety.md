# RecursiveUnions — SAFETY-AXIS REVIEW

**Review object:** DRAFT garns/dev-docs/architecture/proposals/native-migration/phase5/relationships/recursiveunions.gyld.py at GWZ b29d0459ab79a297992a4313b739324c48605c0b, GARNS f034a6c65b40a387c704bdf3a921b57a11f4eea2  
**Baseline:** GWZ a75cecf, GARNS f1c3ebb via `git show` and `git diff`  
**Date:** 2026-12-22  
**Axis:** Safety. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — no blocking findings. One P3.

## 0. Evidence base

Verified both HEADs unchanged before and after inspection. Read workspace instructions, architecture index, draft lines 1–37, conditionsverdict UnionProbe, Rule 5, alias and depth rulings, 554569b templates.py lines 39–54 and 378–406, synthetic bodies, historical and native outputs and count.py. No builds.

## Problem, requirement provenance, and scope

Owner requests parity-first design review. Routing alone rejects historically accepted collection recursion and can obscure missing names. Classification addresses this within architecture scope. No dependency changes, implementation or phase exit authorized.

## 1. Findings

### [P3-1] Generic convergence lacks a parity example

Lines 7, 20–21, 27–29. For `type J[type T] = J[Text]`, historical declaration checking stops because Text differs from formal T. Proposed expansion reaches a repeated concrete instance. Readers could mistake rejection for established Python behavior. Add this control and distinguish historical declaration acceptance from selected behavior before promotion. Compare unused and selected `J[Text]` in both engines.

## 2. Invariant analysis

Removing guarded edges at every vertex exposes nested bare cycles. Growing bindings retain depth limits. Optional-only recursion stays unresolved. Failed dependencies prevent publication.

## 3. Risks and next action

Seek owner disposition on unguarded union rejection before enforcement.
