# Relationship publication — CODE-AXIS REVIEW

**Review object:** GARNS 9611ac3f1114b0e1cd7be2492aea6320533d9ad9, phase5/relationships/result.gyld.py DRAFT  
**Baseline:** GARNS b4605fb8b2494f46688ffdb2d71b8b0f12f7b91a, GWZ f7264dfe4e1cf6697337648e91814d9e8ccedaec. Root files and Git diffs. Heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Code and API surface. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

|ID|Claim|Replacement reviewer replay|Status|
|---|---|---|---|
|1 Code P2-1|Fixed|Both alias spellings round-trip|Closed|
|1 State P2-1|Fixed|Stripped alias rejected|Closed|
|1 Both P2-2|Fixed|Neither keyword creates properties|Closed|
|2 Code P2-1|Fixed|Foreign-world swap rejected|Closed|
|2 Code P2-2|Fixed|Cloned other type rejected|Closed|
|2 State P2-1|Fixed|Cloned parent type rejected|Closed|

## Changed-range analysis

Since 195f92b only target-scope transport, uniqueness checks, regressions and evidence changed. Finding concerns original indexing.

## 0. Evidence base

Read API docs cold, rules, index, Switch, checkpoint, draft, earlier reviews, remediation, producer, bindings and importer. All 81 prescribed tests passed.

## Problem, requirement provenance, and scope

Owner requires live/imported relationship parity. Checkpoint failures justify retaining checked edges and extending transport. Local correction suffices. Parser, backend and dependencies remain reference-only.

## 1. Findings

### [P2-1] Equal-path inverse ordering changes on import

`resolved_graph/mod.rs:203–224` breaks path/origin ties by arena order. In `test_import_rejects_relationship_swaps_between_identically_named_worlds` rename left.garns throughout to left12.garns. Replace shared.garns with `module D {public record R {id:Text} public resource Rows of R {identity(id) supplied}} create D as d export world App {record Child {parent:identity[d.Rows] inverse kids}}`. Map target `inverse_fields()` identities to owning `worlds()` indices. Live `[0,1]` becomes `[1,0]` after round-trip. Switch requires ordering fidelity. Break ties by stable world inventory order and assert identical sequences.

## 2. Invariant analysis

Checkpoint variants, component, aliases and ownership attacks passed. Accessors were discoverable.

## 3. Risks and next action

Return the local finding for owner disposition at the review cap.
