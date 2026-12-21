# HostDefaults — STATE-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/native-migration/phase5/relationships/hostdefaults.gyld.py`, DRAFT, GARNS `16ce20d5e6eef13abec4266c997ab3d3226fa3ca`, GWZ `8aab990fdaaa70c616fe781a151b0a71a015852f`.  
**Baseline:** GARNS `59938dc`, GWZ `a0db13d`. Reviewed committed remediation diffs from `7ebef57` and `c77d21d`. Both heads unchanged at start and finish.  
**Date:** 2026-12-22  
**Axis:** State. Independent, adversarial, read-only and peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — one local State P2 closed. No new findings.

## 0. Evidence base

Read `HostDefaults-RemPlan.md`, `calls.rs` lines 281–321, 776–797 and 879–906, `runtime.rs` lines 331–354 and `test_host_defaults.py` lines 1–90. Ran all nine focused tests successfully via installed isolated release Python. Installed suite log reports 218 passes.

## Problem, requirement provenance, and scope

Owner-directed shared compiler parity covers host defaults and scalar record rules. Both resolved applied intent carriers against the wrong scope. The one-line record-rule correction uses the existing member scope and bound frame. Retaining unresolved supplied values repairs false completeness locally. No parser, dependency, SQL, historical expectation or graph changes required.

## 1. Closure

| Finding | Disposition | Direct verification |
|---|---|---|
| State P2-1 | Closed | Original `M[type T,value V:T]` with `f(V)` and named `f(x=V)` each retained one obligation. Ordinary, strict, ordinary returned 0/3/0. `M[Integer,1]` failed with `E_CONSTANT_OPERAND_TYPE`. `M[Text,"a"]` passed ordinary checking. |

## 2. Invariant analysis

Optional and direct `I[T]` remained pending under open bindings despite a shadowing outer `U=Text`. Integer failed and Text passed on application. Record-rule controls passed library and selected checks. No durable mutation boundary changed.

## 3. Risks and next action

`reader4` was unavailable during review. Merge focused verdicts independently of outstanding corpus and Phase 5 gates.
