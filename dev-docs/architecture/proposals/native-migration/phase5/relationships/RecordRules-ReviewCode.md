# RecordRules — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/recordrules.gyld.py`, 22 December 2026  
**Baseline:** GWZ 41629f9 → 6d74481e3d340f2c23f23eba71427eed32db854a, GARNS db71221 → 85f12b2e49a4c6f74a2adbd138cc0606892d2d48, committed diffs.  
**Date:** 22 December 2026  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Peer-blind parallel review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Verified both heads before and after. Read workspace instructions, architecture index, review-loop guidance, DRAFT and parityverdict, `rows.rs` 9–94, `runtime.rs` 94–132 and 250–616, grammar comparison production and `test_record_rules.py` 1–61. Ran installed isolated Python snapshot probes using the test’s App wrapper in check and analyze.

## Problem, requirement provenance, and scope

Owner-directed Python parity addresses rejected scalar record bounds. The DRAFT preserves rejection of mismatches and missing fields while permitting guarded payloads. Rust checking, synthetic tests and records suffice. No dependency, parser, SQL or graph prerequisite.

## 1. Findings

### [P2-1] Comparison chains bypass validation

`runtime.rs` 537–558 consumes two fields whenever any operator is equality. Lines 578–585 otherwise inspect only the first operator. With `b:Integer s:Text`, `b == b == missing`, `b == b == s` and `s == "test" < "hi"` all exit zero in both modes. Validate every operand/operator or reject unsupported chains. Require all three regressions to fail.

### [P2-2] Direct equality ignores guarded payload

`runtime.rs` 544–548 bypasses locals. With `a:optional Integer b:Integer`, `absent(a) or a == b` fails both modes while `a == b+0` under that guard passes. Compare guarded payload terms preserving intent identity. Test grouped equality and inequality, plus mismatched intents.

## 2. Invariant analysis

Guarded ordering succeeded. Resource dispatch stayed isolated.

## 3. Risks and next action

Repair locally and rerun both modes. Publication remains separate.
