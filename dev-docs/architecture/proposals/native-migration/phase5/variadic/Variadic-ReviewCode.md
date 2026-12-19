# Variadic diagnostics — CODE-AXIS REVIEW

**Review object:** GARNS a00e25fe6801bf2f6dded508f418889d401420c1, phase5/variadic/result.gyld.py DRAFT  
**Baseline:** GWZ 52dbf9e53be0aa956df65adbdce31d7033b32957, GARNS b3c27ed141bccc94535ef8ae9649fd621371bda9. Both heads verified twice.  
**Date:** 2026-12-20  
**Axis:** Interfaces and call paths. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings.

## 0. Evidence base

Read committed diff, Switch, D-23, DepthPolicy, catalogue.rs:427–456, execution.rs:272–306. Five permitted unittests passed. variadic.py verified 834 cases without replay. Probed prebuilt extension in memory.

## Problem, requirement provenance, and scope

Owner requires original argument provenance through bare forwarding and adjudication of 884/886/887. Scheduler projection addresses the library heuristic’s limitations. Local diagnostic corrections suffice. Parser, dependencies and semantics remain reference-only.

## 1. Findings

### [P2-1] Inherited forwarding loses caller

`reference/members.rs:204–206,264` discards base Fact before reading inherited member. Probe both DE/ED and library check with

```text
module M[...As] {} module Take[module X] {} module F[...Xs]{public alias R=Take[Xs...]} module A[...Ys] inherits F[Ys...] {} module Test {public alias D=A[M].R public alias E=A[M].R}
```

One error at 80 replaces distinct originals 156/178 and omits Ys. Preserve base bindings through inherited diagnostic projection. Assert both originals and forwarding hops in both orders.

### [P2-2] Invalid repair suggestion

`db/capture.rs:184` unconditionally recommends empty application. Replace M’s pack above with `type T` and use `F[M].R`. Suggested `F[M[]].R` produces E_ARITY. `F[M[Text]].R` succeeds. Condition advice on required formals and test both signatures.

## 2. Invariant analysis

Direct 348, ordered notes including 219, reverse order, graph round-trip and depth-five 132 with Good reuse passed.

## 3. Risks and next action

Correct both diagnostic paths and rerun focused review.
