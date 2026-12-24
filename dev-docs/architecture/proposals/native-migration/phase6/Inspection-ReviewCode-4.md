# Inspection round 4 — CODE-AXIS REVIEW

**Review object:** Phase 6 `inspectionrow.gyld.py`, GWZ `caa09b7a2df3a3f636fba7d6c39529ba69fd48f1`, garns `879593ca7354645d9a1c2913b519478f8abb9b5b`  
**Baseline:** GWZ `c9f6ece4416494abc6454578044c165c0188f56c`, garns `0df24f2baf0538bbf541ce03315c213ece357626`, git show/diff  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only re-verdict. Filed verbatim by lane owner.

**Verdict: GO** — zero open Code findings for scoped landing.

## 0. Evidence base

Verified immutable tuples and pin twice. Reviewed `Inspection-RemPlan-3.md`, `inspectionrow.gyld.py`, `inspect_selection.rs:178–191` and expanded regression. Replayed synthetic inputs through the rebuilt release binary via stdin.

## Problem, requirement provenance, and scope

PrivateAudit requires selected relationship evidence. The correction guards only optional row traversal, preserving target-field inspection. Changes remain within authorized tests, tooling and evidence. Compiler and dependencies remain reference-only.

## 2. Invariant analysis

| Prior Code finding | Recheck |
|---|---|
| P2-1 closed | Build-local world retained the canonical owner. |
| P2-2 closed | Qualified bases retained distinct owners. Ambiguous access returned null. |
| P2-3 closed | Bare aliases and direct paths returned identical evidence for both owners. Only left was reachable. |

All eight combinations of explicit or absent row, required or optional relationship, and canonical or stray owner produced exactly one reference with correct reachability. The expanded isolated regression passed.

## 3. Risks and next action

Confirm broader reruns before landing. Retirement remains separately held for mixed-suite behavior coverage and diagnostic fidelity decisions.
