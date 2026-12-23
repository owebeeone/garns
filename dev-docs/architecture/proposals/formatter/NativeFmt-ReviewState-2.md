# NativeFmt — STATE-AXIS REVIEW

**Review object:** GARNS `4b8de11..81bec4aa5a4000f27c1487eca9d3593e6ab3d5d6`  
**Baseline:** GWZ `51c811b869e16b4d85fc7d98ee11079ec7e1240b`  
**Date:** 2026-12-23  
**Axis:** Independent, adversarial, read-only recovery review.

**Verdict: GO** — Zero open findings.

## 0. Evidence base

Verified both commits at entry and exit. Inspected immutable `git show` revisions, `NativeFmt-RemPlan.md`, CLI, native wrapping changes and regression tests. Test outcomes supplied by lane owner.

## Problem, requirement provenance, and scope

Approved M3/M5 require explicit targets and recoverable partial-write reporting. Corrections remain local to authorized formatter components. No architectural or dependency changes.

## 1. Prior findings

| ID | Disposition | Evidence |
|---|---|---|
| P1-1 | Withdrawn | I misread original `_fmt.py:61`. `_read(path)` rejects `""` before job creation. Probe returned 2 with sentinel unchanged. |
| P2-1 | Closed | `_fmt.py:103–129` reconciles destination identities. Both interruption regressions passed and checked cleanup. |

## 2. Invariant analysis

Unrecognized destinations require manual verification. Before-and-after rename accounting reflects actual replacements.

## 3. Risks and next action

The documented final rename race remains. Continue implementation verification. Release remains deferred.
