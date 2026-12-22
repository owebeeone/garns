# CombinedRuntime 3 — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/combinedruntime.gyld.py`, GARNS 0564225395e48116142cabad9c9156d77be9d6ef, GWZ be9c032e5a79df9e7363fffe9c23d3d2c147a2db  
**Baseline:** GARNS dbb499d, GWZ 2de99e5. Focused committed diff from e57f8ee.  
**Date:** 2026-12-22 AEDT  
**Axis:** Runtime checking and graph compatibility. Independent, adversarial, read-only. No reliance on the concurrent review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 remains at the graph publication/import boundary.

## 0. Evidence base

Verified both HEADs before and after. Read prior reports, remediation plan 2, `runtime_parity.rs` 472–652 and importer diff. Ran installed isolated Python snapshots, both reports, live graphs, JSON reimport and mutation probes. Logs show 255 installed and 1,235 unit passes.

## Problem, requirement provenance, and scope

The owner requested runtime parity with equivalent checked live/imported graphs. The direct source redirects justified validating retained identity. The correction assumes enough lexical binding information survives publication. A supported file-level alias disproves that assumption. No parser, SQL, dependency or historical expectation change needed.

## 1. Findings

### [P2-6] Detached provider aliases lose the binding needed by SourceIndex

`native/resolver/src/resolved_graph/import.rs:1007–1015,1936–1972` reconstructs an external provider prefix from the first written name. Use `shared_and_external_existential_providers_round_trip`’s external module and `create M as m`. Put `alias m as alt` **before** `world Demo`, retain test ROWS inside the world and use `query q(){select {Items as i where exists alt.Links e where true}}`.

Both reports pass. The live graph serializes `m.Links` and syntax token `alt`, without an `alt` declaration. Unchanged import fails `E_GRAPH_FORMAT: redirected existential source`. `alias m.Links as L` with `exists L` and external `n.inner.Links` reproduce the failure. Direct `m.Links` succeeds.

This is a producer/importer contract gap. Retain the checked provider binding for these paths and validate it on import. Require intact round-trips plus same-named sibling redirect rejection. Do not weaken identity validation.

## 2. Invariant analysis

| Prior finding | Independent replay | Closure |
|---|---|---|
| Code P2-1 | Both Boolean suffixes rejected, direct update accepted | Closed |
| Code P2-2 / State P2-1 | Both collisions rejected, renamed controls pass | Closed |
| Code P2-3 | Invalid headers rejected, simple host passes | Closed |
| Code P2-4 | Ordering rejected symmetrically, equality preserved | Closed |
| Code P2-5 | Object key and payload aliases round-trip, cycles rejected | Closed |
| Code P2-6 / State P2-2 | Direct, enclosing and world-qualified controls pass and redirects fail. Detached aliases fail | Partial |
| State P2-3 | Reordered calls pass, duplicate labels rejected in both bodies | Closed |

## 3. Risks and next action

The bounded remediation rounds are exhausted. Escalate the detached binding gap for focused design review. Overall Phase 5 remains open.
