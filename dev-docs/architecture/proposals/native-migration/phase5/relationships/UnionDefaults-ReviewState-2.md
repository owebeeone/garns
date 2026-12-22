# UnionDefaults — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/uniondefaults.gyld.py` at GARNS `8acaebd5c4dd74e4c625113f129395f09cfe3823`, GWZ `74a93fa4172638b2acbd77f18a4c4a2ea65b8071`.  
**Baseline:** GARNS `4e54cdd`, GWZ `084854b`. Committed remediation diff since `d4acd93` and `4ec8e06`. Both heads verified unchanged before and after review.  
**Date:** 2026-12-22  
**Axis:** State admission and replay. Independent, adversarial, read-only. Peer-blind parallel review. Filed verbatim by the lane owner.

**Verdict: GO** — one local State blocker closed. No new findings.

---

## 0. Evidence base

Reviewed `UnionDefaults-RemPlan.md`, DRAFT Scope and Gate, `analysis/defaults.rs` lines 4–10, 72–82, 142–193, 225–296 and `test_union_defaults.py` lines 69–86. Installed release `python -I -B` passed all eight focused tests via runpy. Installed suite receipt reports 244 passed.

## Problem, requirement provenance, and scope

Owner requested stored union default handling following 42 qualified enum failures. Preserving declared terms alongside literal alternatives locally repairs exact typed admission. Semantic Text key comparison uses the existing store. Rust checks, tests, review evidence and managed locks remain within scope. No parser, dependency, SQL or expectation changes required.

## 1. Prior-finding closure

| Finding | Original replay and result | Disposition |
|---|---|---|
| State P2-1 | `module M {type A=null requires value s:A record R {x:A|Boolean default s}}` now returns strict status 0. Reversed arms, `optional[Text]`, `Text|Integer` and direct null pass. Incompatible null against `Text|Boolean` retains `E_TYPE`. | Closed, local |

## 2. Invariant analysis

Analyze/check/analyze retained provider identity and `E_MEMBER` in both orders. Text alias chains admitted `{}` while Integer aliases failed in both orders. Generic obligation and recursive collection tests passed. No durable mutation introduced.

## 3. Risks and next action

Merge the focused verdicts. Graph publication and Phase 5 exit remain separate.
