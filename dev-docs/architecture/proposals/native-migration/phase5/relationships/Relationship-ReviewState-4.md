# Relationship publication — STATE-AXIS REVIEW

**Review object:** GARNS 5362ab8d8bb4e36330917b25da40e9fc056697d7, phase5/relationships/result.gyld.py DRAFT  
**Baseline:** GARNS b4605fb8b2494f46688ffdb2d71b8b0f12f7b91a, GWZ 9ad71ee2118dc3378c5e80febbedc82549ec63a9. Root files and committed diffs. Heads verified twice.  
**Date:** 2026-12-21  
**Axis:** State and reconstruction. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2.

## Prior-finding closure table

|ID|Claim|Replay|Status|
|---|---|---|---|
|R1 Code P2-1|Fixed|Resource aliases round-trip|Closed|
|R1 State P2-1|Fixed|Stripped alias rejected|Closed|
|R1 Both P2-2|Fixed|Keyword names publish correctly|Closed|
|R2 Code P2-1|Fixed|World swap rejected|Closed|
|R2 Code P2-2|Fixed|Other clone rejected|Closed|
|R2 State P2-1|Fixed|Parent clone rejected|Closed|
|R3 Code P2-1|Fixed|left12 and 39 variants preserve order|Partial|

## Changed-range analysis

Since 9611ac3 only inventory tie-breaking, callers, regression and evidence changed. Same local ordering cause persists outside world inventories.

## 0. Evidence base

Read RemPlan-3, Code-3, diff and provider inventory. All 82 prescribed tests passed.

## Problem, requirement provenance, and scope

Owner requires live/imported parity. Switch requires ordering fidelity. Local indexing remains authorized. No parser, backend or dependency prerequisite.

## 1. Findings

### [P2-1] External providers retain arena-order ties

`resolved_graph/mod.rs:218–239`. Adapt new regression. In shared.garns retain D, then `export create D as d export module P {public record Child {id:Text parent:identity[d.Rows] inverse kids} public resource Children of Child {identity(id) supplied}}`. Both left0.garns and right.garns export `create Common.P as p`. Main imports both as L/R, then `world App {record A {a:identity[L.p.Children] b:identity[R.p.Children]}}` plus ROOT. Map Rows inverses to A’s targets’ second fields. Live `[0,1]` restores `[1,0]` three times. Require deterministic external tie-breaking and this regression.

## 2. Invariant analysis

Distinct parents share Rows correctly.

## 3. Risks and next action

Stop for owner disposition at the correction cap.
