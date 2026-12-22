# Runtime948 — STATE-AXIS REVIEW

**Review object:** `relationships/runtime948.gyld.py` DRAFT, GARNS ebc85eed1d331a12386232a0d527a623287b4461, GWZ aeca86492eda59720628284e0496f69929fd3251  
**Baseline:** GARNS 5ca8c15, GWZ fd66b11, committed diffs.  
**Date:** 2026-12-22  
**Axis:** Fail-closed validation and restoration. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on resolving both as specified.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, committed architecture index, parity948, parity948runtime, repair948, repair948verdict, draft, native diff and `tests/test_runtime_repairs.py`. Focused log passed five tests. Probed isolated release wheel in memory.

## Problem, requirement provenance, and scope

Owner-approved parity948 targets missed validators, marker inventory and required relationship traversal. Existing resolver and importer suffice. Tests, records and managed lock fit scope. Parser, dependencies, applications and SQL remain reference-only.

## 1. Findings

### [P2-1] Validation compares labels

`analysis/calls.rs:128–131,1090–1111` accepts `record Boolean {x:Text} requires pure function test(x:Text):Boolean predicate X(v:Text) = test(v)` in both modes. Renaming the record and result to `Other` yields E_TYPE. Context validators likewise accept the record. Compare resolved builtin Boolean identity. Regress both modes and callable forms with shadowed and genuine Boolean.

### [P2-2] Restored hop type contradicts field

`import.rs:2323–2335` accepts and reserializes `test_projection`’s `.parent` postfix with `result_type` copied from the Text projection despite `identity[Rows]`. Reject inconsistent hop types. Regress this mutation and intact roundtrip.

## 2. Invariant analysis

Alias collisions and optional Boolean results failed closed. No filesystem transition changed.

## 3. Risks and next action

Remediate together and rerun focused review. Whole-phase readiness remains open.
