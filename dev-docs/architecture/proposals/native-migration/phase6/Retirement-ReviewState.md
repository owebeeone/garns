# Retirement — STATE-AXIS REVIEW

**Review object:** GWZ `56e4597244be3bf97c7eb83760a6c174554da3c8`, garns `58c55ceba1ad2f9ccbdecd98188c2357ef22b66a`, retirement candidate  
**Baseline:** GWZ `a68890912393f41806b8e66c585b1f8a8e1e7d9f`, garns `962f6b7107088f2a5409b58935e17792b15949cb` via `git show` and `git diff`  
**Date:** 2026-12-24  
**Axis:** State and archival integrity. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on a revision resolving both as specified.

---

## 0. Evidence base

Verified both tuples and GWZ pins twice. Read Phase 6 retirement, observationsverdict, consumers, Phase 1 inventory, report contract and runner diff. Inspected wheel and discovery logs.

## Problem, requirement provenance, and scope

Owner directs Python compiler withdrawal while preserving application and legacy checks. Both regressions admit local tooling fixes. No application, dependency or grammar changes required.

## 1. Findings

### [P2-1] Implicit reference dump switches engines

`tools/core_parity.py:13–24` violates Retirement Boundary.evidence. In-memory `dump(src,dst)` with `{"programs":[{"files":[]}]}` changed default from Python to Rust, returned zero and wrote unlabelled native evidence. Reusing a reference destination can invalidate comparison. Require explicit Rust. Test omitted and Python engines leave output untouched, explicit Rust succeeds.

### [P2-2] Combined pattern selection rejects valid matches

`tools/run_tests.py:102–121` splits baseline aggregate discovery. `unit legacy --list --pattern=test_value_evaluator.py` errors before listing ten archived IDs. `test_shape_rules.py` lists nine current IDs then errors. Preserve aggregate matching across processes. Test both patterns with and without listing, retaining errors for zero total matches and unavailable history.

## 2. Invariant analysis

354 archived IDs matched trialids byte-for-byte. Logs passed 1,284 current and 443 installed checks. Wheel contained no retired modules. Report contract requires keys and selections, omits private join proofs.

## 3. Risks and next action

Correct both tools and replay focused controls. Scaling remains with lane owner.
