# Generic — CODE-AXIS REVIEW

**Review object:** GWZ `0d50208744a30c43ff85a767761af836bc2d4d15`, garns `2565b933b30b170e1ac64fd2e7c4e8b72bd79063`, candidate
**Baseline:** GWZ `25e44b1617812c320c9dc9fd220f29f9cbbf959f`, garns `ee74add5be0b0bacfebe3c3679a862825a00e683`
**Date:** 2026-12-23
**Axis:** Code. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings.

## 0. Evidence base

Verified both tuples and lock pin before and after. Read `git diff`, `git show`, all six generic tests and controlling Gyld subjects. Probed candidate wheel in memory with `clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner authorized native generic parity fixes, synthetic tests, evidence and pin. `generic.gyld.py` and `GenericResolution` identify callable and structural admission discrepancies. Local corrections suffice. Python remains reference-only. No scope expansion.

## 1. Findings

### [P2-1] Probe equality loses argument category and compatibility

`engine/src/reference/probe.rs:137–145` compares scalar descriptions. `scalar/types.rs:119–121` conflates record declarations with record values, contrary to `concepts.py:68–74`. Both check and analyze select the specialization below.

```garns
module P {public record R {x:Text} requires value v:R public predicate check(x:R)=true}
module F[module M] {}
specialize[module M] module F[M] requires supports(M.check(M.R)) {}
world App {public create F[P] as x} create App as app build mainBuild {world app}
```

Preserve value category and use callable compatibility (`semantics.py:639–645`). Test fallback for `M.R`, success for `M.v`, including `x:Shape` with `public signature Shape {x:Text}` where `M.v` currently falls back.

### [P2-2] Declared conformance ignores missing fields

`resolver/src/resolved_graph/build/library/analysis/rows.rs:268–276` checks only `key`. Strict check exits zero.

```garns
module M {public signature Key {key:Text;other:Text} public extern resource R conforms Key {identity Text}}
```

Passing `M.R` to `target S:M.Key` fails `E_CONSTRAINT`. Enforce every public requirement per `semantics.py:919–924`. Test `E_CONFORMANCE` above and success without `other`.

## 2. Invariant analysis

Reversed ordering, projected formal, false guard and runtime constant controls held.

## 3. Risks and next action

Warm instance counts inspected through tests only. Correct both admission paths and replay both modes.
