# Phase 3 correction 3 — CODE-AXIS REVIEW

**Review object:** GARNS a9cd06962d0aadafa1cce08393da52475373d7c8, phase3/result.gyld.py candidate  
**Baseline:** GARNS e0243e1ffbd0dc339af5003b9383d41c923c9e6d. GWZ 407bc77ea076e8ea422162f4315393cfda405628 and candidate verified before and after.  
**Date:** 2026-12-19  
**Axis:** Code, independent, peer-blind, read-only.

**Verdict: NO-GO** — one P2 remains.

## 0. Evidence base

Inspected Phase3-RemPlan-3.md and correction diff. Updated p3 extension passed 19 library tests and one FIFO test. Replayed original and bound variants using snapshot.check(True).

## Problem, requirement provenance, and scope

Owner requires Rust whole-library validation. Library requires inheritance, visibility and template checking together. The correction fits native scope. Dependencies and drivers remain reference-only.

## 1. Findings

### [P2-1] Protected derivation discards generic bindings

`native/engine/src/reference/members.rs:81–108` uses `cx.expr(site, db.empty())` even when inherited lookup evaluates the base with concrete bindings.

`module A[type T] {protected type P=Text} specialize module A[Text] {protected type P=Text} module B[type U] inherits A[U] {public type X=P} create B[Text] as b`

Strict checking incorrectly reports E_VISIBILITY at column 138. Removing creation, binding Integer, or making both declarations public passes. Carry the requester’s bound environment through ancestry and preserve cache isolation. Retest Text and Integer with outsiders in both orders.

## 2. Invariant analysis

| Prior ID | Closure |
|---|---|
| P2-1 | Explicit, inherited, aliased and transitive concrete specializations pass. Bound variant open. |
| P2-2 | Closed. Key validation and pending regressions pass. |
| P2-3 | Closed. Eight acknowledged controls and zero normal connections. |

## 3. Risks and next action

The final correction exhausted the review budget. Hold advancement and escalate the remaining binding-sensitive authorization defect.
