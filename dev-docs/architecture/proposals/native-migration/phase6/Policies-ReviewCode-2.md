# Policies — CODE-AXIS REVIEW 2

**Review object:** Phase 6 candidate n, GWZ `9dec25fe2831ee3c9e68eba8e72d4548edd549bf`, garns `139cf0a24857dfab29f093ed3f57523758de97cf`  
**Baseline:** GWZ `072dc5b849a2e21b7c996e686596a257a0b996e6`, garns `2f491f2141a3151a9a048133e04b144514766c24`. Focused delta from candidate m `89b10c36` / `5e5f53c4`.  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and compatibility. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — all three prior Code blockers closed. No new findings.

## 0. Evidence base

Verified immutable commits and GWZ pin twice. Reviewed `git diff` for the native changes, `Policies-RemPlan-1.md`, `policyrepair.gyld.py` and both focused test files against the original policy and input verdict records. Exercised candidate n’s installed wheel through `clean/bin/python -IB` using in-memory application documents.

## Problem, requirement provenance, and scope

The owner commissioned six unsupported selected cases. Preserving checked references, executable coverage and identical reimport requires the resolver to distinguish local operands, aliases and dependency clauses. The corrections remain within native resolver, tests, review evidence, Gyld and GWZ scope. Existing interfaces suffice. Grammar, Python, applications, SQL and dependencies remain unchanged.

## 1. Prior finding closure

| Finding | Result | Independent replay |
|---|---|---|
| P2-1 | Closed | `P(go:Text)` and variant/argument `true` both produce `E_TYPE` during strict checking and analysis. |
| P2-2 | Closed | Renaming the query alias to `Allowed` round-trips identically. `Caller` and `S` also pass. |
| P2-3 | Closed | Removing authority preserves `KW_DEPENDS`, two references each to `S` and `Caller`, and identical reimport. |

## 2. Invariant analysis

All six exercised controls round-tripped. All 15 focused negative cases emitted expected codes. Both source redirections and combined sibling proof/method and enum/formal/variant mutations failed import. Required providers retained correct signature labels. Removing consumers produced incomplete coverage. Dependency-only context declarations remained unused. Inherited controls round-tripped.

## 3. Risks and next action

The full Rust log was still progressing during review. Merge this focused verdict with independent evidence and completed suite results. No phase exit or retirement decision.
