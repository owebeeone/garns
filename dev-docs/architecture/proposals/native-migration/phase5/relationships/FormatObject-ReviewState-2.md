# FormatObject — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/formatobject.gyld.py`, GWZ `a234000d0af5bd297c62f7d82f977c3227431032`, GARNS `4d06b2ec54f8cd5789b9047a496b1ff6882207cb`  
**Baseline:** GWZ `c73c491`, GARNS `78c0c66`. Focused committed diff from `77cfb804` via `git diff` and `git show`.  
**Date:** 2026-12-23 AEDT  
**Axis:** State isolation and fail-closed admission. Independent, adversarial, read-only. Parallel verdict unseen. Filed verbatim by lane owner.

**Verdict: GO** — one local finding closed, zero new findings.

## 0. Evidence base

Verified tuple twice. Read remediation plan, prior Code report, draft, `defaults.rs` 293–408 and 679–686, and `test_format_object.py` 1–52. Seven focused tests passed. Inspected inventory audit and suite logs. First and revised application diagnostic logs have identical SHA-256 hashes.

## Problem, requirement provenance, and scope

The owner-approved formatted-default work requires unsupported limits to fail closed. Empty children previously bypassed that requirement. Sharing the resolver’s existing format-property check across both paths addresses the defect locally. No additional prerequisites, dependency changes or codec execution.

## 1. Closure

| ID | Status | Evidence |
|---|---|---|
| Code P2-1 | Closed | Reproduced original object and list inputs against installed revision. Both modes rejected limited children and accepted unlimited controls in both call orders. |

## 2. Invariant analysis

All 216 calls behaved as expected across standalone, nested, optional and layered cases, including supported metadata. Repeated diagnostics remained stable. No durable transitions changed.

## 3. Risks and next action

Merge independent verdicts and confirm broader gates before acceptance. No Phase 5 exit claim.
