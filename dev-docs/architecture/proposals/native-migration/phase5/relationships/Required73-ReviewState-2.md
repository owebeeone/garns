# Required73 — STATE-AXIS REVIEW 2

**Review object:** `phase5/relationships/required73.gyld.py`, DRAFT, GARNS `4690688531f917e13cf1d0729f20386104f9ab7f`, GWZ `d3808ba6f7e6cff6ac25bd1706a7f605d099e00e`  
**Baseline:** GARNS `60a822d`, GWZ `900ee22`, committed diffs.  
**Date:** 2026-12-22  
**Axis:** Selected state and graph recovery. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero blocking findings.

## 0. Evidence base

Verified both HEADs before and after. Reviewed Required73, Delta73, joint remediation, `query.rs` 340–379, `grammar.lark` 96–111 and `test_runtime_repairs.py` 87–109. Focused log reports seven passes. Ran installed release candidate synthetic probes.

## Problem, requirement provenance, and scope

Owner-approved G1/D1 addresses required identity equality. Descendant text scanning confused policy names with field modifiers. Local Rust token inspection preserves existing grammar and graph transport. Tests, records and managed metadata remain authorized. No external prerequisites.

## 1. Closure table

| Prior issue | State evidence | Result |
|---|---|---|
| Code P2-1, local | Both spellings with `deletion policy.optional` passed terminal equality, traversal and byte-identical graph recovery | Reproduced correction |
| State | No previous blockers | Clear |

## 2. Invariant analysis

Direct `optional` before or after deletion blocked traversal for both spellings and rejected shorthand equality. Repeated check/analyze/check accepted the same generic provider and rejected its identically bound sibling. No durable writes introduced.

## 3. Risks and next action

Explicit `identity[Rows]` with an optional modifier still accepts terminal equality through unchanged operand handling. Track separately alongside ordering. Continue aggregate verification.
