# Composed — CODE-AXIS REVIEW 3

**Review object:** GARNS cfebe70c467a495f7ad412d57302dacdb863e7be, GWZ 0e940b6433a4baf3bffc0d67ed42343af1d421b5, `composed.gyld.py` DRAFT.  
**Baseline:** GARNS 09ebbaf, GWZ 13234157, committed remediation diff from d0967e8.  
**Date:** 2026-12-23 AEDT  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2 remains.

## 0. Evidence base

Verified both HEADs before and after. Read `Composed-RemPlan-2.md`, Rust and test diffs, installed `t3` (14 passing). Replayed isolated snapshots and graph imports.

## Problem, requirement provenance, and scope

Owner requires independent invalid expressions diagnosed despite open bindings. Rust checker and tests suffice. Dependencies remain reference-only.

## 1. Findings

### [P2-1] Alias cycle guard conflates distinct applications

`runtime/composed.rs` 109–110 keys recursion by symbol. Repeated `check()` passes `world W {type I[type A]=A record R[type T] {x:optional[I[I[list[T]]]] derived d=present(x)?x:1}}`. The second identity application stops expansion. No T permits this join. Distinguish finite nested applications while retaining recursion protection. Regress required and optional forms, keeping `I[I[T]]` pending.

## 2. Invariant analysis

| Closure | Result |
|---|---|
| P2-1 direct and L aliases | `E_TYPE` restored, repeated identity open |
| P2-2 constant admission | Closed. Unary and both mixed orders reject division by zero |

Valid arithmetic round-tripped. Empty-list fallback deferred.

## 3. Risks and next action

Stop at the remediation cap and escalate the remaining local defect.
