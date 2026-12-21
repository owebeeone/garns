# Remaining 93 scripts — STATE-AXIS REVIEW

**Review object:** GARNS `dev-docs/architecture/proposals/native-migration/phase5/relationships/remaining.gyld.py`, DRAFT at `557649dc7d45a3aca2438b1d8c990de11246ed3a`.

**Baseline:** GWZ `cab3241..da4a28b8637f6a456fc8c422fe3a914ab26c72f0`, GARNS `3513e0b..557649dc7d45a3aca2438b1d8c990de11246ed3a`. Inspected committed diffs and scoped files. Both HEADs matched at entry and exit.

**Date:** 2026-12-22 AEDT

**Axis:** State, identity, demand, order, depth and replay preservation. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — zero findings, local or architectural.

---

## 0. Evidence base

Read workspace instructions, architecture index, review-loop skill, DRAFT lines 1–35, DepthPolicy, all seven changed conformance files, assessment and capture checks, `conformance/src/lib.rs` 35–61 and `resolver_slice.rs` 99–118. Ran Python 3.13 `-B remaining.py` without runner and `-B test_remaining.py`. All 93 predictions matched and four tests passed. Inspected `remaining/final` and reconstructed first-limit paths from all 16 normal and reduced-budget logs.

## Problem, requirement provenance, and scope

The owner requested semantic confirmation of 93 unresolved scripts after admissions. Matching replay alone left their expected behavior unjustified. Local source-derived expectations and scratch controls address that gap within authorized GARNS conformance and decision evidence. Captures, production, dependencies and historical decisions remain unchanged. No new prerequisites.

## 2. Invariant analysis

Counted 437 positions, including 53 under restricted order masks. The runner respects those masks. Case 8 shares one world across roles while separating child identities. Cases 9 and 11 distinguish an unrequested invalid field from demanded creation. Case 265 distinguishes false entry from reached local failure. All traced charge sequences matched, including distinct paths reaching the same literal at budgets 39 and 40. Scratch copies preserve original inputs. Missing replay rows fail coverage.

## 3. Risks and next action

The supplied summary reports 959 scripts and eight controls passing. I did not rerun Rust. File this verdict for the frozen scripts only.
