# Composed — CODE-AXIS REVIEW 2

**Review object:** GARNS d0967e8146d5359d5789d78a5f2f3ff3a567c4a7, GWZ 8ec15e31368a18abc9fbac839760617326738259, `composed.gyld.py` DRAFT.  
**Baseline:** GARNS 09ebbaf, GWZ 13234157, remediation diff from 640c851.  
**Date:** 2026-12-23 AEDT  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings remain.

## 0. Evidence base

Verified both HEADs before and after. Read committed remediation plan, Rust and test diffs, installed `t2` (13 passing). Ran isolated snapshot probes.

## Problem, requirement provenance, and scope

Owner requires independent invalid expressions diagnosed while genuinely unbound checks defer. Both remedies remain within Rust checking and synthetic tests. External dependencies remain reference-only.

## 1. Findings

### [P2-1] Transparent aliases erase known constructors

`runtime/composed.rs` 62–72. Repeated `check()` passes `world W {type L[type A]=list[A] record R[type T] {x:optional[L[T]] derived d=present(x)?x:1}}`. Direct `optional[list[T]]` fails correctly. No T permits this join. Resolve transparent targets before recovering constructors. Regress required and optional aliases.

### [P2-2] Runtime sibling bypasses constant admission

`analysis/calls.rs` 80–102 and `runtime/composed.rs` 317–325. For pure `f(i:Integer,j:Integer):Integer`, field `x:Integer`, derived `f(1/0,x+1)` passes check and analysis in either argument order. `f(1/0,x)` fails. Admit independent constants per argument. Regress both orders and retain `f(1+1,x+1)`.

## 2. Invariant analysis

| Closure | Result |
|---|---|
| Code P2-1 | Direct fixed, alias open |
| Owner admission | Unary fixed, mixed open |

Unknown payload and empty-list controls deferred correctly.

## 3. Risks and next action

Apply bounded local remediation and replay both counterexamples.
