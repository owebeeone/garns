# EmptyShape — CODE-AXIS REVIEW

**Review object:** GWZ `59da9a85631c4e7ab2d44905ccd8c9576f309480`, garns `ade5225973a54619daa07aec7001915d61556a3b`, candidate
**Baseline:** GWZ `05bd173d5450ff47bf9ef78949c2373a1ae02022`, garns `9d96053838d91ba509bff65c941ab383c5829580`
**Date:** 2026-12-24
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on verified correction of P2-1.

## 0. Evidence base

Verified tuples and lock pin before and after. Read `emptyshape.gyld.py`, full native diff and both tests. Probed `a/clean/bin/python -IB` in memory.

## Problem, requirement provenance, and scope

Owner approved record-only matching and case 51.1. Native resolution, graph validation and tests stay within scope. Reference dependencies remain unchanged. The remaining failure needs a local operand correction.

## 1. Findings

### [P2-1] Callable probes erase value declarations before record admission

`engine/src/scalar/types.rs:15–20,45–65` unwraps `W` before `reference/probe.rs:144–159` passes it to `compatible.rs:361–380`, bypassing the record-only check.

```garns
module P {public record R {x:Text} public value W=R requires value v:W public predicate check(x:{})=true}
module F[module M] {}
specialize[module M] module F[M] requires supports(M.check(M.v)) {}
world App {public create F[P] as x} create App as app build mainBuild {world app}
```

Check and analyze select line 3. Direct `Need[type T:{}]` rejects `P.W` with `E_CONSTRAINT`, as `empty_structural.rs` requires. Preserve the declared operand type for structural admission. Test fallback for `value W=R`, selection for `type W=R`, including function results.

## 2. Invariant analysis

Grouped literals, deferred substitutions and exact patterns held. Graph round-trip was identical. Applied and owned counterfeit shapes failed import.

## 3. Risks and next action

Correct probe admission and replay both modes before acceptance.
