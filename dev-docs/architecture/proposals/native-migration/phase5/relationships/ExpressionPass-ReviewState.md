# ExpressionPass — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/expressionpass.gyld.py` DRAFT and implementation at GARNS `8a35115fcf7f5a6de483393154968616b5564c5d`, GWZ `96029d0c6bd98b37c18f828e056aba8b71a0b90f`.  
**Baseline:** GARNS `d1abc80`, GWZ `82068d9`, via `git diff` and committed README. Both heads verified unchanged before and after.  
**Date:** 2026-12-23  
**Axis:** Retained facts and fail-closed publication. Independent, adversarial, read-only and peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read both instructions, architecture index, Expression78, ExpressionRulings, draft, native and translation diffs, `tests/test_expression_rules.py` 1–87, `t` (seven passing), `au`, `hist`, `scan`, `final` excerpts. Probed installed candidate in memory.

## Problem, requirement provenance, and scope

Owner authorized typed expression corrections for 78 diagnostic occurrences and targeted translations. Native checker, publication guard, tests and four translated files with pins fit that scope. No additional dependency or infrastructure prerequisite.

## 1. Findings

### [P2-1] Pure calls lose declared field identity

`analysis/runtime.rs:478–483, 611–638, 954–962, 1165–1172` reduces fields to carriers before argument assignment. In the test wrapper use `intent A:Text requires length($)>0 requires pure function ok(x:A):Boolean record R {x:A rule:ok(x)}`. Check/analyze/check reject with `E_COLLECTION_TYPE`, as does guarded optional A. Identical A supplied through `every` succeeds. Preserve declared field and guarded payload types for signature matching. Regress both successes and reject unrelated intent, bare Text and unguarded optional.

## 2. Invariant analysis

Repeated host edges stayed stable. Float and exact-step graphs round-tripped. Context publication failed explicitly. Reviewed singleton narrowing, binder scope, key projection and translated guards.

## 3. Risks and next action

Recheck P2-1 after remediation. Full-suite completion remains unverified here.
