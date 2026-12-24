# Captured — CODE-AXIS REVIEW

**Review object:** Phase 6 candidate GWZ `d67d86ea8a36b23f551bce0b61a5db413c368b6d`, garns `b8d2978a219f19ca830308ae2f41ccdce38c987f`  
**Baseline:** GWZ `f5711479af7a09212286ed4a11006734d39c8957`, garns `a8671458bc452a593478c77af8a15bdcf97e6254`, via git show/diff  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, peer-blind, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2 blocks.

## 0. Evidence base

Verified tuples and pins twice. Read captured, graphcloseverdict, both GraphClose round-four reports, `import.rs:2909–3159` and `context_graphs.rs:285–476`. Probed `captured-a/clean/bin/python -IB`.

| Prior finding | Fresh replay |
|---|---|
| GraphClose Code P2-1 | Generic one-way redirection rejected |
| GraphClose State P2-1 | Plain coordinated swap rejected |

## Problem, requirement provenance, and scope

Owner requires rejecting captured-provider redirection while preserving valid graphs. Native importer, synthetic tests and Gyld evidence suffice. No dependency or interface changes required.

## 1. Findings

### [P2-1] A sibling creation interrupts lexical ancestry

`native/resolver/src/resolved_graph/import.rs:2999–3008,3038–3040` stops at the first non-enclosing creation. In the new plain regression replace Outer’s body with:

```garns
public module Reads {query find(){from D.Rows as r show r}}
public module Mid {public create Reads as inner}
public create Mid as mid
```

Native resolution returns `complete`. Importing its untouched `to_json()` raises `E_GRAPH_FORMAT: redirected qualified query selection`. Reads and Mid share Outer’s binding, but Mid’s span excludes Reads. Continue seeking the lexical owner across unrelated creation frames. Require exact round-trip and reject coordinated sibling redirection on this fixture.

## 2. Invariant analysis

All four original controls round-tripped. Both depths rejected swaps, including intermediate copies.

## 3. Risks and next action

Repair sibling traversal before full regression and acceptance.
