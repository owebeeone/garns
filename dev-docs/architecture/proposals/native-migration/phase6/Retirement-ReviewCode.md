# Retirement — CODE-AXIS REVIEW

**Review object:** Phase 6 retirement candidate, GWZ `56e4597244be3bf97c7eb83760a6c174554da3c8`, garns `58c55ceba1ad2f9ccbdecd98188c2357ef22b66a`  
**Baseline:** GWZ `a68890912393f41806b8e66c585b1f8a8e1e7d9f`, garns `962f6b7107088f2a5409b58935e17792b15949cb`, via `git show` and `git diff`  
**Date:** 2026-12-24  
**Axis:** Code and compatibility. Independent, adversarial, read-only. Peer-blind. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 and one P3. I pre-commit to GO on resolution of P2-1.

## 0. Evidence base

Both tuples and GWZ pin verified twice. Read retirement, observationsverdict, inspectionverdict, README, TestSuiteGroups, changed tests and tools. Logs show 1,284 unit, 354 legacy, 443 installed and seven public passes.

## Problem, requirement provenance, and scope

Owner requires compiler removal preserving application and active legacy coverage. Archiving private consumers locally fits this boundary. Grammar, applications and dependencies remain untouched. No infrastructure prerequisite identified.

## 1. Findings

### [P2-1] Combined patterns reject valid selections

`tools/run_tests.py:102–114,119–121` applies empty-selection rejection separately, breaking documented combined discovery. Candidate in-memory `main(['unit','legacy','--list','--pattern=test_argument_scheduling.py'])` exited 2 before invoking legacy despite four matching IDs. Conversely `test_shape_rules.py` matches only unit, causing archived rejection. Baseline checked aggregate emptiness. Restore aggregate selection while preserving archive failures. Test listing and execution for each one-sided match, both and neither.

### [P3-1] Implicit reference dump changes engines

`tools/core_parity.py:13` changes two-argument `dump` from Python to Rust. In-memory mocked files confirmed native invocation. An imported helper can now compare Rust against itself. No live caller found. Require explicit engine and test omitted-engine rejection.

## 2. Invariant analysis

Only pinned Phase 1 imports remain. Collection tests cover partial and conditional keys, identity and analysis projections against report v2.

## 3. Risks and next action

Repair filtered discovery and rerun focused selection checks.
