# Ownership — CODE-AXIS REVIEW

**Review object:** GWZ `624aa57f6c5a322743f8d3db0f21d6ea0a8c5476`, garns `b285bfa2ce9a2b99db01876075bdf3343807fa6d`, candidate
**Baseline:** GWZ `da28154f350aac1bcafe031f5b7cf258a46aec09`, garns `d4c0172813c5aaf5507baf98c58f9e6f024b2399`
**Date:** 2026-12-24
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — three P2 findings.

## 0. Evidence base

Verified tuples and pins twice. Read native diff, four ownership suites, Gyld scope/design and `composition.py:215–234`. Probed `b/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner authorized historical ownership parity through native checks, graph handling, tests and evidence. Selected identities require actual owners. Local corrections suffice. Dependencies remain reference-only.

## 1. Findings

Use this prefix and suffix around each reproduction.

```garns
module Data {public record Row {id:Text} public resource Items of Row {identity(id) supplied}}
```

```garns
create Root as root build mainBuild {world root}
```

### [P2-1] Parameter identities escape completion

```garns
world Root {public query q(x:identity[Data.Items]) {select {x.id}}}
```

`analysis/calls.rs:183–209`, `completion.rs:62–64`. Strict check and analyze succeed. Graph fails `E_GRAPH_UNSUPPORTED` for missing selected relation. Collect parameter types during completion. Require `E_OWNER_REQUIRED` in both modes and successful graph with `create Data as d` and `d.Items`.

### [P2-2] Library completion misses inherited members

```garns
module B {public type K=identity[Data.Items]}
world Root inherits B {}
```

`library.rs:1517–1577`, `completion.rs:77–82`. Strict check passes while analyze reports `E_OWNER_REQUIRED`. Visit inherited members under the derived instance. Test both modes against uncreated and inherited local owners.

### [P2-3] Concrete role constraints remain pending

```garns
module D {public record S {id:Text;owner:identity[R]} public resource R of S {identity(id) supplied}}
create D as a
module Need[role O:resource.IdentityRole] {}
world Root {public create Need[a.R.owner] as n}
```

`reference/members.rs:362–366`, `library.rs:1672–1676`. Both modes exit 3 on a proven header. Discharge the constructor obligation while retaining actual admission. Require no pending header and `E_CONSTRAINT` for `a.R.id`.

## 2. Invariant analysis

Distinct role owners, shared diamonds and competing providers behaved correctly.

## 3. Risks and next action

Repair and replay both routes before acceptance.
