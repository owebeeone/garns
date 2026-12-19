# Variadic — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/variadic/result.gyld.py` DRAFT and committed changes  
**Baseline:** GWZ `52dbf9e53be0aa956df65adbdce31d7033b32957`, GARNS `b3c27ed141bccc94535ef8ae9649fd621371bda9..a00e25fe6801bf2f6dded508f418889d401420c1`. Both HEADs verified before and after.  
**Date:** 2026-12-20  
**Axis:** Caller provenance, caching and recovery. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read committed diff, Switch, D-23, DepthPolicy, `catalogue.rs:427–453`, `execution.rs:256–305`. Five authorized unittests passed. `variadic.py` verified 834 selections without replay. Probed live graphs and JSON round-trips.

## Problem, requirement provenance, and scope

Owner requires original argument provenance through forwarding. D-23 and draft Projection cover bare spreads. Replacing library syntax reconstruction with scheduler projection addresses historical 219 versus 348. Rust diagnostics, tests and evidence are authorized. No dependency or infrastructure prerequisite.

## 1. Findings

### [P2-1] Inherited lookup loses captured binding

`native/engine/src/reference/members.rs:204–205,264` reduces the base Fact to its term and returns the cached member without projecting through that Fact. `db/capture.rs:124` cannot find Xs.

```
module M[...Xs] {} module Take[module X] {} module F[...Xs]{public alias R=Take[Xs...]} module H[...Ys] inherits F[Ys...] {} module Test { public alias A=H[M].R public alias B=H[M].R }
```

Both orders report column 80 for both callers, omitting Ys. Preserve base capture bindings and project inherited failures. Assert distinct primaries 157/179, corresponding owners and both forwarding hops in either order, live and reimported.

## 2. Invariant analysis

Direct, nested alias and fixed-prefix probes preserved callers. Cold AliasBody charges reach exclusive five at G. Completed hits precede charging. Historical captures remain intact.

## 3. Risks and next action

Correct inherited projection and rerun the focused gate.
