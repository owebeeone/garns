# Supplement revision 3 — STATE-AXIS REVIEW

**Review object:** Phase 6 `supplementtypes.gyld.py`, candidate GWZ `ef82975e4a816cf3b734c133a54d31bbcfbeb9cb`, garns `f498d57099bb8ac88933ef27f8f9dc3053e705a4`  
**Baseline:** GWZ `ca0a7fd99b5d431400b81744387a091842f627fc`, garns `3cbdc984f095261cc2890635732a2010ceb1adc8`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph state and fail-closed import. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — Both prior findings closed. No new findings.

---

## 0. Evidence base

Verified both tuples and GWZ pin before and after. Reviewed the cumulative diff across rounds, `Supplement-RemPlan-2.md`, `supplementtypes.gyld.py`, `extended.rs` 108–123, `import.rs` 933–948 and `selected_extended.rs` 1–276. Ran independent in-memory probes using `supplement-c/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized eleven selected compiler cases and graph preservation. The importer previously accepted invented declaration edges and contradictory result types. Local validation against the publisher’s existing representation resolves both. Native resolver, tests, Gyld and GWZ bookkeeping remain within scope. No schema, dependency, parser, grammar, Python, SQL or application changes required.

## 1. Prior-finding closure

| ID | Result | Independent replay |
|---|---|---|
| P2-1 | Closed | Original `work.result` injection failed with `redirected local label`. All 246 structural name injections failed. |
| P2-2 | Closed | Injecting `other.S` into 75.1 `app.S.name` and 87.1 `work.result` failed with `unexpected type on selected reference`. All 114 path-type mutations failed, including 85.2 with an added record. |

## 2. Invariant analysis

All eleven strict positives and invalid counterparts behaved correctly. Original, shadowed and repeated-instance graphs round-tripped identically. All 28 cross-instance name substitutions failed. Explicit resource queries cleared the three expected unused-resource reports.

## 3. Risks and next action

No filesystem transition changed. Coordinated rewrites remain outside scope. Merge with independent review and suite evidence. Phase exit remains separate.
