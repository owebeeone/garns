# Operations — CODE-AXIS REVIEW

**Review object:** GARNS c5a2bbd9c5481825a06c949ab2913acd3623f686, `dev-docs/architecture/proposals/native-migration/phase5/relationships/operations.gyld.py` DRAFT, 2026-12-23  
**Baseline:** GARNS 266e84c, GWZ 5b6b588 through cea5b4d3a2ccc0ce6887e670e05c0a7beb5ee4ba. Committed diffs and `git show HEAD:`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Code and interface compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Verified both HEADs before and after. Read committed README, architecture index, DRAFT, entire native diff, `tests/test_operation_effects.py:1–162`, `import.rs:823–880,2308–2407`. Compared `three/final` and `operations37/latest/final` as multisets. Installed `-I -B` synthetic probes exercised check, analyze and graph reimport. No CLI surface changed.

## Problem, requirement provenance, and scope

Owner authorized Rust operation checking, related publication, tests and records. All 37 targeted diagnostics disappeared (14 CAPE, 2 Open edX, 21 T2), none added. Shared traversal addresses constant evaluation of locals. No external prerequisites or scope expansion.

## 1. Findings

### [P2-1] Projection receiver can contradict its operation parameter

`native/resolver/src/resolved_graph/import.rs:828–842,2367–2393` checks parameter linkage and resource equality separately. Create `Rows` and `Peers` over the same record with `title:Text`. Publish `operation write(r:identity[Rows],p:identity[Peers],title:Text){effects {set r.title=title}}`. Redirect both projection `receiver.ref` and `resource.ref` to Peers. `from_graph_json` accepted the wrong destination despite the DRAFT’s direct parameter contract. Require the resolved parameter identity target to equal the receiver. Assert this mutation raises `E_GRAPH_FORMAT` and intact graphs round-trip.

## 2. Invariant analysis

Optional Boolean guards and task/context misuse failed checks. Valid direct field updates round-tripped.

## 3. Risks and next action

Unsupported declarations remain outside publication. Repair the local importer check and rerun the counterexample.
