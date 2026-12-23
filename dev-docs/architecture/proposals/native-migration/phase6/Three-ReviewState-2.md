# Three — STATE-AXIS RE-REVIEW 2

**Review object:** GWZ `ca7872fde2e7710d25c712691269d3b8c687ec7b`, garns `2ec254aaa698fc32e26fa0c4ab9101cafff92947`, interior correction.
**Baseline:** GWZ `323014828d15ac4cd426b3a8ba4189282cea5ac7`, garns `7be756c646cec1815127e3c4defc3daba1a22b98`.
**Date:** 2026-12-23
**Axis:** Fail-closed resolution. Independent, adversarial, read-only.

**Verdict: GO** — both State findings closed. No new findings.

## 0. Evidence base

Verified both immutable tuples and GWZ pins before and after review. Inspected `Three-RemPlan.md`, `validationrepair.gyld.py`, resolver and test diffs. Replayed synthetic inputs against the corrected `d/clean/bin/python -IB` wheel in strict and selected modes.

## Problem, requirement provenance, and scope

The owner’s three validation fixes authorize these localized corrections. Native resolver and regression changes preserve the existing grammar, Python implementation, dependencies and public interfaces. No additional prerequisites.

## 1. Prior-finding closure

| Finding | Result | Evidence |
|---|---|---|
| P2-1 | Closed | `T[...U]=T[U...]` and `T[type X,...U]=T[X,U...]` now produce `E_ALIAS_CYCLE` in both modes. |
| P2-2 | Closed | `S as s bounded 1.5` and `from S as s show id=s.id bounded 1.5` now produce `E_COLLECTION_LIVE_BOUND` in both modes. |

## 2. Invariant analysis

Changed, reordered and guarded packs remain pending. Positive bounds pass. Composite, fractional and zero live bounds fail. Resource and ordinary query controls preserve their diagnostics. A shadowed parameter contributes zero direct dependencies while a separate genuine query contributes one.

## 3. Risks and next action

Confirmed the documented unused-source `E_REFERENCE_RELATION` limitation. Accept this correction only. No Phase 6 exit implied.
