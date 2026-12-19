# GARNS Phase 3 — STATE-AXIS REVIEW

**Review object:** 0457fdd..3ff2fd3, 14 files, draft phase3/result.gyld.py  
**Baseline:** GWZ a28b8b9148b6454271e464fd7e0c4ade1c934845, GARNS 3ff2fd36209032c36036ec5efe1baeeb610b11e9, unchanged before/after.  
**Date:** 2026-12-19  
**Axis:** State, independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — four P2 findings.

## 0. Evidence base

Read workspace instructions, architecture index, application/outcomes, migration Library, inventory, Phase 2 verdict and candidate. Inspected Git diff, library.rs 1–769, CLI and tests. Both allowed suites passed (10+1). Reproductions below use prebuilt native `parse_application_documents([("main",source)]).check(True)`.

## Problem, requirement provenance, and scope

Owner requested native whole-library validation and reopen detection. Existing graph publication misses unused definitions. Local checker, CLI and tests fit authorization. No external dependency, driver or infrastructure changes required. Library and CompleteVsPassed prohibit false success.

## 1. Findings

### [P2-1] Pending bases disappear

library.rs 617–619 returns before recording obligations. `module A[type T] {} module B[module D] inherits A[D.Bad] {}` exits 0 complete. Retain symbolic dependency and assert strict exit 3.

### [P2-2] Applied traversal stops early

library.rs 734–757 queues immediate members only. `module M[module D] {public record R {id:D.Bad}} module X {} create M[X] as a` passes pending. Traverse nested declarations under bindings and assert E_MEMBER, exit 1.

### [P2-3] Body requirements skipped

library.rs 215–234 ignores `module M {require module Missing == Other}`. Strict exits 0 complete. Schedule requirement operands and assert unresolved-name rejection.

### [P2-4] Protected access loses ancestry

reference/members.rs 121–143 grants immediate access only. `module A {protected type T=Text} module B inherits A {} module C inherits B {public type X=T}` fails E_VISIBILITY contrary to resolver.py 600–631. Preserve transitive derivation and test external denial in both orders.

## 2. Invariant analysis

Snapshot reuse and FIFO controls passed. No durable publication.

## 3. Risks and next action

Repair and rerun adversarial probes before advancing.
