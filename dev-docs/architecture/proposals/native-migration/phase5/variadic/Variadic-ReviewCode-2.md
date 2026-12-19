# Variadic diagnostics — CODE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/result.gyld.py` DRAFT  
**Baseline:** GWZ `eee91859d35c1507722114cfb594ae3448ada2c4`, GARNS `b3c27ed141bccc94535ef8ae9649fd621371bda9..fe3bd6f3c4551e898b03cacf16ea906055056cae`. Both heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Interfaces and call paths. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

|ID|Disposition claimed|Verified on corrected tree|Status|
|---|---|---|---|
|P2-1|Project inheritance|Replacement reviewer replayed DE/ED and library, 156/178 with both hops|Original closed|
|P2-2|Check signature|Replayed required, empty and Text applications. Correct advice, E_ARITY, success|Closed|

## Changed-range analysis

Since `a00e25f`, inherited projection, empty eligibility, shape guard, tests and evidence match dispositions. New local defect below.

## 0. Evidence base

Read committed diff, prior reports, RemPlan, Switch, D-23, DepthPolicy, `catalogue.rs:427–456`, `execution.rs:256–305`. Seven authorized unittests passed. `variadic.py` verified 834 selections without replay.

## Problem, requirement provenance, and scope

Owner requires original argument through bare forwarding. Scheduler projection corrects historical bracket attribution. Local Rust diagnostics and tests suffice. Parser and dependencies remain reference-only.

## 1. Findings

### [P2-3] Inherited projection stops before nested bindings

`native/engine/src/db/capture.rs:131–142` checks immediate captures only. Reproduce with

```
module M[...As] {} module Take[module X] {} module F[...Xs]{public alias R=Take[Xs...]} module Box[module Z]{public alias Q=Z} module Base[...Ys]{public alias R=Box[F[Ys...]]} module A[...Ts] inherits Base[Ts...] {} module Test {public alias D=A[M].R.Q.R public alias E=A[M].R.Q.R}
```

DE/ED live, reimport and library collapse both errors to 80, losing Ts. Direct Base works. Project nested captures preserving dependencies. Assert 247/273 and Ts/Ys/Xs in both orders.

## 2. Invariant analysis

348, ordered notes including 219, depth-five 132 and Good reuse passed.

## 3. Risks and next action

Correct nested projection and re-review.
