# Captured — STATE-AXIS RE-REVIEW

**Review object:** Phase 6 candidate GWZ `e6adf7882b4d7265fd253d6f98620ff79eb640fe`, garns `88a1ec8f8846f9b91535a61c55415d41bdabe349`  
**Baseline:** GWZ `f5711479af7a09212286ed4a11006734d39c8957`, garns `a8671458bc452a593478c77af8a15bdcf97e6254` via git show/diff.  
**Date:** 2026-12-24 AEDT  
**Axis:** State integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — no open findings.

---

## 0. Evidence base

Verified tuples and GWZ pins before and after. Reviewed `Captured-RemPlan.md`, `capturedsibling.gyld.py`, prior captured and GraphClose evidence, `import.rs:2909–3045` and `context_graphs.rs:434–479`. Ran in-memory probes with `captured-b/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner requires captured-provider integrity and unchanged valid round trips. The previous importer stopped at a sibling creator. Retaining the lexical child while advancing through creation scopes resolves that failure using existing graph records. Changes remain within native import, synthetic regressions and review evidence. No dependency or interface changes required.

## 2. Invariant analysis

| Prior finding | Closure evidence |
|---|---|
| Captured P2-1, both axes | Plain and generic sibling graphs round-tripped byte-identically |
| GraphClose P2-1 | Copied bindings with redirected links and coordinated bilateral swaps rejected |

Direct, nested, sibling, two-intermediary and mixed lexical controls all round-tripped. All 28 mutation attempts failed with `E_GRAPH_FORMAT`, including additional Mid substitutions. Each skipped creator shortens the scope while preserving the lexical child.

## 3. Risks and next action

Focused closure verified. The owner should complete the full regression gate before landing.
