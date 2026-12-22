# DefaultArms — CODE-AXIS REVIEW

**Review object:** GARNS 7a126d0a65af2d63d98c050c599ac1239bee653c, `phase5/relationships/defaultarms.gyld.py` DRAFT, GWZ 84051fe779a27d254e82592dcbcc7df6fb011ea5  
**Baseline:** GARNS 6c27902, GWZ ae7fab7, committed diffs and `git show`  
**Date:** 2026-12-23  
**Axis:** Code. Independent, adversarial, read-only. The parallel axis was unseen. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both SHAs before and after. Read architecture index, CarrierRules, comparison ruling, full Rust diff, `defaults.rs` 64–94, 197–250, 390–415, 764–793, `tests/test_default_arms.py` and `t` (four passing). Ran isolated installed snapshot probes.

## Problem, requirement provenance, and scope

Owner authorized Rust stored-default proofs for rejected exact union numbers and bounded blank text. Local checker changes, synthetic tests and records suffice. Parser, Python production, SQL and dependencies remain untouched. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Transparent aliases hide optional intent destinations

`defaults/arms.rs:148–153` unwraps optional before transparent declarations. The owner’s `rulings/comparison.gyld.py:10–17` requires alias equivalence. In the test harness use `format F:Text {} intent B:F requires length($)<=2 type X=optional[B] record R {x:X default ""}`. Check/analyze/analyze/check consistently fail E_CONSTRAINT. Replacing X with optional[B] passes. Identical divergence for `enum E {a} type U=ExactNumber|E intent B:U requires $==E.a or ($<1)` with zero. Normalize alternating transparent and optional layers without crossing constrained declarations. Test both reproductions, chained aliases and failing bounds.

## 2. Invariant analysis

Symbolic decimals avoid binary rounding. Competing numeric arms decline proof. Repeated results were stable.

## 3. Risks and next action

Recheck both alias cases after localized remediation. Full suites remain unverified here.
