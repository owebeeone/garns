# Predicates — CODE-AXIS REVIEW

**Review object:** GWZ `326d65863e8923711583132c5c3ac4898912cce2`, GARNS `f5d9bf1283cefe18cf0862266801af07ad459e88`, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/predicates.gyld.py`  
**Baseline:** GWZ `4df98e69e675bd96c3eaa7384ea7abc5f0370027`, GARNS `16d47a0921c0a435bcb4c7c3fbbd844f3d5d6ca4`, committed blobs via `git show` and `git diff`  
**Date:** 2026-12-22 AEDT  
**Axis:** Code, call paths and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on a revision that resolves P2-1 and P2-2 as specified.

---

## 0. Evidence base

Verified both HEADs unchanged at start and end. Read workspace instructions, architecture index, review-loop, DRAFT, adjacent Switch reproductions and Strings boundary, complete member diff, `library.rs` 370–599, `analysis/runtime.rs` 89–416 and `tests/test_library_predicates.py` 1–81. Ran isolated `clean/bin/python -I -B` candidate-wheel probes using parsed snapshots and `check(True)`.

## Problem, requirement provenance, and scope

The owner requested fixing whole-library predicate checking after IsLong failed despite successful selected analysis. Reusing runtime typing locally addresses that failure within authorized Rust checker, tests and evidence. No dependency or infrastructure changes needed. Broader Switch and Retirement remain separate.

## 1. Findings

### [P2-1] Type formals masquerade as Boolean values

`analysis/runtime.rs` 365–370 uses any formal’s constraint as its runtime value type. `module M[type T:Boolean] {predicate P()=T} export create M[Boolean] as ok` passes complete, although substituting `Boolean` directly as the predicate body gives `E_TYPE`. The checker must distinguish type parameters from values. Reject non-value formals here. Regress both open and instantiated forms and preserve `value T:Boolean` bound to `true`.

### [P2-2] Scheduled requirements admit type declarations

`library.rs` 582–591 checks only `Term::Constant`. `world App {intent L:Text requires Text} create App as app build mainBuild {world app}` passes complete while `analyze('main')` rejects `Text` at column 35 with `E_TYPE`. Reject concrete type terms as Boolean requirements in library mode. Regress this example and preserve valid Boolean constants and dependent obligations.

## 2. Invariant analysis

Duplicate parameters, invalid defaults, mismatched direct calls and concrete Integer substitution against a Text comparison all failed as expected.

## 3. Risks and next action

Remediate both checker paths together and rerun focused review. Bare validator invocation policy remains deferred.
