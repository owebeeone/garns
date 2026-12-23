# Gaps — CODE-AXIS REVIEW 2

**Review object:** Candidate p, GWZ `a5fdff4351632aa17c6cbe3174a12117c6363754`, garns `4f66fc41aff72b4242d8e65feb9cba9858a774bf`  
**Baseline:** GWZ `d4e1f99c2927e924cef73ea6a9c595111f128992`, garns `51eba30e2dc100744ac4eaf0992ad33462031161`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 regressions remain.

---

## 0. Evidence base

Verified immutable tuples and pin twice. Read `git diff`, phase6 Gyld records, prior findings, `Gaps-RemPlan-1.md`, `source_bindings.rs`, `test_inverse_lookup.py`, and import paths. Replayed candidate `clean/bin/python -IB` probes. Candidate unit and installed logs each show three errors.

## Problem, requirement provenance, and scope

Owner-requested qualified selection protection must preserve valid graph round trips and inherited uses under `gaps.gyld.py`. Native resolver, tests, Gyld and pin remain authorized. No dependency or external implementation change is justified.

## Prior-finding closure

| Finding | Replay |
|---|---|
| P2-1 | Detached source and ordinary view now round-trip. Original contextual variant reaches separate provider limitation below. |
| P2-2 | Fixed identity round-trips. Missing, scalar and sibling applied bases reject. Closed. |

## 1. Findings

### [P2-3] Unbound lookup loses import qualifiers

`import.rs:1344–1348,2893–2941` rejects valid imported selections. Both checks succeed, then reimport reports `redirected qualified query selection`.

```text
f.garns: module M {public record R {id:Text} public source S of R {key(id)}} export create M as m
a: import "f.garns" as F world W {query read(){select {F.m.S}}} create W as w build mainBuild {world w}
```

Preserve imported lexical provenance. Round-trip this example and `test_inverse_lookup.py:155–210`, retaining redirect rejection.

### [P2-4] Unbound recheck discards selected shared provider

`import.rs:1344–1348,1388–1394` rechecks already-bound existential paths without owner evidence. Reproduced both visibility orders in `source_bindings.rs::opposite_visibility_selects_opposite_providers_and_rejects_each_swap`. Replacing the existential selection with `select {a.Links}` also fails. Retain checked provider evidence for both forms. Rerun all six previously failing source-binding tests and sibling swaps.

## 2. Invariant analysis

Inverse projection round-tripped. Keyless and record arguments rejected.

## 3. Risks and next action

Detached contextual `Caller` remains absent from detached inventory (`import.rs:2686–2692`, `evidence.rs:120–124`), causing `wrong evidence provider`. Track separately as pre-existing provider coverage. Repair both qualified lookup regressions and replay.
