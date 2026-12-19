# Variadic diagnostics — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/result.gyld.py` DRAFT  
**Baseline:** GWZ `d0b598b0ab1cec86d00343f8a69a54eb6a108d14`, GARNS `b3c27ed141bccc94535ef8ae9649fd621371bda9..18c0045a9eba3028a93146e5d2091034f39e904a`. Both heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Caller state and recovery. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| P2-1 | Inheritance | 157/179 | Closed |
| P2-2 | Nested receiver | 226/250 | Closed |
| P2-3 | Formal receiver | 162/187 | Closed |
| P2-4 | Inherited formal | 204/228 | Closed |

Replacement reviewer replayed originals AB/BA live, JSON and library.

## Changed-range analysis

Since `13fe0a3`, inherited formal returns and relative forwarding match dispositions. Nested lexical selection still drops module bindings.

## 0. Evidence base

Read committed diff, Switch, D-23, DepthPolicy, catalogue.rs:427–456, execution.rs:256–306. Eight authorized unittests passed. variadic.py verified 834 selections without replay.

## Problem, requirement provenance, and scope

Owner requires original captured M through bare forwarding. Local Rust projection replaces library reconstruction. Parser and dependencies remain reference-only.

## 1. Findings

### [P2-5] Inherited lexical receiver discards enclosing module formal

`native/engine/src/db/capture.rs:187` retains only immediate captures. Reuse State P2-1 replacing H with `module Base[module Y] {public module I {public alias R=Y.R}} module H[...Ys] inherits Base[F[Ys...]] {}` and both uses with `H[M].I.R`. Both orders and JSON report 80 twice, losing Ys. Library collapses both. Direct `Base[F[M]].I.R` works. Preserve Y’s child binding view on I. Assert 224/248 and Ys/Xs across views.

## 2. Invariant analysis

348/219, exclusive five at 132 and Good reuse passed. Completed hits precede charging. Historical evidence remains intact.

## 3. Risks and next action

Stop this loop and report the remaining projection defect.
