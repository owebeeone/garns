# DefaultArms — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/defaultarms.gyld.py` DRAFT and combined candidate at GARNS fbc6cc2a5ec63ca27289a0e1ec72d5119c3e29d3, GWZ 41a17247d875388ac8d6574d9d55c7e904f06899.  
**Baseline:** GARNS 6c27902, GWZ ae7fab7. Committed diffs and `git show HEAD:`. Both HEADs verified before and after.  
**Date:** 2026-12-23  
**Axis:** State retention and fail-closed admission. Independent, adversarial, read-only. Peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — both local P2 findings closed. No new findings.

## 0. Evidence base

Read workspace instructions, architecture index, DRAFT, both original reports, remediation plan, `defaults/arms.rs` 146–206 and `tests/test_default_arms.py` 1–68. Log `t` passed six tests. Ran 32 isolated installed-candidate cases through check → analyze → analyze → check.

## Problem, requirement provenance, and scope

Owner authorized exact union defaults and bounded blank text. Local Rust normalization and format-property filtering preserve alias equivalence and existing unsupported-format rejection. No new prerequisite or expansion into parser, dependencies, applications, SQL or production Python.

## 1. Prior-finding closure

| Finding | Result | Independent verification |
|---|---|---|
| State P2-1 | Closed | `max_bytes 1` rejects `"ab"` and `"é"` through required, optional and aliased intents. Bare-format blanks pass. |
| Code P2-1 | Closed | Direct and chained optional aliases accept blank and zero. Excess length and strict numeric boundary violations fail. |

## 2. Invariant analysis

All 128 results matched expected admission, with stable repeated diagnostics. Competing numeric carriers remained rejected. Exact decimals immediately below one passed. No persistence changes.

## 3. Risks and next action

Complete corpus and suite verification before landing. The application log was still incomplete during review.
