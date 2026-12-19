# GARNS Phase 4 — STATE-AXIS REVIEW

**Review object:** GARNS `810ca1ecaf53aafada57817792f6509bfd694e1e..bd21a9c1b68b85357b4a1f1d18462a365270f354`, DRAFT `dev-docs/architecture/proposals/native-migration/phase4/result.gyld.py`  
**Baseline:** GWZ `ca9751256a39e9fe426fb599cd96639d8029ed24`, GARNS `bd21a9c1b68b85357b4a1f1d18462a365270f354`, verified before and after.  
**Date:** 19 December 2026  
**Axis:** State and failure containment. Independent, adversarial, read-only. Peer blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — five local P2 findings.

---

## 0. Evidence base

Read workspace instructions, architecture index, application requirements, outcomes, Targets, binding verdict, candidate, Git diff, `analysis.rs:29–650`, sibling modules, writer and selected CLI. Prebuilt extension passed 10 selected and 21 library tests. In-memory probes below used `tests.test_native_selected.selected`, wrapping world contents in `world App {...}` plus `ROOT` unless specified.

## Problem, requirement provenance, and scope

Owner authorized Rust selected analysis and both generic fixes, Python output, tests and evidence. Targets and Privacy require checked dependencies and caller permissions. Unsupported work must fail closed. Existing native routes suffice. No external changes, independent Python verification or Phase 5 prerequisite needed.

## 1. Findings

### [P2-1] Executable lookup bypasses privacy

`analysis/calls.rs:359–386` directly indexes members. Prefix `module D {private predicate hidden()=test() requires pure function test():Boolean}` and use `create D as d operation run(){returns {d.hidden()}}`. Exit 0 credits unauthorized access. Resolve with caller permissions. Test private rejection and public success.

### [P2-2] Argument names ignored

`calls.rs:444–456` binds ordinary arguments positionally. Prefix `module D {requires pure function f(x:Text):Text}` and use `create D as d operation run(){returns {d.f(bad="x")}}`. Exit 0 credits invalid invocation. Bind by name and test unknown, duplicate and reordered arguments.

### [P2-3] View clauses skipped

`calls.rs:180–252` accepts `record R {id:Text} source Rows of R {key(id)} view V of R {key(id) depends {Missing} select {from Rows as r show id=r.id}} query q(){select {V}}`. Exit 0, complete coverage. Replacing dependency with `where Missing` inside selection also passes. Check or reject unhandled clauses and assert both block coverage.

### [P2-4] Owned resource rules skipped

`analysis.rs:502–539` accepts `resource Rows {identity Text rule:Missing} query q(){select {Rows}}` with complete coverage. Validate or reject unchecked resource members and regression-test blocked output.

### [P2-5] Invalid strings become absent values

`analysis/naming.rs:12–14,331–339` accepts the test’s resolved mapping with column value `"\uD800"`. Both `naming_valid` and `writable` are true, yet rendering produces illegal `= none`. Distinguish decoding errors from explicit absence. Test rejection and successful proposal reparse.

## 2. Invariant analysis

Both generic bases repeatedly rejected private `P` with `E_VISIBILITY` across check/analyze/check. Existing writer uses atomic create-if-absent per file. No multi-file transaction assumed.

## 3. Risks and next action

Remediate together and rerun these counterexamples before advancing.
