# Captured — CODE-AXIS RE-REVIEW

**Review object:** Phase 6 candidate GWZ `7930744f9b91fffcad2b790dc1d8905bd2b5c87f`, garns `a386b439c192e312f85beb516f68a315f49de14d`  
**Baseline:** GWZ `f5711479af7a09212286ed4a11006734d39c8957`, garns `a8671458bc452a593478c77af8a15bdcf97e6254`, via git show/diff  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, peer-blind, read-only. Filed verbatim by lane owner.

**Verdict: GO** — no open findings.

## 0. Evidence base

Verified tuples and pins twice. Reviewed Captured-RemPlan-2, capturedshadow, earlier capture and GraphClose evidence, `import.rs:221–222,2909–3034,3149` and `context_graphs.rs:433–509`. Replayed against `captured-c/clean/bin/python -IB`.

| Prior finding | Closure replay |
|---|---|
| GraphClose P2-1 | Generic one-way and plain coordinated substitutions rejected. |
| Captured P2-1, inherited as replacement Code reviewer | Plain and generic siblings round-tripped byte-for-byte. Swaps rejected. |
| Captured P2-2 | Plain and generic shadowed captures round-tripped byte-for-byte. Outer-provider redirection rejected even after removing nearer bindings from both reader and query. |

## Problem, requirement provenance, and scope

The owner requires preserving valid captured queries and rejecting redirected providers. Existing formal identities support a localized importer correction. Synthetic regressions and Gyld evidence remain within scope. No dependency, public interface or wire change required.

## 2. Invariant analysis

Ten distinct controls round-tripped, including shadowing combined with sibling creation. All 22 mutations failed with `E_GRAPH_FORMAT`. Nearest lexical ownership determines the required formal and actual. Duplicate formal identities remain independently rejected.

## 3. Risks and next action

The lane owner should verify full regression results before landing.
