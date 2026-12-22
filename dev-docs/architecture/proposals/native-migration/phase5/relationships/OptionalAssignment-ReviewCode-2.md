# OptionalAssignment — CODE-AXIS REVIEW 2

**Review object:** `optionalassignment.gyld.py` DRAFT, GARNS d7c545e271a7669a72e4c64d71828e6d79ffee67, GWZ 1fbc43d9e46292f5f3198d4872643eb34fb7d09a.  
**Baseline:** GARNS 92e724f, GWZ fe22469. Remediation diff against 8403406 / 436f691.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — all three local P2s closed. No new findings.

## 0. Evidence base

Verified tuple before and after. Read committed remediation plan, draft, prior numeric verdict, runtime.rs 363–377, 684–690, 958–969, 1003–1009, 1111–1129, library and publication diffs, tests 1–125. Focused log passed 12 tests. Replayed installed isolated synthetic checks, analysis and JSON round-trips.

## Problem, requirement provenance, and scope

Owner authorized concrete generic completion and directional optional assignment while preserving comparison and guard behavior. Local Rust fixes address the observed regressions. Parser, dependencies, SQL and host remain reference-only. No additional prerequisites or surface changes.

## 1. Prior-finding closure

| ID | Result | Independent replay |
|---|---|---|
| P2-1 | Closed | Both guarded nominal calls and named argument passed. Unguarded and escaped-scope calls failed. |
| P2-2 | Closed | `y>0`, `y==0`, `y+1>0` passed. |
| P2-3 | Closed | `requires p` and `p($)` accepted Integer and rejected Text identically. |

## 2. Invariant analysis

Grouping preserved nominal identity. Arithmetic and negation could not manufacture it. Nested generic aliases, unused and instantiated with derived null, retained four library obligations and zero selected obligations. Graphs round-tripped.

## 3. Risks and next action

Constrained declaration import remains separately deferred. Reconcile full-suite results before focused acceptance.
