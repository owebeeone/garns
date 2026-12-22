# DefaultArms — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/defaultarms.gyld.py`, GARNS fbc6cc2a5ec63ca27289a0e1ec72d5119c3e29d3, GWZ 41a17247d875388ac8d6574d9d55c7e904f06899  
**Baseline:** GARNS 6c27902, GWZ ae7fab7. Committed diffs and `git show`.  
**Date:** 2026-12-23  
**Axis:** Code. Independent, adversarial, read-only. Peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — both prior local findings closed. No new findings.

## 0. Evidence base

Verified both SHAs before and after. Reviewed both original reports, `DefaultArms-RemPlan.md`, cumulative Rust changes including `arms.rs` 148–200 and `test_default_arms.py` 1–68. Focused log `t` passed six tests. Ran 24 isolated installed candidate cases across check/analyze/analyze/check.

## Problem, requirement provenance, and scope

Owner authorized Rust proofs for exact union numeric defaults and length-permitted blanks. Local remediation preserves transparent alias equivalence and independent format restrictions. No external prerequisite, parser, Python production, dependency or SQL change.

## 1. Closure table

| Finding | Result | Evidence |
|---|---|---|
| Code P2-1 | Closed | Direct and chained aliases over optional intents admitted blank and zero, rejected `"abc"` and 1. |
| State P2-1 | Closed | `max_bytes 1` rejected `"ab"` and `"é"` through required, optional and both alias destinations. |

## 2. Invariant analysis

Cycle-guarded normalization stops at constrained declarations. Unsupported format properties decline proof. Exact decimal comparisons and competing-arm exclusions remain intact. All 96 probe outcomes matched expectations.

## 3. Risks and next action

Full suites and corpus comparison remain unverified here. Complete those gates before recording aggregate acceptance.
