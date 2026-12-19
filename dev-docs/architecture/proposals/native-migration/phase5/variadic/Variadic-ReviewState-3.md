# Variadic diagnostics — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/result.gyld.py` DRAFT  
**Baseline:** GWZ `862c8d718e7091e1ec4b8fbebe29936f30ed39b4`, GARNS `b3c27ed141bccc94535ef8ae9649fd621371bda9..13fe0a3b1ebe7ec1e2d914ecf709c4c9c917b5b1`. Both heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Caller state and recovery. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| P2-1 | Inherited projection | Replayed 157/179 | Closed |
| P2-2 | Nested receiver | Replayed 226/250 | Closed |
| P2-3 | Formal receiver | Replayed 162/187 | Closed |

Replacement reviewer verified AB/BA live, JSON and library.

## Changed-range analysis

Since `fe3bd6f`, child projection and relative paths match dispositions. Their composition remains incomplete.

## 0. Evidence base

Read committed diff, Switch, D-23, DepthPolicy, catalogue.rs:427–456, execution.rs:256–306. Eight unittests passed. `variadic.py` verified 834 selections without replay.

## Problem, requirement provenance, and scope

Owner requires original M through bare forwarding. Local Rust projection suffices. Parser and dependencies remain reference-only.

## 1. Findings

### [P2-4] Inherited module formal drops nested origins

`native/engine/src/db/capture.rs:136–155` skips successful projection when captures exist only inside formal children. Reuse State P2-1 source replacing H with `module Base[module Y] {public alias R=Y} module H[...Ys] inherits Base[F[Ys...]] {}` and both uses with `H[M].R.R`. Both orders and JSON report 80 twice, losing Ys. Library collapses both. Preserve nested binding views through inherited formal returns. Assert 204/228 and Ys/Xs hops across views.

## 2. Invariant analysis

Direct 348/219, exclusive five at 132 and Good reuse passed. Completed hits precede charging. Historical rows remain intact.

## 3. Risks and next action

Hold acceptance and return the remaining composition defect to the lane owner.
