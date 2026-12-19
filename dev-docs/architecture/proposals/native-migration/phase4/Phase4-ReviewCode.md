# Phase 4 selected analysis — CODE-AXIS REVIEW

**Review object:** GARNS bd21a9c1b68b85357b4a1f1d18462a365270f354, `dev-docs/architecture/proposals/native-migration/phase4/result.gyld.py`, draft  
**Baseline:** GARNS 810ca1ecaf53aafada57817792f6509bfd694e1e, GWZ ca9751256a39e9fe426fb599cd96639d8029ed24. Both review HEADs verified unchanged before and after.  
**Date:** 2026-12-19  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — three local P2 findings.

---

## 0. Evidence base

Read workspace instructions, architecture README, application requirements, outcomes, Targets, bindings verdict, result, Git diff, `analysis.rs` 1–650, `analysis/{calls,coverage,naming}.rs`, `garns/selected.py` and selected tests. Prebuilt extension passed 10 selected and 21 library tests. In-memory probes below all returned exit 0 and both completion flags true. Append `create App as app build mainBuild {world app}` to each.

## Problem, requirement provenance, and scope

Owner requested Rust selected analysis and both generic bases. Targets and CompleteVsPassed prohibit verified failures. Privacy requires caller permissions. Corrections belong in the authorized Rust walk and tests. No dependency or infrastructure prerequisite identified. Python output stays separate. Drivers and external dependencies remain reference-only.

## 1. Findings

### [P2-1] Selected relation dependency disappears

`analysis.rs:418–445`, `coverage.rs:49–63`. `module D {public record R {id:Missing} public resource Rows of R {identity(id) supplied}} create D as d world App {query q() {select {d.Rows}}}` produces empty inventory. Traverse selected external owners or reject unsupported references. Assert blocked coverage and no proposals. With Text, require an inventory edge if supported.

### [P2-2] Executable lookup bypasses visibility

`analysis/calls.rs:359–387`. `module D {requires pure function f():Boolean private predicate bad()=f()} world App {create D as d operation run() {returns {d.bad()}}}` credits unauthorized usage. Enforce scheduler visibility before recording edges. Test private rejection and public success.

### [P2-3] View checking verifies names alone

`analysis/calls.rs:180–252`. `world App {record R {id:Text} source Rows of R {key(id)} view V of R {key(id) select {from Rows as r where Missing show id=r.id}} query q() {select {V}}}` succeeds. Independently reproduced with no filter and `key(bogus)` on V or Integer output field. Validate clauses, projection completeness, types and key preservation or reject unsupported shapes. Require blocked coverage for each, consistent with `tests/test_collections.py:58–70`.

## 2. Invariant analysis

Both generic forms rejected private inherited P with E_VISIBILITY. Target isolation, failed owned dependencies and no-clobber tests passed.

## 3. Risks and next action

Remediate together and rerun counterexamples before advancing.
