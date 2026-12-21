# External inverse order — STATE-AXIS REVIEW

**Review object:** GARNS fc642c25c58e56150336f27941e041a5414c1833, phase5/relationships/order.gyld.py and committed candidate  
**Baseline:** GARNS a0f1a79, GWZ 3669ed457c1c6600e7b331808302aba9ee314e4b. Read via git show and diff. Both HEADs verified unchanged at start and finish.  
**Date:** 2026-12-21  
**Axis:** Durable-state compatibility and recovery. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — One local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

---

## 0. Evidence base

Read workspace instructions, architecture index, order, verdict and lookupverdict records, Relationship-External-Replay.md, candidate diff, resolved_graph/mod.rs:208–290 and build/application.rs:827–912. All six assigned unittest modules passed, 92 tests.

## Problem, requirement provenance, and scope

Owner requires portable inverse order independent of lookup. External ties lost order across import. Local ranks address missing creation provenance without parser, lookup or dependency changes. Switch plan.gyld.py:57 requires actionable incompatible-build errors.

## 1. Findings

### [P2-1] Incompatible installed reader passes the binding gate

garns/resolved_graph/native.py:47,155–157 and native/parser/src/resolved_graph.rs:1153 still agree on API 4 with a0f1a79. Load current Python against that prior extension and import the replay’s new ranked JSON. `_bindings()` accepts the unchanged exports, then baseline json_profile.rs:382–398 requires exactly six relationship keys. Valid current data therefore appears malformed instead of prompting rebuild. This follows directly from both revisions’ code. Advance the graph binding contract or require a capability marker. Test a fully populated prior module fails before import with NativeGraphUnavailable and rebuild guidance, while matching builds accept the replay.

## 2. Invariant analysis

Replay returned [0,1] twice. Thirty shuffled three-provider trials preserved creation order through independent ID and node permutations and reimport. Null, float, collection, string and oversized ranks failed. World ordering and ambiguity tests passed.

## 3. Risks and next action

Coherent rank substitution cannot be authenticated. Correct the binding gate and rerun focused verification.
