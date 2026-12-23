# Generic resolution — STATE-AXIS REVIEW, round 2

**Review object:** GWZ `856392840276d41ce2d8e998d251ccafe1253156`, garns `5f9e564e62ca298a9f51c91a38ffeffa7492cfe2`, Phase 6 remediation candidate
**Baseline:** GWZ `0d50208744a30c43ff85a767761af836bc2d4d15`, garns `2565b933b30b170e1ac64fd2e7c4e8b72bd79063`
**Date:** 2026-12-23
**Axis:** State and fail-closed selection. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — All three State findings closed. No new blockers.

## 0. Evidence base

Verified both tuples and GWZ pin before and after. Read `git diff`, Generic-RemPlan.md, genericrepair.gyld.py and regression tests. Replayed original counterexamples in memory using `c/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

Owner-authorized generic admission corrections remain localized to native semantic checks, synthetic tests, evidence and pin. No additional prerequisites or dependency changes.

## 1. Prior-finding closure

| Finding | Disposition and observed result |
|---|---|
| P2-1 | Closed. Record declarations select primary. Compatible values and nested function results select specialization. Incompatible structural values fall back. |
| P2-2 | Closed. Bare, projected, callable and Boolean probes through direct and aliased receivers preserve `E_MEMBER` for `Missing`. |
| P2-3 | Closed. Strict checking rejects extra fields in either order, missing key with another field and optional keys. Matching key passes. |

## 2. Invariant analysis

Repeated analysis around strict library checks preserved selection and diagnostics. Open library obligations remained distinct from completed applications. No durable writes introduced.

## 3. Risks and next action

Merge focused verdicts with regression evidence. Phase 6 remains open.
