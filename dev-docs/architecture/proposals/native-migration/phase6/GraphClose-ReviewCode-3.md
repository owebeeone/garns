# GraphClose — CODE-AXIS RE-REVIEW

**Review object:** GWZ `b2dc257b7a8939f3bfb786706a86a98ae5377078`, garns `aca3b9706599cf7621a3d3ec143fb583e182a494`, Phase 6 candidate  
**Baseline:** GWZ `d68697d9c1dddf6ce11fb48fb7ddfcd0b1e39553`, garns `dc75bdbe854a501931911f8d970fd6d6e84ba32c`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, peer-blind, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — one localized P2 remains.

## 0. Evidence base

Verified tuples and pins before and after. Read `GraphClose-RemPlan-2.md`, `graphbinding.gyld.py`, importer and test diffs. Ran `graphs-e/clean/bin/python -IB` probes.

| Prior finding | Result |
|---|---|
| P2-1 | Original swap and both omission variants rejected. Formal permutation remains possible. |
| P2-2 | Closed. Detached nested graph round-trips and sibling redirection fails. |

## Problem, requirement provenance, and scope

Owner requires preserving graph redirection rejection. Local importer and regression changes suffice without dependency or interface expansion.

## 1. Findings

### [P2-1] Permuted formals defeat positional ownership

`native/resolver/src/resolved_graph/import.rs:2939–2968` trusts binding order to determine formal positions. Use the new two-component fixture `Reads[first,D]`, adding `public create Reads[D,first] as other`. Redirect `first.Data/Rows` expression links to `D.Data/Rows`. Import rejects. Exchange only the two `formal` references in `app.read.Reads`’s binding records. Import succeeds despite unchanged positional arguments and contrary formal order in `other`. Validate formal positions consistently across creations of the same declaration. Reject this mutation while preserving the original graph. This is a localized variant of the existing ownership defect.

## 2. Invariant analysis

All 13 logged applications passed. Unmodified multi-component controls round-tripped.

## 3. Risks and next action

Resolve the remaining positional ambiguity before acceptance.
