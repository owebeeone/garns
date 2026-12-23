# AliasRepresentation — CONSISTENCY-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/aliasrepresentation.gyld.py` at GARNS `e05f3406922e822a41ad20d589f796188cf78fd6`, GWZ `96302cc169eb319595f078a3210f7242b60668b3`  
**Baseline:** GARNS `c9b2395`, GWZ `008bccd`. Committed draft via `git show`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Internal consistency and controlling contracts. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — one P3 coverage finding.

---

## 0. Evidence base

Both tuples unchanged at start and end. `git diff --stat` showed only the draft in GARNS. Read workspace instructions, architecture index, review-loop, plan Review/Switch, R12 reports and verdict, RemPlan-9 A–E, draft 1–32, kernel terms 73–159, graph build 705–763, publication 182–260, library aliases 1–151, import 1498–1564 and 3630–3688, text 580–680. No builds.

## Problem, requirement provenance, and scope

Owner requested design review against all five R12 defects. Switch requires identity, sharing and structural import fidelity. An importer-only fix leaves four publication failures. Existing term references, packs and contextual IDs support graph-local repair. Only architecture and review evidence authorized. Product, tests and dependencies remain reference-only. No additional prerequisite established.

## 1. Findings

### [P3-1] Nested declared argument identity lacks a discriminating control

Lines 11–13, 21–24 require declared children in publisher keys. C2’s actuals differ semantically, so unaliasing nested actuals could pass. Add `Const[L[T]]` alongside `Const[list[T]]`. Require distinct outer handles, retained L versus list arguments and equal Text targets open, applied and reimported.

## 2. Invariant analysis

C1 matches Code/State 1 with invalid-target rejection and limited structural proof. C2 addresses Code 2 through independent actual traversal. C3 addresses Code 3 through resolved grouping and ordered arms. C4 covers Code 4 through symbolic pack descent. C5 addresses State 2 through provider-sensitive interning and sharing matrices.

## 3. Risks and next action

Record P3 for implementation testing. Provenance recovery remains unproved. Retain all five Phase 5 blockers pending authorized implementation and replay.

### P3-1 addendum — historical identity divergence

**Design verdict remains GO. Explicit owner disposition is required before implementing this divergence.** The lane owner’s Phase 4 probe found shared applied `Const` identity and `list` arguments in both orders. Draft lines 11–13 instead imply distinct outer identities and retained `L` versus `list` arguments. My proposed assertion tests that design choice. It does not establish historical parity.

`resolver-execution/rulings/comparison.gyld.py:14–19` permits transparent wrapper differences for equivalence but explicitly separates identity relationships. `native-migration/plan.gyld.py` Mandate and Switch require escalation of uncovered behavior and review of identity deltas. Preserve the historical probe and ask the owner to choose shared canonical applications or distinct declared applications before fixing the acceptance expectation. Neither outcome follows from R12 alone. Tuple unchanged.
