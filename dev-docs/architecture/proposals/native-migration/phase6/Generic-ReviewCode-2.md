# Generic — CODE-AXIS RE-REVIEW

**Review object:** GWZ `856392840276d41ce2d8e998d251ccafe1253156`, garns `5f9e564e62ca298a9f51c91a38ffeffa7492cfe2`, candidate
**Baseline:** GWZ `0d50208744a30c43ff85a767761af836bc2d4d15`, garns `2565b933b30b170e1ac64fd2e7c4e8b72bd79063`
**Date:** 2026-12-23
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — both Code findings closed. No new blockers.

## 0. Evidence base

Verified original, baseline and revised tuples and lock pins before and after. Read `Generic-RemPlan.md`, `genericrepair.gyld.py` and native `git diff`. Replayed counterexamples with `c/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner authorized native generic fixes, synthetic tests, reviews, Gyld evidence and pin. Local operand classification and signature checks address both observed failures. Reference dependencies and public contracts remained unchanged.

## 1. Prior-finding closure

| ID | Result | Evidence |
|---|---|---|
| P2-1 | Closed | `reference/probe.rs:139–164` and `scalar/types.rs:60–121`. Check and analyze reject `M.R` and incompatible values, select `M.v` and `M.f()` for exact and structural parameters. |
| P2-2 | Closed | `analysis/rows.rs:269–283`. Strict and ordinary checks reject extra fields in either order, missing or optional keys and methods. Matching key passes. |

## 2. Invariant analysis

Named and parenthesized arguments preserved selection. Bare, projected, called and aliased broken modules retained `E_MEMBER`. Strict callable replay retained the open guard obligation.

## 3. Risks and next action

Structural `list[Shape]` still falls back for `list[R]`. Investigate separately against the oracle before expanding list compatibility. No demonstrated remediation regression. Complete concurrent regression gates.
