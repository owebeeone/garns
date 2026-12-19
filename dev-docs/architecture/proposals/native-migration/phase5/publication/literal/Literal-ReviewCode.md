# GARNS literal import — CODE-AXIS REVIEW

**Review object:** `phase5/publication/literal/result.gyld.py` DRAFT and candidate diff  
**Baseline:** GWZ `f6abb6cf2e2a22243fbba4519fe9918dbb98f642`, GARNS `c0f3c498878d5074678c2761d8c3e15aa4b8f02a..45adf432ce35710580279e29073a9d7814c6b1d5`. Both HEADs verified before and after.  
**Date:** 2026-12-20  
**Axis:** Code. Independent, adversarial, peer-blind, read-only.

**Verdict: GO** — zero focused findings.

## Prior-finding closure table

| ID | Claimed | Independent replay | Status |
|---|---|---|---|
| Code P2-4 | Fixed | Two-predicate `abc` mutation rejected | Closed |
| State P2-6 | Fixed | `xyz` mutation rejected | Closed |

## Changed-range analysis

Only importer guards, regression tests and Gyld evidence changed. No interface change.

## 0. Evidence base

Read `git show HEAD` in GARNS, Switch, publication verdict, fourth reviews, `import.rs:593–726`, `import/expressions.rs`, `build/publication.rs:316–372`. CPython 3.13 passed 30 publication, golden and concept tests.

## Problem, requirement provenance, and scope

The owner authorized fixing erased runtime literals that reached PostgreSQL. Switch assigns structural checks to Rust import. Existing linked values suffice. Parser, producer, SQL and dependencies remain reference-only.

## 2. Invariant analysis

Deleting `literal` with structural view and null type raised `E_GRAPH_FORMAT`. Live, restored and null-type SQL matched for both reproductions and empty text. Wrong categories and conflicting types failed. Raw binding-head traversal mirrors publication.

## 3. Risks and next action

Separate producer follow-up. An actual tab inside `"a	b"` yielded structural syntax and failed live lowering. `publication.rs:365–370` silently skips failed JSON decoding. Investigate native rejection before publication. This precedes import and does not block focused acceptance. Keep Switch held.
