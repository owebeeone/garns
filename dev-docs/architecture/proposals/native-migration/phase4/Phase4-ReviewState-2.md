# GARNS Phase 4 — STATE-AXIS REVIEW

**Review object:** GARNS `810ca1ecaf53aafada57817792f6509bfd694e1e..8b0e2ce97be49dd0d8ea03aa5b2b53a8d1661339`, DRAFT `dev-docs/architecture/proposals/native-migration/phase4/result.gyld.py`  
**Baseline:** GWZ `a43709170fb29238a9d4749e6e8574022deca6a4`, GARNS `8b0e2ce97be49dd0d8ea03aa5b2b53a8d1661339`, verified before and after.  
**Date:** 19 December 2026  
**Axis:** State and failure containment. Independent, adversarial, read-only, peer blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings.

## 0. Evidence base

Read workspace instructions, architecture index, requirements, outcomes, Targets, bindings verdict, candidate, prior State report, remediation and `git diff bd21a9c HEAD`. Prebuilt extension passed 14 selected and 21 library tests.

## Problem, requirement provenance, and scope

Owner authorized Rust selected analysis and generic fixes. Targets and CompleteVsPassed require failed dependencies to block completion. Local Rust checks suffice. External dependencies remain reference-only. No Phase 5 prerequisite.

## 1. Findings

Each probe wraps the body in `world App {...}` followed by test `ROOT`. Both returned exit 0, complete and coverage_complete true, before and after `check()`.

### [P2-1] View cycles receive coverage

`analysis/calls.rs:229`, `analysis.rs:213–216` enqueue dependencies but visited suppression hides cycles. Use `record R {id:Text} view V of R {key(id) select {from V as r show id=r.id}} query q(){select {V}}`. Two mutually dependent views also pass. Detect active cycles and test both for blocked coverage (`tests/test_collections.py:140–143`).

### [P2-2] Unique clauses bypass validation

`analysis.rs:339,601–636` accepts `resource Rows {identity Text unique(missing)} query q(){select {Rows}}`. Row-backed `unique(id) when Missing` also passes. Validate paths and guards or reject unsupported clauses (`semantics.py:931–941`). Test both block proposals and coverage.

## 2. Invariant analysis

|Prior State|Closure|
|---|---|
|P2-1/2|Privacy and named binding closed|
|P2-3|Filters and dependencies closed, cycle above|
|P2-4|Rule rejected, uniqueness above|
|P2-5|Malformed scalar rejected|
|Owner|Two-level inheritance preserved separate access|

## 3. Risks and next action

Correct both locally and rerun focused review before advancing.
