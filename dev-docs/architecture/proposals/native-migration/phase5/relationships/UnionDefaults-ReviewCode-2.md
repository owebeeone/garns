# UnionDefaults — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/uniondefaults.gyld.py`, GARNS 8acaebd5c4dd74e4c625113f129395f09cfe3823, GWZ 74a93fa4172638b2acbd77f18a4c4a2ea65b8071  
**Baseline:** GARNS 4e54cdd, GWZ 084854b. Focused committed diff since d4acd93.  
**Date:** 2026-12-22  
**Axis:** Code and compatibility. Independent, adversarial, read-only. No parallel review evidence used. Filed verbatim by the lane owner.

**Verdict: GO** — both local P2 findings closed. No new blockers.

## 0. Evidence base

Both HEADs matched at entry and exit. Read the prior verdict, DRAFT, remediation plan, `defaults.rs` changes at lines 4–10, 75–81, 142–193 and 276–295, and tests 69–86. Installed candidate passed all eight union tests via runpy. Independently replayed 15 synthetic worlds through strict check, selected analyze and repeated check.

## Problem, requirement provenance, and scope

The owner requested stored union default support after 42 qualified-enum failures. The remediation preserves exact declared alternatives and compares object keys semantically within existing Rust admission. Both fixes address demonstrated failures using the existing session store. No additional prerequisites, parser, SQL, dependency, schema or historical expectation changes.

## 1. Closure table

| Finding | Original replay and controls | Result |
|---|---|---|
| P2-1 | Required null against `null\|Text` and `A=Text\|Integer` against `A\|Boolean` pass. Named null, optional and nested unions pass in both orders. Integer against nullable Text and partial union overlap retain E_TYPE. | Closed |
| P2-2 | Empty `object[A,Integer]` with `A=Text` passes. Direct Text and chained aliases pass with reversed arms. Integer and aliased Integer retain E_CONSTRAINT. | Closed |

## 2. Invariant analysis

Declared-term membership preserves whole arms without changing ordered literal traversal. Provider mismatch, missing member, recursive collection and dependent-arm regressions passed.

## 3. Risks and next action

Accept the focused correction. Graph publication and the 26 failing application assertions remain separate Phase 5 work.
