# Predicates — STATE-AXIS REVIEW

**Review object:** GARNS f8118ae0ceb0073d6835c4299450611a3dfdbdbd, GWZ c0e2fa565c3aa71794bf27cdd198d2a61977704f. DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/predicates.gyld.py`.  
**Baseline:** GARNS 16d47a0, GWZ 4df98e6, committed `git show` and `git diff`.  
**Date:** 2026-12-22  
**Axis:** Binding lifetime, dependent obligations and publication. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 defects block.

---

## 0. Evidence base

Verified HEADs before and after. Read workspace instructions, architecture index, review-loop skill, DRAFT, switch and strings records, prior State report, remediation plan, `library.rs` 395–463 and 1100–1260, `analysis/runtime.rs` 92–440 and tests 1–123. Ran isolated installed-wheel `clean/bin/python -I -B` snapshot probes.

## Problem, requirement provenance, and scope

Owner authorized correcting whole-library predicate checking after IsLong failed. DRAFT `bindings` requires concrete rechecks and preservation of applied arguments. Local Rust checker changes and tests suffice. Dependencies remain reference-only. No infrastructure prerequisites.

## Prior finding closure and changed range

Fresh replacement reviewer reran both original counterexamples.

| Finding | Original reproduction on corrected wheel |
|---|---|
| P2-1 | Direct intent parameter now E_TYPE 1:39 both modes. Text exits 0/3. Direct case closed, indirect path remains below. |
| P2-2 | Declared field now E_TYPE 1:37 both modes and both mixed orders. Text exits 0/3. Closed. |

`f5d9bf1..f8118ae` adds parameter observation, declaration traversal, formal and Boolean checks and regressions. The queue filter still loses intermediate owners. Operand reduction remains unchanged.

## 1. Findings

### [P2-3] Intermediate owners skipped

`library.rs` 1208–1218 discards parameter applications without their own requires clause. `module M {intent R[type T]:T requires $=="abc" intent Q[type U]:R[U] predicate P(x:Q[Integer])=true}` exits 0/3 with no applications. Replacing P with `record S {x:Q[Integer]}` schedules Q and R and reports E_TYPE 1:39. Queue intermediate validation carriers. Regress both modes and Text control.

### [P2-4] Declared operands lose carrier arguments

`runtime.rs` 113–125 reduces declared types to symbols. `module M {type A=list[Text] type B=list[Integer] predicate P(x:A)=true intent L:B requires P($)}` passes even strict checking without obligations. Preserve applied carrier terms through declared wrappers. Require E_ARGUMENT_KIND here and success for matching arguments.

## 2. Invariant analysis

IsLong strict check, analyze and repeated check exited zero. Graph JSON reimport preserved state. No new durable writes.

## 3. Risks and next action

Repair these local binding losses and repeat focused review. Switch remains separately gated.
