# Predicates — CODE-AXIS REVIEW

**Review object:** GWZ `c0e2fa565c3aa71794bf27cdd198d2a61977704f`, GARNS `f8118ae0ceb0073d6835c4299450611a3dfdbdbd`, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/predicates.gyld.py`  
**Baseline:** GWZ `4df98e6`, GARNS `16d47a0`, committed blobs via `git show` and `git diff`  
**Date:** 2026-12-22 AEDT  
**Axis:** Code, call paths and compatibility. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two new P2 findings block.

---

## 0. Evidence base

Verified both HEADs unchanged at start and end. Read workspace instructions, architecture index, review-loop guidance, DRAFT, adjacent Switch and Strings records, prior Code report and remediation plan, `library.rs` 420–754, `analysis/runtime.rs` 1–444 and `tests/test_library_predicates.py` 1–123. Ran isolated installed-wheel `clean/bin/python -I -B` snapshot probes.

### Prior finding closure

| Prior ID | Result |
|---|---|
| P2-1 | Closed. Original `M[Boolean]` and open `type T:Boolean` both returned `E_TYPE` column 41. Value formal bound to true passed. |
| P2-2 | Closed. Original `requires Text` returned `E_TYPE` column 35 in both check modes and selected analysis. |

### Changed range

`f5d9bf1..f8118ae` adds formal-kind checks, scheduled requirement filtering and traversal of declared references and nested applications from parameter and ordinary jobs. Traversal repairs concrete validation scheduling independently of operand comparison.

## Problem, requirement provenance, and scope

The owner requested whole-library predicate checking after IsLong failed. IsLong now passes both modes and analysis. Both remaining failures violate the DRAFT’s Boolean and applied-argument contracts. Local Rust checker corrections and tests fit authorization. No infrastructure, dependency or broader redesign prerequisite established.

## 1. Findings

### [P2-3] Grouping bypasses value-formal typing

`runtime.rs` 155–171 and `library.rs` 592–594. `module M[value N:Integer] {type R=Text requires (N)}` passes complete. Removing parentheses gives `E_TYPE`. The single-token dispatch sends grouped references to a scheduler check accepting any value domain. Check the formal’s declared type through grouping. Regress both spellings with Integer rejected and Boolean accepted.

### [P2-4] Declared carriers lose applied arguments

`runtime.rs` 113–125 and `library.rs` 708–730. `module M {type A=list[Text] type B=list[Integer] predicate P(x:A)=true predicate Q(x:B)=P(x)}` passes complete. `row` strips the declaration and reduces both carriers to `list`, then `Known` compares symbols alone. Preserve applied carrier terms through declared wrappers. Require `E_ARGUMENT_KIND` here and success for `Q(x:A)`.

## 2. Invariant analysis

Direct distinct intent applications were rejected. Nested invalid validator applications produced `E_TYPE`.

## 3. Risks and next action

Both defects are local. Correct both routes in the remaining bounded remediation round and rerun independent review.
