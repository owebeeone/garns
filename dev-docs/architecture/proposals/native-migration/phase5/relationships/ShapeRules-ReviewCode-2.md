# ShapeRules — CODE-AXIS RE-REVIEW

**Review object:** DRAFT `relationships/shaperules.gyld.py`, GARNS 2cc51b1bce466dff34c69072647e8fa02bd5c241, GWZ f983dedd535069523f583b424c453382be719689.  
**Baseline:** GARNS 63bdce4, GWZ 7da97a8. Remediation diff from GARNS 887c76d.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — zero open findings.

## 0. Evidence base

Verified both HEADs before and after. Inspected committed remediation, `ShapeRules-RemPlan.md`, `tests/test_shape_rules.py`, `tests/test_test_groups.py`, and `tools/run_tests.py` corpus routing. `shapes2/t` passed nine tests. `groups` passed ten and eight. Replayed isolated installed-wheel probes with repeated checks and selected analysis.

## Problem, requirement provenance, and scope

Owner requires inverse consistency and rejection of malformed matching record defaults. Local Rust checks and regressions address both. The translation gate exposed a stale corpus test. Requiring exactly both corpus classes and excluding both from unit discovery repairs verification without changing runner behavior. Parser, dependencies, application, host and SQL remain untouched.

## 1. Closure

| Finding | Evidence | Result |
|---|---|---|
| Code P2-1, local | `analysis.rs:929–962` shares block extraction. Original `use Integer as x {inverse items}` produced `E_INVERSE_ROLE` four times. `use identity[Rows] as x {inverse items}` stayed clean. `test_block_role` passed. | Closed |

## 2. Invariant analysis

Zero failed direct `Positive` and both `Positive`/`Text` union orders with `E_CONSTRAINT`. A viable `Integer` alternative admitted zero consistently. Generic-role regressions passed.

## 3. Risks and next action

Merge focused verdicts. Full-suite and broader Phase 5 acceptance remain separate.
