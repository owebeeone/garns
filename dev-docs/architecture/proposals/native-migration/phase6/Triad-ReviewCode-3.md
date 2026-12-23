# Triad — CODE-AXIS RE-REVIEW

**Review object:** GWZ `0b62d8dbcff30ea37827eef341f4722a2a75a27d`, garns `17d65a2f203defb9d2f5aea4ef8d2cec8426114e`, second remediation candidate.
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`.
**Date:** 2026-12-24 AEDT
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — P2-5 remains open.

## 0. Evidence base

Verified tuples and pin twice. Read `git diff 6d217f99 17d65a2f`, `Triad-RemPlan-2.md`, `triadowners.gyld.py`. Ran candidate `clean/bin/python -IB` snapshots and JSON graph reimports.

## Problem, requirement provenance, and scope

Owner requested library and selected parity. Named-provider identity remains a local resolver responsibility. No external changes required.

## 1. Findings

### [P2-5] Qualified identity keys still lose provider equivalence

`analysis/contracts.rs:663–690` resolves named components only for instantiated frames. The declaration-level comparison rejects the identical provider when explicitly qualified.

```garns
module Base {public record R {id:Text} public resource Rows of R {identity(id) supplied} public record K {id:identity[Rows]} public replaceable source S of K {key(id)}}
module Child inherits Base as bb {public override source S of bb.K {key(id)}}
world W {public create Child as c public query read() {from c.S as s show id=s.id}} create W as app build mainBuild {world app}
```

Strict library returns `E_OVERRIDE_CONTRACT`. Selected analysis and graph reimport succeed. Removing `bb.` passes both. Normalize qualified and inherited lookup to the same provider in declaration frames. Test both spellings, `identity[bb.Rows]`, and distinct creations.

## 2. Invariant analysis

| Finding | Replay |
|---|---|
| P2-1–3 | Closed. Type mismatch, both ambiguity orders and header aliases retain expected outcomes. |
| P2-4 | Closed. Unselected invalid override blocks only library checking. |
| P2-5 | Original unqualified case passes. Qualified case remains open. Distinct creations reject. |

## 3. Risks and next action

Resolve the remaining provider comparison discrepancy before acceptance.
