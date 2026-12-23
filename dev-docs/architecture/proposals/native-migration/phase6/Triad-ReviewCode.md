# Triad — CODE-AXIS REVIEW

**Review object:** GWZ `770f4251c210ed05afa25cf7cfd4a091b4c8d773`, garns `cf821cf146c07de7be1908e0106f74164ef394ba`, `phase6/triad.gyld.py` candidate.
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`.
**Date:** 2026-12-24 AEDT
**Axis:** Code. Independent, adversarial, read-only. Peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — three P2 findings.

## 0. Evidence base

Verified both tuples and lock pin before and after. Read `git diff`, checkpoint, historical collection and inheritance logic. Ran candidate `clean/bin/python -IB` in-memory snapshots.

## Problem, requirement provenance, and scope

Owner requested 38 native parity repairs including selected-world checks. Rust resolution, graph handling, tests, evidence and pin suffice. No external prerequisites. Python remains reference-only.

## 1. Findings

### [P2-1] Selected overrides skip key types

`build/library.rs:1426,1652` skips bound comparisons and frames. Historical `collections.py:44–49` requires compatible keys.

```garns
module Base {public record R {id:Text} public replaceable source S of R {key(id)}}
module Child inherits Base as bb {public record X {id:Integer} public override source S of X {key(id)}}
world W {public create Child as c public query read() {from c.S as s show id=s.id}}
create W as app build mainBuild {world app}
```

Library rejects. Analysis passes and `checked_graph` succeeds. Retain selected bindings and compare keys. Require rejection on both routes and acceptance with `Text`.

### [P2-2] Override lookup chooses last base

`library.rs:1389`, `analysis/contracts.rs:697` stop at first match. Historical `resolver.py:781–785` rejects distinct inherited candidates.

```garns
module Base {public record R {id:Text} public replaceable source S of R {key(id)}}
module B {public record RR {id:Integer} public replaceable source S of RR {key(id)}}
module Child inherits Base as x, B as y {public record X {id:Integer} public override source S of X {key(id)}} create Child as app
```

Strict checking passes. Reversing bases rejects. Resolve ambiguity by bound origin. Test both orders and shared-origin diamonds.

### [P2-3] Base label captures nested arguments

`engine/src/reference.rs:291–305` exempts only the outer reference.

```garns
module Q {public type T=Text} module B[type T] {} module D inherits B[Q.T] as Q {} create D as d
```

Spurious `E_INSTANCE_CYCLE` disappears with `as part`. Preserve lexical lookup throughout header arguments. Test both labels.

## 2. Invariant analysis

Fractional cuts, empty intervals, disjunctions and private primitive controls behaved correctly.

## 3. Risks and next action

Repair these lookup and comparison paths, then replay both routes.
