# Ownership — STATE-AXIS REVIEW

**Review object:** GWZ `624aa57f6c5a322743f8d3db0f21d6ea0a8c5476`, garns `b285bfa2ce9a2b99db01876075bdf3343807fa6d`, candidate
**Baseline:** GWZ `da28154f350aac1bcafe031f5b7cf258a46aec09`, garns `d4c0172813c5aaf5507baf98c58f9e6f024b2399`
**Date:** 2026-12-24
**Axis:** State. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — Four P2 findings.

## 0. Evidence base

Verified tuples and pin twice. Read native diff, four ownership suites, Ownership design and scope. Probed `b/clean/bin/python -IB` in memory.

## Problem, requirement provenance, and scope

Owner authorized native ownership parity. Local corrections suffice. Dependencies remain reference-only.

## 1. Findings

P2-1 and P2-2 share this prefix and suffix.

```garns
module Data {public record Row {id:Text} public resource Items of Row {identity(id) supplied}}
```

```garns
create W as root build mainBuild {world root}
```

### [P2-1] Parameter ownership omitted

`analysis/runtime.rs:475–483`, `completion.rs:62` skip parameter ownership. Both modes pass and graph reports complete. Observe parameter types during completion. Require `E_OWNER_REQUIRED`, success with created `d.Items`.

```garns
world W {public predicate check(x:identity[Data.Items])=true}
```

### [P2-2] Library misses inherited owner obligations

`library.rs:1540–1569` records base symbols without visiting inherited declarations under the selected receiver. Strict check passes, analysis diagnoses `E_OWNER_REQUIRED`. Bind inherited visits and require agreement, including created-owner success.

```garns
module U {public type K=identity[Data.Items]} world W inherits U {}
```

### [P2-3] File alias erases world dependency

`reference.rs:133–138,400–411` checks alias scope after losing consumer context. Strict check passes. Preserve dependency through projection. Require `E_WORLD_DEPENDENCY` as for direct `root.Id`.

```garns
world W {public type Id=Text} create W as root
alias root.Id as Forward module D {public type K=Forward} create D as d
```

### [P2-4] Transparent type hides nonscalar key

`analysis/rows.rs:262–269` admits wrapper category. Strict check passes. Inspect transparent targets. Require `E_TYPE` as for direct `Row`, retaining `Text` success.

```garns
module M {public record Row {x:Text} public type A=Row public extern resource R {identity A}}
```

## 2. Invariant analysis

Shared-origin ambiguity and private access controls held.

## 3. Risks and next action

Repair and replay both modes before acceptance.
