# Formatter — SAFETY-AXIS REVIEW

**Review object:** `garns/dev-docs/architecture/proposals/formatter/{plan,text-addition}.gyld.py`, draft dated 2026-12-23  
**Baseline:** Root `aa5605a4227c1cc85ab4b1dbf4ad485537f16a72`, garns `c2bb112f8133ed49d7872bd9185f6522ef7ce1ab`, read via `git show`.  
**Date:** 2026-12-23  
**Axis:** Rewrite and file safety. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — One P2 blocks. I pre-commit to GO on a revision that resolves P2-1 as specified.

---

## 0. Evidence base

Both commits verified via `git rev-parse` before and after inspection. Read workspace and member rules, architecture README, plan 1–111, text-addition 1–25, grammar 200–225 and 390–396, native values evaluation 607–636 and validity 290–344. `git grep` confirmed Open edX defaults and rule uses. No builds.

## Problem, requirement provenance, and scope

The owner requests a fixed-style plan preserving meaning while emitting `+` and retaining `++` acceptance through phases 5–6. Four spaces and 100 columns are proposals. Only plan and review evidence are editable. Code, dependencies, site and migration remain reference-only. No infrastructure prerequisite emerged.

## 1. Findings

### [P2-1] Syntax alone cannot authorize every substitution

Architectural root in `plan.gyld.py` 58–72, 89–96. The formatter owns meaning preservation. `1 ++ 2` parses under grammar 204–205 but fails operand validation. Rewriting to `1 + 2` passes normalized structural comparison and evaluates to 3 (`evaluate.rs` 609–618). A write silently repairs invalid source. Require evidence of text operands before substitution or refuse uncertain rewrites. Narrow the all-parsed-files success criterion accordingly. Test integer literals, unresolved operands and proven text with grouping. Refusals must leave files untouched.

## 2. Invariant analysis

Gap reconstruction covers comment-only files. Ownership checks constrain comment movement. Parentheses protect precedence. A byte-identical second pass catches unstable wraps. Prevalidation and per-file atomic replacement bound partial failures.

## 3. Risks and next action

Concurrent replacement remains an implementation test. Revise the rewrite eligibility contract first.
