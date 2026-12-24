# Captured — STATE-AXIS RE-REVIEW 3

**Review object:** Phase 6 candidate GWZ `7930744f9b91fffcad2b790dc1d8905bd2b5c87f`, garns `a386b439c192e312f85beb516f68a315f49de14d`  
**Baseline:** GWZ `f5711479af7a09212286ed4a11006734d39c8957`, garns `a8671458bc452a593478c77af8a15bdcf97e6254` via git show/diff.  
**Date:** 2026-12-24 AEDT  
**Axis:** State integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — no open findings.

---

## 0. Evidence base

Verified tuples and GWZ pins before and after. Read `Captured-RemPlan-2.md`, `capturedshadow.gyld.py`, `Captured-ReviewCode-2.md`, earlier GraphClose evidence, `import.rs:211–225,2909–3033` and `context_graphs.rs:434–509`. Ran in-memory probes with `captured-c/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner requires captured-provider integrity while preserving valid graphs. Matching the nearest declaring formal by identity addresses name shadowing using existing graph records. Native importer, synthetic tests and review evidence suffice. No external prerequisites or interface changes.

## 2. Invariant analysis

| Prior finding | Closure evidence |
|---|---|
| GraphClose P2-1 | One-way and coordinated substitutions rejected |
| Captured P2-1 | Plain and generic sibling graphs round-tripped exactly |
| Captured Code P2-2 | Shadowed readers round-tripped and rejected outer-provider redirection |

All 28 mutation attempts failed with `E_GRAPH_FORMAT`, including intermediate substitutions and shadowing across an additional sibling creator. Duplicate formal identities remain independently rejected during graph decoding.

## 3. Risks and next action

Focused closure verified. The owner should complete the full regression gate before landing.
