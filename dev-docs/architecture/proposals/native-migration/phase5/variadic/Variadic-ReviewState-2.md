# Variadic — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/result.gyld.py` DRAFT  
**Baseline:** GWZ `eee91859d35c1507722114cfb594ae3448ada2c4`, GARNS `b3c27ed141bccc94535ef8ae9649fd621371bda9..fe3bd6f3c4551e898b03cacf16ea906055056cae`. Both heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Caller state and recovery. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| P2-1 | Inherited projection | Original AB/BA live, imported and library returned 157/179, Ys/Xs hops | Closed |

## Changed-range analysis

Inherited projection, signature advice and opaque-fault guard match remediation. Two adjacent omissions remain.

## 0. Evidence base

Read committed diff, Switch, D-23, DepthPolicy, catalogue.rs:427–456, execution.rs:256–306. Seven unittests passed. variadic.py verified 834 selections without replay.

## Problem, requirement provenance, and scope

Owner requires original captured M through bare forwarding. Local Rust diagnostic projection suffices. No parser or dependency prerequisite.

## 1. Findings

Reuse prior State reproduction’s M, Take, F and Test. Replace H and both caller expressions as follows.

### [P2-2] Inherited nested receiver loses enclosing pack

`db/capture.rs:126–142` projects only existing captures. `module Base[...Zs] {public module I {public alias R=Take[Zs...]}} module H[...Ys] inherits Base[Ys...] {}` with `H[M].I.R` reports 145 twice, losing Ys. Retain enclosing capture bindings on I.

### [P2-3] Formal receiver loses nested capture

`projection.rs:526–554`, `db/capture.rs:153–164` cannot follow Y’s nested Xs. `module H[module Y] {public alias R=Y.R}` with `H[F[M]].R` reports 80 twice. Project through Y’s binding path.

## 2. Invariant analysis

Both orders and JSON imports reproduced both failures. Library collapsed each pair. Assert distinct M primaries and owners across all views. Direct 348/219 and exclusive five at 132 with Good reuse passed.

## 3. Risks and next action

Correct both projection paths and repeat focused review.
