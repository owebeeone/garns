# Formatter implementation — CONSISTENCY-AXIS REVIEW

**Review object:** `dev-docs/architecture/proposals/formatter/implementation.gyld.py`, proposal, 2026-12-23  
**Baseline:** GWZ `bc5c4200465f2281bd248638687e7f77394c79e6`, GARNS `d3617a3685ee8622b8f3de54b6b2a4ae58917f15`. Both verified before and after inspection via `git rev-parse`. Read via `git show`.  
**Date:** 2026-12-23  
**Axis:** Contract consistency. Independent, adversarial, read-only. Other review independent. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on resolution of both as specified.

---

## 0. Evidence base

Workspace and member rules, architecture index, README 97–121, `__main__.py`, grammar 202–216, `test_constant_concat.py`, formatter plan, text addition, verdict and implementation. No builds.

## Problem, requirement provenance, and scope

Owner requires canonical `+`, spaces, 100-column target and preserved word boundaries with 60-character minimum. Latest clarification makes grammar removal optional. Formatter, binding, CLI, tests and documentation suffice. Dependencies and active migration remain untouched.

## 1. Findings

### [P2-1] Mandatory retirement exceeds scope

Architectural scope error. Lines 10–18, 36–39, 167–189 and 207 require compiler rejection and cutover. A formatter accepting `++` and emitting `+` indefinitely fails those tests despite satisfying the owner. Separate compiler changes and remove mandatory cutover gates. Verify `1 ++ 2` parses, formats and stabilizes as `1 + 2`.

### [P2-2] Greedy wrapping creates avoidable overflow

Lines 96–105 contradict plan 31–35. With 12 spaces indentation, use four ASCII words of lengths 59, 19, 44, 60 separated by single spaces. Cutting at 80 leaves 105 with only a 45-character prefix. Instead choose 60/65/60. Require suffix feasibility before preferring later cuts. Test exact rejoining, width and idempotence.

## 2. Invariant analysis

Grammar supports right-sum grouping. Explicit `parse fmt` preserves path access. Conversion needs no runtime gate.

## 3. Risks and next action

Revise scope and wrapping before implementation.
