# OptionalAssignment — STATE-AXIS REVIEW

**Review object:** DRAFT optionalassignment.gyld.py, GARNS d7c545e271a7669a72e4c64d71828e6d79ffee67, GWZ 1fbc43d9e46292f5f3198d4872643eb34fb7d09a  
**Baseline:** GARNS 92e724f, GWZ fe22469. Reviewed committed diffs, including remediation from 8403406.  
**Date:** 2026-12-22  
**Axis:** State transitions and fail-closed publication. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — both local P2 findings closed. No new findings.

## 0. Evidence base

Verified both SHAs before and after. Read OptionalAssignment-RemPlan.md, resolver and publication changes, regression tests and twelve passing focused test receipts. Replayed original and adjacent cases through isolated installed Python, including JSON reimport.

## Problem, requirement provenance, and scope

Owner authorized selected alias completion and directional optional assignment while preserving comparisons and nominal identity. The local resolver changes repair both observed regressions within scope. No additional prerequisites or dependency changes.

## 1. Prior-finding closure

| Finding | Result | Independent evidence |
|---|---|---|
| P2-1 | Closed | Both guards accept I and optional[I] destinations, reject Integer and optional[Integer]. Unguarded reverse use fails. |
| P2-2 | Closed | For constrained Integer parameter y, `y>0`, `y==1` and `y+1>0` pass both modes and round-trip. |

## 2. Invariant analysis

Guard narrowing did not leak to siblings or other parameters. Grouping preserved nominal identity. Arithmetic did not manufacture it. Nested unused and applied aliases preserved library obligations, cleared selected obligations and round-tripped. Typed null reimport passed.

## 3. Risks and next action

Constrained declaration import remains separately deferred. Merge focused verdicts alongside final suite evidence before considering broader readiness.
