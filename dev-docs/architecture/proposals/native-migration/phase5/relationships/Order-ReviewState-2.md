# Relationship order — STATE-AXIS REVIEW

**Review object:** GARNS c8417ac001067664fc7d32ebd09b4a2e0c65f4e1, phase5/relationships/order.gyld.py and committed candidate  
**Baseline:** GARNS a0f1a79, GWZ 3442da70321cacfbcad98a93789c9668f8306a5d. Read workspace sources, git show and diff. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-21  
**Axis:** Durable-state compatibility and recovery. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — zero open findings.

---

## 0. Evidence base

Read workspace rules, architecture index, order, verdict, lookupverdict, both first-round reports, Order-RemPlan, candidate diff, resolved_graph/mod.rs:208–290 and build/application.rs:827–912. Six assigned unittest modules passed 93 tests.

## Problem, requirement provenance, and scope

Owner requires portable inverse enumeration independent of ambiguity resolution. External providers lacked world positions, allowing import to reverse them. Rust retains creation context only during publication. Local tied-group ranks preserve order without external dependencies or lookup changes. Switch plan.gyld.py:57 requires actionable incompatible-installation errors. No unsupported prerequisites.

## 1. Prior-finding closure

Replacement reviewer independently reran both counterexamples.

|Finding|Result|
|---|---|
|State P2-1|Closed. Complete module advertising API 4 rejected ranked replay with rebuild guidance before reader invocation. Matching API 5 accepted it.|
|Code P3-1|Closed. Removing both ranks produced documented rejection. Untied export omitted ranks and round-tripped unchanged.|

Since fc642c2, product changes synchronize binding versions and document regeneration. Added regression covers reader interception. Both corrections are local.

## 2. Invariant analysis

Relationship-External-Replay returned [0,1] twice. Thirty independent source, ID and node permutations preserved [1,2,0] through two imports. Null, oversized, string, collection, float and boolean ranks failed closed. World-position and ambiguous lookup regressions passed. No durable write sequence changed.

## 3. Risks and next action

Coherent rank substitution remains unauthenticated. Accept focused ordering and continue separate Switch gates.
