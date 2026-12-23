# EmptyShape — STATE-AXIS REVIEW, round 2

**Review object:** GWZ `76feac5822e5b7cf0554d4d09c0265f780203a6b`, garns `3223c5280238c4b6a0611713faa78ff068e1f015`, remediation candidate
**Baseline:** GWZ `05bd173d5450ff47bf9ef78949c2373a1ae02022`, garns `9d96053838d91ba509bff65c941ab383c5829580`. Prior candidate `59da9a8` / `ade5225`.
**Date:** 2026-12-24
**Axis:** State and fail-closed selection. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — State P2-1 closed. No new blockers.

## 0. Evidence base

Verified all tuples and pin before and after. Read `EmptyShape-RemPlan.md`, `emptyshaperepair.gyld.py` and native diff since `ade5225`. Replayed both original examples using `b/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner-approved record-only matching requires consistent callable and direct admission. The localized declared-type correction and regression tests remain authorized. Dependencies unchanged.

## 1. Prior-finding closure

| Finding | Verified disposition |
|---|---|
| State P2-1 | Closed. Distinct values backed by records select primary through direct operands and function results. Records and transparent type aliases select specialization. Mixed alias chains preserve the value boundary. |

## 2. Invariant analysis

Repeated check/analyze/check preserved selection. Scalar compatibility, declaration rejection, ordinary object defaults and historical case 51.1 held. Graph JSON round-tripped identically.

## 3. Risks and next action

Merge verdicts with regression evidence. Phase 6 remains open.
