# Relationship order — CODE-AXIS REVIEW

**Review object:** GARNS c8417ac001067664fc7d32ebd09b4a2e0c65f4e1, phase5/relationships/order.gyld.py, candidate  
**Baseline:** GARNS a0f1a79, GWZ 3442da70321cacfbcad98a93789c9668f8306a5d. Read workspace sources and committed diffs. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-21  
**Axis:** Code and public surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — no open findings.

---

## 0. Evidence base

Read resolved_graph/{__init__,api}.py cold, workspace instructions, architecture index, order, verdict, lookupverdict, both first-round reviews and Order-RemPlan. Inspected producer, wire, importer and binding changes including mod.rs:208–290, build/application.rs:829–912, native.py:38–63,155–164 and _snapshot.bindings. Six assigned unittest modules passed 93 tests.

## Problem, requirement provenance, and scope

Owner requires portable inverse enumeration independent of ambiguity lookup. External providers lacked world positions and reversed on import. Rust owns ordering and import consistency. Transporting ranks only for ties addresses absent creation context locally. Switch requires actionable incompatible-installation errors. Authorized graph, bindings, tests and documentation suffice. No external changes or prerequisites.

## 1. Prior-finding closure

Replacement reviewer independently replayed both cases.

|Finding|Result|
|---|---|
|Code P3-1|Closed. Removing both ranks produced the documented error. Public guidance explains regeneration and reader limits. Untied JSON round-tripped unchanged.|
|State P2-1|Closed. Simulated complete v4 rejected with rebuild guidance before reader invocation. Matching v5 imported ranked replay.|

Since fc642c2 only version checks, migration guidance, regression test and review records changed.

## 2. Invariant analysis

Relationship-External-Replay returned [0,1] twice. Thirty independent source, ID and node permutations retained [1,2,0] across three providers. Invalid ranks failed. World identity and ambiguity regressions passed.

## 3. Risks and next action

Coherent rank substitution remains unauthenticated. Accept focused ordering and continue separate Switch gates.
