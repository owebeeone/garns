# Required73 — CODE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/required73.gyld.py`, GARNS `4690688531f917e13cf1d0729f20386104f9ab7f`, GWZ `d3808ba6f7e6cff6ac25bd1706a7f605d099e00e`  
**Baseline:** GARNS `60a822d`, GWZ `900ee22`, committed diffs. Tuple verified before and after.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — one local P2 closed, no open findings.

## 0. Evidence base

Reviewed `Required73-RemPlan.md`, Required73, Delta73, `runtime/query.rs` 340–379 and `tests/test_runtime_repairs.py` 86–109. Focused log showed seven passes. Ran synthetic probes against the installed `ex73b` release.

## Problem, requirement provenance, and scope

Owner-approved G1/D1 parity requires equivalent required relationship spellings in query equality. The local Rust correction distinguishes field modifiers from names inside paths. It preserves the optional payload check and needs no parser, dependency, application, SQL or host changes.

## 1. Prior finding closure

| Finding | Status | Evidence |
|---|---|---|
| P2-1 | Closed | Reran `deletion policy.optional` with `Rows` and `identity[Rows]`. Both passed check and analyze and roundtripped through graph JSON. Direct child-token inspection excludes nested path names. |

## 2. Invariant analysis

Actual `optional` on shorthand still produced `E_TYPE` for equality and `E_NATIVE_REPORT_UNSUPPORTED` for traversal. Required traversal succeeded. Wrong owners and separate creations of the same provider failed equality. Matching provider bindings succeeded and survived import.

## 3. Risks and next action

Accept this focused correction. Overall Phase 5 readiness remains outside this verdict.
