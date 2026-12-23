# Bodies — CODE-AXIS REVIEW

**Review object:** GWZ `8120036df260ed506b283bc75e0589d30a208bf3`, garns `21e3e4c7000ffcbbab1eb1ab221b3b6426d205a1`, Phase 6 `bodies.gyld.py` candidate  
**Baseline:** GWZ `3993ccf3ba46b5addafa017806bd4e419452a22a`, garns `45d04f5f3b0b1867e04911827b8e4f4cb58506a1` via `git show/diff`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — four P2 findings block.

---

## 0. Evidence base

Verified revisions and GWZ pins at both boundaries. Read workspace rules, architecture index, mandate, native delta and `library_protocols.rs`. Candidate wheel `parse_application_documents(...).check(True)` returned 0 without diagnostics for every counterexample below.

## Problem, requirement provenance, and scope

Owner authorized 38 historical checks with negative controls. Native resolution, synthetic tests, Gyld and pin suffice. Grammar, Python, applications, SQL, formatter and dependencies remain reference-only. No infrastructure prerequisites.

## 1. Findings

### [P2-1] Override comparison loses type identity

`library.rs:1402–1418` compares tokens. Resolve both signatures in their owning frames. Reject this incompatible override and accept matching aliases.

```garns
module A {public alias Data=Text; public replaceable policy P(k:Data):true}
module B inherits A {public alias Data=Integer; public override policy P(k:Data):true}
```

### [P2-2] Policy lookup drops parameters

`analysis/contracts.rs:79,112–115` resolves the outer context through a shadowing scalar. Consult locals first. Reject this and accept renamed `other`.

```garns
module A {public extern context Access {enabled:Boolean} public policy P(Access:Text):Access.enabled}
```

### [P2-3] Policy headers skip target classification

`library.rs:513–526` schedules only the operand. `module A[policy P:row(true)] {}` and `context(Integer)` pass complete without resource proof. Validate target category before application. Retain valid resource controls.

### [P2-4] Enqueued task key escapes validation

`analysis/effects.rs:319–331` checks payload only. Validate declared task keys against inputs or reject unsupported paths. Reject `absent` and accept `key`.

```garns
module A {requires task Send(key:Text) unique_active(absent)
public operation run(key:Text) {effects {let ticket=enqueue Send {key=input.key}} returns {ticket}}}
```

## 2. Invariant analysis

Unknown policy targets produced `E_NAME`. Scalar predicate receiver shadowing produced `E_TYPE`. Nested context evidence in source rows produced `E_COLLECTION_DATA`.

## 3. Risks and next action

Correct these resolver checks and rerun paired controls. Full regression results remain separate.
