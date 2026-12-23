# Three — CODE-AXIS REVIEW 2

**Review object:** GWZ `ca7872fde2e7710d25c712691269d3b8c687ec7b`, garns `2ec254aaa698fc32e26fa0c4ab9101cafff92947`
**Baseline:** GWZ `323014828d15ac4cd426b3a8ba4189282cea5ac7`, garns `7be756c646cec1815127e3c4defc3daba1a22b98`
**Date:** 2026-12-23
**Axis:** Independent, adversarial, read-only Code re-review.

**Verdict: GO** — no open Code findings.

## 0. Evidence base

Verified both tuples and pins at entry and exit. Read `Three-RemPlan.md`, `validationrepair.gyld.py` and native `git diff`. Probed the installed `three/d` wheel using `clean/bin/python -IB` in strict and selected modes.

## Problem, requirement provenance, and scope

The owner authorized three validation corrections. Fractional bounds, direct pack forwarding and false live dependencies fall within those corrections. Native resolver and regression changes require no grammar, Python, application or dependency changes.

## 1. Prior-finding closure

| Finding | Result | Evidence |
|---|---|---|
| Code P2-1 | Closed | Original projected `from S as s show id=s.id bounded 1.5` and filtered, aliased and view controls returned `E_COLLECTION_LIVE_BOUND` in both modes. |

## 2. Invariant analysis

Positive limits passed. Fractional resource and ordinary query clauses retained unsupported diagnostics. Exact pack forwarding failed with `E_ALIAS_CYCLE`, including fixed prefixes and parentheses. Changed and guarded packs avoided false cycles. Optional modifiers and aliases matched.

## 3. Risks and next action

Shadowed selections recorded no source dependency. An unused source still triggered selected `E_REFERENCE_RELATION`. Genuine lookup cleared it. Proceed to checkpoint merge without extending acceptance to Phase 6 exit.
