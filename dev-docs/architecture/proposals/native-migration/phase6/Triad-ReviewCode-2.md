# Triad — CODE-AXIS RE-REVIEW

**Review object:** GWZ `60b3af46f6c4f63e8e245cbab76e36fb5c3343d6`, garns `6d217f9949901824f87e3569c39d3bc482a5b775`, remediation candidate.
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`.
**Date:** 2026-12-24 AEDT
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings.

## 0. Evidence base

Verified both tuples and pin before and after. Read `git diff cf821cf1 6d217f99`, `Triad-RemPlan.md`, `triadrepair.gyld.py`. Ran candidate `clean/bin/python -IB` snapshots.

## Problem, requirement provenance, and scope

Owner requested selected and library parity. Explicit fixture names preserve historical storage requirements. Local resolver corrections suffice. No dependency or Python compiler changes needed.

## 1. Findings

### [P2-4] Unselected overrides spuriously require bindings

`library.rs:1380–1388`, `analysis/contracts.rs:683–735` collect all overrides but only selected frames.

```garns
module Base {public record R {id:Text} public replaceable source S of R {key(id)}}
module Child inherits Base as bb {public override source S of R {key(id)}}
world W {} create W as app build mainBuild {world app}
```

Selected lookup lacks a visited parent. Restrict selected override checks to visited owners. Test the equivalent explicit `X {id:Text}` replacement from P2-1, which passes library checking but blocks graph publication with `E_OVERRIDE_MISSING`.

### [P2-5] Named-base identity keys lose owner equivalence

`library.rs:1640–1647`, `analysis/contracts.rs:761–778` compare inherited keys under the derived instance.

```garns
module Base {public record R {id:Text} public resource Rows of R {identity(id) supplied} public record K {id:identity[Rows]} public replaceable source S of K {key(id)}}
module Child inherits Base as bb {public override source S of K {key(id)}}
world W {public create Child as c public query read() {from c.S as s show id=s.id}} create W as app build mainBuild {world app}
```

Both routes reject identical `K` with `E_OVERRIDE_CONTRACT`. Resolve both keys against the same named provider. Accept this case and reject distinct resource owners.

## 2. Invariant analysis

| Prior finding | Replay |
|---|---|
| P2-1 | Closed. Integer rejected, Text published. |
| P2-2 | Closed. Both orders ambiguous, equal diamond accepted. |
| P2-3 | Closed. Both labels accepted. |

## 3. Risks and next action

Repair selected reachability and provider binding, then replay both routes.
