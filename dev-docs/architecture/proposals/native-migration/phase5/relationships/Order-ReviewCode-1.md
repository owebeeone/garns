# Relationship order — CODE-AXIS REVIEW

**Review object:** GARNS fc642c25c58e56150336f27941e041a5414c1833, phase5/relationships/order.gyld.py, candidate  
**Baseline:** GARNS a0f1a79, GWZ 3669ed457c1c6600e7b331808302aba9ee314e4b. Read committed diff and workspace sources. Both HEADs verified before and after.  
**Date:** 2026-12-21  
**Axis:** Code and public surface. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — one local P3, no blockers.

---

## 0. Evidence base

Read resolved_graph/{__init__,api}.py cold, workspace instructions, architecture index, order, verdict and lookupverdict records, all 13 changed paths, build/application.rs:856–911 and native.py:38–63. Six authorized unittest modules passed 92 tests. Ran Relationship-External-Replay.md and independent three-provider permutations.

## Problem, requirement provenance, and scope

Owner requires portable enumeration independent of ambiguity lookup. The previous import reversed two external providers lacking world positions. Rust owns ordering and import consistency. IDs and origins cannot distinguish these creations portably. Carrying ranks only for ties preserves untied JSON and confines changes to authorized graph production, transport, bindings, documentation and tests. No infrastructure prerequisite or dependency change.

## 1. Findings

### [P3-1] Public reader omits tied-export migration guidance

resolved_graph/__init__.py:1–16 and native.py:155. Drop both ranks from the replay export to simulate an older writer. Import rejects it with “missing or inconsistent inverse order”. Public documentation offers no recovery instruction. Document regeneration from source with matching rebuilt bindings and older strict-reader limitations. Check the walkthrough against an unranked tied export and an unchanged untied export.

## 2. Invariant analysis

Replay returned [0,1] twice. Six shuffled source and ID permutations gave [1,2,0] live and imported. World precedence, malformed ranks, generated record round trips and ambiguity tests passed. Coherently reassigned ranks cannot be authenticated.

## 3. Risks and next action

Accept focused ordering and continue separate Switch gates.
