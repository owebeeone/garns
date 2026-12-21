# RecordRules — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/recordrules.gyld.py`, GARNS 31af456f49f017ab88cebe9477fa570c41b0fce8, GWZ 85467bef2a9f95d94565cc707205dae0eec29696  
**Baseline:** GARNS db71221, GWZ 41629f9. Focused committed diff since GARNS 85f12b2.  
**Date:** 2026-12-22  
**Axis:** Fail-closed checking and binding state. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2 remains. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after. Read `RecordRules-RemPlan.md`, changed `runtime.rs` and tests. Installed log reports 209 passes. Executed all eight focused tests successfully and independently replayed synthetic snapshots.

## Problem, requirement provenance, and scope

Owner-directed scalar parity requires checking complete conditions. Remediation stays within authorized Rust validation, tests and evidence. Existing grammar supplies sufficient information. No external prerequisites.

## 1. Findings

### [P2-1] Token-only comparison tails still escape checking

`runtime.rs` 545–553 counts operand nodes. Grammar line 201 permits `is immutable` without another operand. With `record R {a:Integer rule:a == a is immutable}`, strict check, selected analysis and repeated check all return zero. So do `a >= 1 is immutable` and `a is immutable == a`, although `a is immutable` alone fails. This silently certifies unsupported conditions. Require exactly one supported binary operator and two operands before either comparison path. Regress all three with valid binary controls.

## 2. Invariant analysis

| Prior finding | Replay and disposition |
|---|---|
| P2-1 | Original missing, unequal and membership tails fail correctly. Token-only variant remains open. |
| P2-2 | Closed. Bare/grouped payload equality succeeds. Distinct intents and sibling leakage fail. |
| P2-3 | Closed. Both optional spellings yield ordinary/strict 0/3 open and Integer, 1/1 Text and mixed orders. |

## 3. Risks and next action

Correct comparison shape locally and repeat focused review. No architectural change needed.
