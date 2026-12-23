# Generic resolution — STATE-AXIS REVIEW

**Review object:** GWZ `0d50208744a30c43ff85a767761af836bc2d4d15`, garns `2565b933b30b170e1ac64fd2e7c4e8b72bd79063`, Phase 6 checkpoint
**Baseline:** GWZ `25e44b1617812c320c9dc9fd220f29f9cbbf959f`, garns `ee74add5be0b0bacfebe3c3679a862825a00e683`
**Date:** 2026-12-23
**Axis:** State and fail-closed selection. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — Three P2 findings.

## 0. Evidence base

Verified both HEADs and GWZ pin at start and end. Read `git diff`, all six new suites, GenericScope, GenericResolution and CausalPrinciple. Probed `clean/bin/python -IB` in memory.

## Problem, requirement provenance, and scope

Owner authorized generic selection and admission fixes. Native checks, synthetic tests, Gyld and pin stay within scope. Dependencies and oracle remain reference-only. Local corrections suffice.

## 1. Findings

### [P2-1] Type declarations count as runtime arguments

`scalar/types.rs:119–121`, `reference/probe.rs:137–145` collapse declaration and operand identity. Both check and analysis select the specialization below. Preserve operand kind. Assert primary for `M.R`, specialization for `M.item`.

```garns
module P {public record R {x:Text} requires value item:R public predicate check(x:R)=true}
module F[module M] {}
specialize[module M] module F[M] requires supports(M.check(M.R)) {}
world App {public create F[P] as x} create App as app build mainBuild {world app}
```

### [P2-2] Suffix bypasses selected definition checks

`reference.rs:335–339` validates only the final result. Under CausalPrinciple line 15, preserve hard selected-body failures before consuming suffixes. Require `E_MEMBER` for all three probes below. Only bare `Broken[T]` currently fails.

```garns
module Broken[type T] {public type Item=T.Missing public type Good=Text public predicate check(x:Integer)=true}
module F[type T] {}
specialize[type T] module F[T] requires supports(Broken[T].Good) {}
world App {public create F[Integer] as x} create App as app build mainBuild {world app}
```

Also substitute `Broken[T].check(1)`.

### [P2-3] Declared conformance skips required fields

`library/analysis/rows.rs:268–276` checks only `key`. Strict library validation passes below, yet `compatible.rs:453–464` rejects `Need[M.R]` for `module Need[target S:M.Key] {}`. Check every required field at declaration. Assert `E_CONFORMANCE` with `other`, success without it.

```garns
module M {public signature Key {key:Text;other:Text} public extern resource R conforms Key {identity Text}}
```

## 2. Invariant analysis

Analyze/check/analyze repeated P2-2 consistently. Direct `.Item` retained `E_MEMBER`. No durable writes introduced.

## 3. Risks and next action

Correct and replay these probes before acceptance. Phase 6 remains open.
