# RecordRules — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/recordrules.gyld.py`, 22 December 2026  
**Baseline:** GWZ 41629f9 → 85467bef2a9f95d94565cc707205dae0eec29696, GARNS db71221 → 31af456f49f017ab88cebe9477fa570c41b0fce8, committed diffs.  
**Date:** 22 December 2026  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Peer-blind parallel review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2 remains. I pre-commit to GO on closure as specified.

## 0. Evidence base

Verified both heads before and after. Read DRAFT, parityverdict, remediation plan, `85f12b2..HEAD` checker and test changes, `grammar.lark` line 201. All eight installed snapshot tests passed via runpy. Repeated original and adjacent probes in check and analyze.

## Problem, requirement provenance, and scope

Owner-directed scalar record parity requires Rust to preserve mismatch rejection. The remediation plan explicitly rejects comparison chains. Local checker and synthetic test changes suffice. No parser, SQL, graph or dependency prerequisite.

## 1. Findings

### [P2-1] Comparison chains still bypass validation

`runtime.rs` 545–555 checks operand-node count. Grammar line 201 permits repeated `is immutable` without an additional operand. With `b:Integer`, `b is immutable` fails, yet `b is immutable == b`, `b == b is immutable`, and `b >= 1 is immutable` all exit zero in both modes. Direct and scalar comparisons silently ignore unsupported operators. Require exactly one supported binary operator token alongside two operands before either branch. Reject all three examples in both modes.

## 2. Invariant analysis

| Prior finding | Closure |
|---|---|
| P2-1 | Partial. Original missing, mismatched and mixed ordering tails now fail. Token-only tails bypass protection. |
| P2-2 | Closed. Guarded bare and grouped comparisons pass. Intent mismatch and sibling leakage fail. |
| State P2-3 | Open optional regression tests passed, including strict and concrete bindings. |

## 3. Risks and next action

Repair operator validation locally and rerun the probes. Graph publication remains separate.
