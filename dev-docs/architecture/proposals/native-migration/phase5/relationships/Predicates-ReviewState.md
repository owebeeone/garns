# Predicates — STATE-AXIS REVIEW

**Review object:** GARNS f5d9bf1283cefe18cf0862266801af07ad459e88, GWZ 326d65863e8923711583132c5c3ac4898912cce2. DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/predicates.gyld.py`, 2026-12-22.  
**Baseline:** GARNS 16d47a0921c0a435bcb4c7c3fbbd844f3d5d6ca4, GWZ 4df98e69e675bd96c3eaa7384ea7abc5f0370027, committed `git diff` and `git show`.  
**Date:** 2026-12-22  
**Axis:** Binding lifetime, obligations and publication. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block.

---

## 0. Evidence base

Verified both HEADs before and after. Read workspace instructions, architecture index, review-loop skill, DRAFT, adjacent switch and strings records, full GARNS diff including tests 1–81, `library.rs` 380–610 and 896–1156, `analysis/runtime.rs` 125–420 and `analysis/calls.rs` 45–116. Ran isolated candidate wheel `clean/bin/python -I -B` snapshot probes.

## Problem, requirement provenance, and scope

Owner authorized correcting whole-library predicate checking. `switch.gyld.py` documents the IsLong discrepancy. Reusing Rust runtime checking addresses it locally. DRAFT bindings require concrete rechecks. Rust checker, tests and records suffice for this review. External dependencies remain reference-only. No infrastructure prerequisite established.

## 1. Findings

### [P2-1] Predicate parameters bypass application scheduling

`runtime.rs` 173–187 consumes `calls.rs` 85–112 terms without `library.rs` 1124–1155 scheduling. `module M {intent R[type T]:T requires $=="abc" predicate P(x:R[Integer])=true}` passes ordinary check. Strict returns 3. Replacing the predicate with `record S {x:R[Integer]}` correctly reports E_TYPE at 1:39. Queue concrete parameter applications in their bound environments. Test both modes, Integer failure and Text success retaining the open obligation.

### [P2-2] Transparent type applications lose the validation environment

`library.rs` 906, 1124–1155 only schedules published applications of the resulting term. `module M {type R[type T]=T requires $=="abc" record S {x:R[Integer]}}` reports Integer target, empty template applications and ordinary success despite invalid comparison. Preserve and check the applied type owner before target reduction or fail closed. Regress Integer and Text in both orders.

## 2. Invariant analysis

IsLong strict check, analyze and repeated check returned zero. Graph reimport preserved state. Duplicate parameters and invalid defaults failed. No durable writes introduced.

## 3. Risks and next action

Repair both lost binding paths and rerun focused review. Switch remains separately gated.
