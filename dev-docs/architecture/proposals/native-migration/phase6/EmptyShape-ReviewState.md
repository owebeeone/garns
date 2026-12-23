# EmptyShape — STATE-AXIS REVIEW

**Review object:** GWZ `59da9a85631c4e7ab2d44905ccd8c9576f309480`, garns `ade5225973a54619daa07aec7001915d61556a3b`, Phase 6 candidate
**Baseline:** GWZ `05bd173d5450ff47bf9ef78949c2373a1ae02022`, garns `9d96053838d91ba509bff65c941ab383c5829580`
**Date:** 2026-12-24
**Axis:** State and fail-closed selection. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — One P2 finding.

## 0. Evidence base

Verified both tuples and GWZ pin before and after. Read `git diff`, `emptyshape.gyld.py`, both new suites and compatibility paths. Probed the candidate wheel in memory with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner authorized record-only structural matching for case 51.1. Native checks, graph validation, tests and evidence stay within scope. No dependency changes required.

## 1. Findings

### [P2-1] Callable probes erase the value-type boundary

`engine/src/scalar/types.rs:15–20,45–65,119` unwraps `value V=R` before `reference/probe.rs:144–160` invokes compatibility. This bypasses `compatible.rs:123–135`, contrary to the record-only constraint and `empty_structural.rs` rejection of `D.W`.

```garns
module P {public record R {x:Text} public value V=R requires value v:V public predicate check(x:{})=true}
module F[module M] {}
specialize[module M] module F[M] requires supports(M.check(M.v)) {}
world W {public create F[P] as x} create W as w build mainBuild {world w}
```

Both check and analysis select line 3. Preserve declared operand identity through structural admission. Assert primary for `v:V` and a function returning `V`, specialization for `v:R` and `type V=R`.

## 2. Invariant analysis

Exact patterns distinguished authored records. Substituted scalar constraints failed. Graph import rejected forged scalar and recursive bases.

## 3. Risks and next action

Correct callable admission and replay both modes. Phase 6 remains open.
