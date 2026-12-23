# Policies — STATE-AXIS REVIEW

**Review object:** Phase 6 repair n, GWZ `9dec25fe2831ee3c9e68eba8e72d4548edd549bf`, garns `139cf0a24857dfab29f093ed3f57523758de97cf`  
**Baseline:** GWZ `89b10c36dd54ff25f958bd58808c20055b053dbc`, garns `5e5f53c4fe1be916bee19850db921c69a5d5cffd`  
**Date:** 2026-12-24 AEDT  
**Axis:** Graph state and recovery. Independent, adversarial, read-only, peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — both prior State findings closed. No new scoped blockers.

## 0. Evidence base

Verified original, m and n tuples and GWZ pin at both boundaries. Read committed repair diff, `Policies-RemPlan-1.md`, `policyrepair.gyld.py`, `selected_contracts.rs:99–154`, `selected_policies.rs:125–213` against the original commission. Used n’s `clean/bin/python -IB` for in-memory checks, analysis, checked graphs and mutated imports. Installed route log reports 539 passing tests.

## Problem, requirement provenance, and scope

The owner requested six selected policy and host cases. Their graph references must retain selected providers. The observed sibling substitutions warranted native importer corrections. Native resolver, tests, review evidence, Gyld and pin remained within scope. No external prerequisite arose. Grammar, Python, SQL, applications and dependencies remain reference-only.

## 1. Prior-finding closure

| Finding | Independent replay | Status |
|---|---|---|
| P2-1 | Redirected each `S` separately in `depends` and `from`. Both returned `E_GRAPH_FORMAT` for missing evidence. | Closed |
| P2-2 | Redirected proof type with method, then enum formal with result type and variant. Both returned `E_GRAPH_FORMAT` for redirected evidence type. | Closed |

## 2. Invariant analysis

All six controls passed strict checking and selected analysis with complete coverage and identical JSON reimports. Alias shadowing and indirect policy access round-tripped. Literal and shadowed enum operands failed with `E_TYPE`. Removing either required-context consumer or retaining only a dependency produced incomplete coverage and `E_REFERENCE_FUNCTION`.

## 3. Risks and next action

Separate follow-up: sibling substitutions for `of R` and the outer query’s `app.V` still imported in the two-instance control. Assess general row and qualified query provenance independently. Neither invalidates the repaired provider checks. Merge the scoped verdicts without declaring phase exit.
