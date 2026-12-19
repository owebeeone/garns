# Phase 3 correction 2 — CODE-AXIS REVIEW

**Review object:** GARNS e0243e1ffbd0dc339af5003b9383d41c923c9e6d, phase3/result.gyld.py candidate  
**Baseline:** GARNS 0457fdd2a4eaf42442116672c5729eaf3d9dca53, correction from f4e247951058e9a888b800a49e57bd66d7f42aa6. GWZ 9723155703a13380bab5bc85f276ad53b78368f6 and member HEAD verified before and after.  
**Date:** 2026-12-19  
**Axis:** Code, independent, peer-blind, read-only.

**Verdict: NO-GO** — one local P2 remains.

## 0. Evidence base

Read workspace instructions, architecture README, application/outcomes, Library, inventory, Phase 2 verdict, both remediation plans and prior Code reports. Inspected correction diff, CLI, members.rs:18–275, library.rs:506–671 and tests. Corrected p3 extension passed 17 library tests and one FIFO test. Additional in-memory strict probes below.

## Problem, requirement provenance, and scope

Owner requires native whole-library checking and reopen detection. Library requires inheritance and visibility correctness. Selected-root checks omit unused definitions. Local native changes, tests and records fit scope. No dependency or driver changes needed.

## 1. Findings

### [P2-1] Specialized bases lose selected ownership

`native/engine/src/reference/members.rs:18–29,87–88,155–171` reduces applications to primary families before authorization and inherited lookup, unlike selection at 226–246.

`module A[type T] {} specialize module A[Text] {protected type P=Text} module B inherits A[Text] {public type X=A[Text].P}`

Strict checking rejects derived access with E_VISIBILITY at 119. Public P passes explicitly but unqualified `X=P` fails E_NAME. Use scheduled selected ownership for both checks. Retest both forms and outsider denial in both orders.

## 2. Invariant analysis

| Prior ID | Closure |
|---|---|
| P2-1 | Transitive and alias examples pass. Specialization remains open. |
| P2-2 | Closed. Invalid paths, duplicates and list bindings fail. Generic strict exit 3. |
| P2-3 | Closed. Eight acknowledged controls, zero normal connections. |

## 3. Risks and next action

FIFO coverage remains POSIX-specific. Hold advancement and report the unresolved specialization defect at the remediation limit.
