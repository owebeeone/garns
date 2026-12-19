# GARNS literal import — STATE-AXIS REVIEW

**Review object:** `phase5/publication/literal/result.gyld.py` DRAFT and importer/test diff  
**Baseline:** GWZ `f6abb6cf2e2a22243fbba4519fe9918dbb98f642`, GARNS `c0f3c498878d5074678c2761d8c3e15aa4b8f02a..45adf432ce35710580279e29073a9d7814c6b1d5`. Both HEADs unchanged before and after.  
**Date:** 2026-12-20  
**Axis:** State. Independent, adversarial, peer-blind, read-only.

**Verdict: GO** — zero findings.

## Prior-finding closure table

| ID | Claimed | Verified on candidate | Status |
|---|---|---|---|
| State P2-6 | Closed | `xyz` erased, structural, null type rejected | Closed |
| Code P2-4 | Closed | `abc` equivalent rejected | Closed |

## Changed-range analysis

`git diff` confirmed only importer, regression tests and Gyld evidence changed. No architectural changes.

## 0. Evidence base

Read Switch, publication verdict and fourth reviews, `import.rs:590–729`, `import/expressions.rs`, `build/publication.rs:316–376`, `test_graph_publication.py:225–277`. Python 3.13 passed 30 publication, golden and concept tests.

## Problem, requirement provenance, and scope

Owner required rejecting erased runtime strings before consumer failure. Switch assigns structural validation to Rust import. Local checks suffice without parser, SQL, dependency or source evaluation changes.

## 2. Invariant analysis

Independent probes rejected erased, redirected and null payloads with `E_GRAPH_FORMAT`. Intact live and imported SQL matched for both reproductions, empty text and a surrogate pair. Repeated valid imports succeeded after failures. Raw binding-head traversal matches producer behavior. No durable writes or recovery transitions changed.

## 3. Risks and next action

Source truth remains outside structural validation. Record focused closure only. Keep Switch and Phase 6 held.
