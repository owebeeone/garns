# ScalarDefaults — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/scalardefaults.gyld.py`, GARNS e308afef9bc34e5e2b5699a9dbe278754a8de1d2, GWZ a69a8797261a6bb74e952a974938daf1789cb257  
**Baseline:** GARNS e1506fd, GWZ 183b9a0. Reviewed committed remediation diffs since 7c62682 and c25b643. Both heads verified before and after.  
**Date:** 2026-12-22 AEDT  
**Axis:** State integrity and fail-closed behavior. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by lane owner.

**Verdict: GO** — zero blocking findings for this local correction.

## 0. Evidence base

Read `ScalarDefaults-RemPlan.md`, prior reports, draft, `analysis/defaults.rs` 5–21 and 98–105, `calls.rs` 291–302 and `test_scalar_defaults.py` 57–69. Isolated installed-wheel `runpy` passed all six tests. Logs showed 224 installed and 1,204 unit passes. Inspected Rust results and corpus counts. Reader summary was pending.

## Problem, requirement provenance, and scope

Owner-directed compiler parity fixes cover rejected stored defaults. The prior candidate stopped after one optional layer. Shared resolver traversal addresses this locally while preserving exact matches and existing null handling. Tests, evidence and managed pins stay within scope. No new prerequisites or parser, dependency, SQL or expectation edits.

## 1. Closure table

| Prior item | Replay | Status |
|---|---|---|
| State nested optional observation and Code P2-1 | Double optional `I:Text` accepted `"ok"`, required `Text`, optional `I` and null in check and analysis. Wrong carriers and distinct intents failed. | Closed |

## 2. Invariant analysis

Triple wrappers and transparent aliases accepted compatible inputs. Excess input optionality failed. Reversing mixed generic instantiation order preserved the type error. Repeated checks retained pending obligations. No durable writes introduced.

## 3. Risks and next action

`type A=optional[Text]` still rejects `"ok"` even without intents. Track declared-type behavior separately. Accept the local correction while keeping corpus parity gates open.
