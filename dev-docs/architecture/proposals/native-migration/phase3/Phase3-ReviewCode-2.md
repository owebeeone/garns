# Phase 3 remediation 1 — CODE-AXIS REVIEW

**Review object:** GARNS 3ff2fd3..f4e247951058e9a888b800a49e57bd66d7f42aa6, phase3/result.gyld.py candidate  
**Baseline:** GWZ ba4ee7e2b7d0d91d09cbb39703a029086c1079dc and GARNS candidate verified before and after.  
**Date:** 2026-12-19  
**Axis:** Code, independent, peer-blind, read-only.

**Verdict: NO-GO** — two P2 findings remain. I pre-commit to GO on correction of both variants below.

## 0. Evidence base

Inspected Phase3-RemPlan.md and correction diff. All 14 library tests and six consecutive FIFO runs passed. Replayed original examples and adjacent variants using native snapshot.check(True).

## Problem, requirement provenance, and scope

Owner requires Rust library checking. Library and CompleteVsPassed require correct inheritance, key validity and pending reporting. Both residual failures are local to the corrections. No dependency or scope expansion required.

## 1. Prior-finding closure

| ID | Result |
|---|---|
| P2-1 | Direct transitive chain passes, outsiders rejected in both orders. Alias variant open. |
| P2-2 | `id.bad` and `id,id` rejected, `id` accepted. Generic variant open. |
| P2-3 | Closed. Each run observed eight acknowledged controls and zero normal reads. |

### [P2-1] Protected authorization follows spelling

`reference/members.rs:61–104` walks syntax. `module A {protected type T=Text} alias Base=A module B inherits Base {public type X=T}` fails E_VISIBILITY. Direct A passes. Follow resolved base identity per `frontend/resolver.py:622–637`. Retest both forms and outsiders.

### [P2-2] Dependent key passes as proven

`library.rs:589,623` treats dependency as success. `module M[type T] {record R {id:T} source S of R {key(id)}}` exits strict 0 without obligations. Binding `list[Integer]` reveals E_COLLECTION_KEY. Retain symbolic key obligations, test strict 3 and invalid binding 1.

## 2. Invariant analysis

FIFO acknowledgements prevent the original double count. Concrete nested key regressions pass.

## 3. Risks and next action

Use the remaining bounded remediation round for these two local variants.
