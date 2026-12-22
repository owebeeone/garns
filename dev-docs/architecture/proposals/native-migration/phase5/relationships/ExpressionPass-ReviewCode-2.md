# ExpressionPass — CODE-AXIS REVIEW 2

**Review object:** `expressionpass.gyld.py` DRAFT, 2026-12-23  
**Baseline:** GWZ 82068d9→7bdea15bd9b0302740e92ad779bbc8e11c33dd79, GARNS d1abc80→91f34d54b5e988e8c79a36042a027723e1dce93f  
**Axis:** Independent, peer-blind, read-only Code re-review.

**Verdict: GO** — all three local P2 findings closed.

## 0. Evidence base

Verified both HEADs before and after. Reviewed `ExpressionPass-RemPlan.md`, committed remediation since 8a35115, and focused log `exprpass2/t` showing two successful ten-test runs. Replayed twelve synthetic cases against the installed release, each through check, analyze, repeated analyze and repeated check.

## Problem, requirement provenance, and scope

The owner’s expression rulings authorize contextual literals and typed expression repairs. The corrections preserve declared identities and exact comparisons within the native checker. The updated Float64 expectation follows the explicit ruling. No broader component or dependency change was required.

## 1. Closure table

| Finding | Result | Independent replay |
|---|---|---|
| P2-1 | Closed | Projected key equality and grouped membership accept X and reject Y. |
| P2-2 | Closed | Pure host accepts matching X and guarded optional X, rejects Y. |
| P2-3 | Closed | Exact remainder accepts both `0.00` and `0`. Decimal ordering also passes. |

## 2. Invariant analysis

`runtime.rs` retains projected field terms for comparisons and declared arguments for host assignments. Contextual decimal bounds preserve exact carriers. Float64 accepts literal 8 and rejects an Integer variable. Repeated results agree.

## 3. Risks and next action

Documented graph publication limitations remain. Merge the independent verdicts and verify aggregate gates before claiming broader readiness.
