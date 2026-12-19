# Native migration plan — Consistency-axis review

**Review object:** `garns/dev-docs/architecture/proposals/native-migration/plan.gyld.py`, draft dated 19 December 2026  
**Baseline:** GWZ `b9bb6cff4921a97ebb9d630d06edf3f2a487add1`, GARNS `c6e9ec20e5f79b9603b59e606af0aad3268be0d1`  
**Date:** 19 December 2026  
**Axis:** Consistency with controlling records and owner intent. Independent, adversarial, read-only and peer-blind. Filed verbatim by the lane owner.

**Verdict: GO** — One P3 follow-up. No blocking findings.

## 0. Evidence base

`git rev-parse` confirmed both revisions at start and finish. Read the committed plan lines 1–75 via `git show`, workspace and member instructions, architecture index, both purpose outcomes, all nine application requirements, compact performance measurements and `reviews.tsv` rows 884–887. Checked `frontend/analysis.py` 93–152, graph adapter 275–276, Rust graph exports 568–629, committed README 86–110 and parser entry points via inspection and `git grep`. No builds.

## Problem, requirement provenance, and scope

The owner requests Rust-only language processing for performance. Python analysis still constructs `Resolver` and rejects packs. The graph adapter invokes that path. Probing existing native exports before extending them is justified. No infrastructure change is prerequisite. Authorization covers architecture, review evidence and managed locks only. Dependencies, drivers and migration execution remain reference-only.

## 1. Findings

### [P3-1] Explicit Python parser contracts need a recorded disposition

Lines 26, 54–57 and 62 omit a known conflict. `garns/parser.py` 50, 87 and 110 expose custom Lark parsing and explicit Python engine selection. Preserving those behaviors literally would violate Rust ownership. Mandate line 14 already requires escalation. Name these routes in inventory and record owner-approved outcomes before switching. Test each with Python parsing blocked, including custom grammar and supplied parser arguments.

## 2. Invariant analysis

The six gates distinguish historical evidence, three independent variadic gaps, loaded snapshots, unused versus selected checks, same-session graph fidelity, 22 fixture dispositions and parity before deletion. Scaling evidence remains separate from end-to-end speed.

## 3. Risks and next action

Record P3-1 for inventory. Acceptance grants no implementation authority.
