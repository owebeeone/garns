# Captured — CODE-AXIS RE-REVIEW

**Review object:** Phase 6 candidate GWZ `e6adf7882b4d7265fd253d6f98620ff79eb640fe`, garns `88a1ec8f8846f9b91535a61c55415d41bdabe349`  
**Baseline:** GWZ `f5711479af7a09212286ed4a11006734d39c8957`, garns `a8671458bc452a593478c77af8a15bdcf97e6254`, via git show/diff  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, peer-blind, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2 blocks.

## 0. Evidence base

Verified tuples and pins twice. Read captured, capturedsibling, graphcloseverdict, both GraphClose round-four reports, Captured-ReviewCode, Captured-RemPlan, `import.rs:2909–3145` and `context_graphs.rs:433–479`. Probed `captured-b/clean/bin/python -IB`.

| Prior finding | Replacement Code reviewer replay |
|---|---|
| Captured P2-1 | Closed. Plain and generic siblings round-tripped byte-for-byte. |
| GraphClose P2-1 | Generic one-way and plain coordinated redirection rejected. |

## Problem, requirement provenance, and scope

Owner requires captured-provider validation preserving valid graphs. Native importer, synthetic tests and Gyld evidence suffice. Dependencies and public interfaces remain reference-only.

## 1. Findings

### [P2-2] Name-only uniqueness rejects shadowed captures

`import.rs:2989–2994,3013–3018` rejects distinct same-named formals before identifying their lexical owner. Replace Outer’s body in the nested regression with:

```garns
public create Data as second
public module Mid[component D:Data] {
  public module Reads {query find(){from D.Rows as r show r}}
  public create Reads as inner}
public create Mid[second] as mid
```

Plain and generic Reads resolve `complete` without diagnostics. Untouched JSON fails import with `E_GRAPH_FORMAT: redirected qualified query selection`. Select the nearest declaring formal by identity, validate its actual through captures and reject redirection to Outer’s provider. Require exact round-trips for both variants.

## 2. Invariant analysis

Six existing controls round-tripped. All sixteen mutations failed, including intermediate swaps.

## 3. Risks and next action

Resolve shadowed capture ownership before acceptance.
