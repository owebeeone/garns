# ExpressionPass — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/expressionpass.gyld.py` DRAFT, remediation at GARNS `91f34d54b5e988e8c79a36042a027723e1dce93f`, GWZ `7bdea15bd9b0302740e92ad779bbc8e11c33dd79`.  
**Baseline:** GARNS `d1abc80`, GWZ `82068d9`, remediation diff from GARNS `8a35115`. Both heads verified unchanged before and after.  
**Date:** 2026-12-23  
**Axis:** Retained state and failure behavior. Independent, peer-blind, read-only.

**Verdict: GO** — all prior State findings closed. No new findings.

## 0. Evidence base

Read `ExpressionPass-RemPlan.md`, original reports, committed remediation diff including `runtime.rs:643–663,1181–1199,1294–1346,1468–1474`, projection helper and tests. Focused log `t` records two successful ten-test runs. Replayed original counterexamples using the fresh installed release.

## Problem, requirement provenance, and scope

Owner-authorized expression corrections require preserving nominal assignment identity and decimal comparison context. Local checker fixes and regression tests suffice. The Float64 test adjustment follows the later owner ruling. No external changes or additional prerequisites.

## 1. Closure table

| Finding | Result | Evidence |
|---|---|---|
| State P2-1 / Code P2-2 | Closed | Direct, guarded and quantified matching intents pass. Foreign intents, bare Text and unguarded optionals fail. |
| Code P2-1 | Verified | Both equality and membership directions distinguish projected X from Y. |
| Code P2-3 | Verified | Exact remainder admits decimal, exponent and integer spellings. Mixed Float64 and integer-only controls fail. |

## 2. Invariant analysis

Repeated check/analyze results remained stable. Successful calls retained exactly one `R→ok` edge.

## 3. Risks and next action

Merge focused verdicts. Existing publication limitations and broader phase gates remain separate.
