# GARNS Phase 3 third correction — STATE-AXIS REVIEW

**Review object:** GARNS e0243e1..a9cd069, draft phase3/result.gyld.py  
**Baseline:** GWZ 407bc77ea076e8ea422162f4315393cfda405628 and GARNS a9cd06962d0aadafa1cce08393da52475373d7c8 verified unchanged before and after.  
**Date:** 2026-12-19  
**Axis:** State. Independent, adversarial, read-only, peer-blind.

**Verdict: NO-GO** — one P2 finding.

## 0. Evidence base

Read Phase3-RemPlan-3.md and correction diff. Updated p3 extension passed 19 library tests and one reopen test. Replayed snapshots with strict, ordinary and strict checks.

| Prior State finding | Closure |
|---|---|
| P2-1 through P2-6 | Existing regressions passed |
| P2-7 | Closed. Named and unnamed missing shared targets fail E_NAME, exit 1 |
| P2-8 | Closed. Adoption fails E_NATIVE_REPORT_UNSUPPORTED at column 11, exit 1 |

## Problem, requirement provenance, and scope

Owner’s Library gate requires correct bound inheritance and visibility. Existing scheduler resolves selected bases. No external prerequisite or broader implementation authority.

## 1. Findings

### [P2-9] Protected derivation discards concrete bindings

`native/engine/src/reference/members.rs:107–110` evaluates ancestry with `db.empty()` while inherited lookup selects under the bound environment. Reproduce with `parse_application_documents([("main",source)]).check(True)`:

```garns
module A[type T] {protected type P=Integer} specialize module A[Text] {protected type P=Text} module B[type U] inherits A[U] {public type X=P} create B[Text] as b
```

Legitimate derived access fails E_VISIBILITY at 1:141. Integer alone and public visibility pass. Text fails in both creation orders. Preserve bound ancestry through protected checks. Assert both applications succeed with correct types and outsiders remain denied. Local correctness defect.

## 2. Invariant analysis

Generic shared obligations retained strict 3 versus ordinary 0. Concrete sharing passed complete. Caller authorization still diverges from selected ownership.

## 3. Risks and next action

Hold Phase 3 and return the unresolved binding defect for owner disposition at the remediation cap.
