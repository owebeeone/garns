# Bodies — STATE-AXIS REVIEW 3

**Review object:** GWZ `3f55e7a685aa094e68c90343dfbc368174ebb7c9`, garns `d40bc334fe4a4ca2f8dc39f7fcd7a417bbcb07d9`, second remediation  
**Baseline:** GWZ `3993ccf3ba46b5addafa017806bd4e419452a22a`, garns `45d04f5f3b0b1867e04911827b8e4f4cb58506a1`. Remediation diff from `47656ff3` via `git diff`.  
**Date:** 2026-12-24 AEDT  
**Axis:** Fail-closed resolution. Independent, adversarial, read-only. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: GO** — all four State findings closed. No new findings.

---

## 0. Evidence base

Verified tuple and pin twice. Read `Bodies-RemPlan-2.md`, `bodiesopen.gyld.py`, `library.rs:1620–1629`, `contracts.rs:491–638` and `library_protocols.rs:299–340`. Ran candidate-wheel in-memory strict and ordinary checks.

## Problem, requirement provenance, and scope

Owner requires lexical and instantiated declaration checking. Missing symbolic base bindings caused valid overrides to depend on instance creation. Local Rust substitution and synthetic controls address that regression within scope. No infrastructure or dependency prerequisite.

## 1. Prior-finding closure

| Finding | Independent replay |
|---|---|
| P2-1 | Incompatible aliases rejected, matching accepted. |
| P2-2 | Shadowing rejected, renamed parameter accepted. |
| P2-3 | Union evidence rejected in both orders and nested lists. Scalar unions accepted. |
| P2-4 | Fixed and generic matching overrides complete with or without creation. Incompatible substitutions rejected. |

## 2. Invariant analysis

Direct and transitive policy and operation overrides preserved swapped formal positions. Instantiating both formals as `Text` could not conceal an invalid open contract. Nested list substitutions passed.

## 3. Risks and next action

Acceptance covers this library batch only. Merge independent verdicts with regression evidence.
