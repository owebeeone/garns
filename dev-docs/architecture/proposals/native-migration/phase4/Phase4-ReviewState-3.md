# GARNS Phase 4 — STATE-AXIS REVIEW

**Review object:** GARNS `810ca1ecaf53aafada57817792f6509bfd694e1e..7675a97ea41704a8f9c37ad9f7dad33ac6d800c9`, DRAFT `dev-docs/architecture/proposals/native-migration/phase4/result.gyld.py`  
**Baseline:** GWZ `ac82224aaa1501cfe66b0dddfde22432c5abc2af`, GARNS `7675a97ea41704a8f9c37ad9f7dad33ac6d800c9`, verified before and after.  
**Date:** 19 December 2026  
**Axis:** State and failure containment. Independent, adversarial, read-only, peer blind. Filed verbatim by the lane owner.

**Verdict: GO** — no open findings.

## 0. Evidence base

Read `Phase4-RemPlan-2.md`, `git diff 8b0e2ce HEAD` for native code and selected tests, `analysis.rs:190–280,336–367,502–543,611–670`, and `analysis/calls.rs:20–82,182–235,325–350,404–418`. Rebuilt extension passed 17 selected and 21 library tests.

## Problem, requirement provenance, and scope

Owner authorized selected Rust analysis and generic fixes. Targets and CompleteVsPassed require failed dependencies to block completion and proposal publication. Local scheduler and validation changes address demonstrated failures within scope. No external dependency or Phase 5 prerequisite.

## 1. Closure

| Prior State finding | Independent result |
|---|---|
| P2-1 | Direct and mutual recursion return `E_COLLECTION_CYCLE`. Source-backed chain and two views sharing one source pass. |
| P2-2 | Owned `unique(missing)` returns `E_MEMBER`. Row-backed `unique(id) when Missing` returns `E_NATIVE_REPORT_UNSUPPORTED`. Static `unique(key)` and `unique(id)` pass. |

## 2. Invariant analysis

All six cycle and uniqueness probes produced identical reports across analyze/check/analyze. Failures returned exit 1 and blocked coverage. A valid external declared dependency remained unaccessed while the selected local resource received credit. Breaking the external row type blocked analysis. The removal regression confirms executable access schedules and checks its owner.

## 3. Risks and next action

Conditional uniqueness remains explicitly unsupported. Record this focused approval alongside the independent review before considering Phase 5.
