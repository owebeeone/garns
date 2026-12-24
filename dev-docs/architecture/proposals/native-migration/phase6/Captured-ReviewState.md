# Captured — STATE-AXIS REVIEW

**Review object:** Phase 6 candidate GWZ `d67d86ea8a36b23f551bce0b61a5db413c368b6d`, garns `b8d2978a219f19ca830308ae2f41ccdce38c987f`  
**Baseline:** GWZ `f5711479af7a09212286ed4a11006734d39c8957`, garns `a8671458bc452a593478c77af8a15bdcf97e6254` via git show/diff.  
**Date:** 2026-12-24 AEDT  
**Axis:** State integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2 blocks.

---

## 0. Evidence base

Verified tuples and GWZ pins before and after. Read captured and graphcloseverdict Gyld records, both GraphClose round-four reports, `import.rs:2909–3042` and `context_graphs.rs:326–476`. Probed `captured-a/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner requires captured-provider integrity while preserving valid round trips. Local importer, synthetic tests and Gyld evidence suffice. No external prerequisites or API changes.

## 1. Findings

### [P2-1] Creation traversal stops before a shared lexical ancestor

`native/resolver/src/resolved_graph/import.rs:2999–3008,3038–3040` breaks when `Mid` creates its sibling `Reads`. Both capture `Outer.D`. Replace the new regression’s Outer contents with:

```garns
public module Reads {query find(){from D.Rows as r show r}}
public module Mid {public create Reads as inner}
public create Mid as mid
```

The wheel resolves and exports successfully. Reimporting untouched JSON raises `E_GRAPH_FORMAT: redirected qualified query selection`. Generic Reads reproduces too. `Mid` excludes `Reads`’s origin, but Outer contains both. Continue searching for the actual lexical owner across intervening creators. Require exact round trips and reject coordinated swaps in both variants.

## 2. Invariant analysis

| Prior finding | Replay |
|---|---|
| GraphClose Code P2-1 | Redirected links and copied bindings rejected |
| GraphClose State P2-1 | Coordinated swaps rejected, including Mid |

Four original plain/generic, shallow/deep controls round-tripped exactly.

## 3. Risks and next action

Correct sibling traversal and repeat focused review before acceptance.
