# Phase 4 selected analysis — CODE-AXIS REVIEW

**Review object:** GARNS 7675a97ea41704a8f9c37ad9f7dad33ac6d800c9, `dev-docs/architecture/proposals/native-migration/phase4/result.gyld.py`, draft  
**Baseline:** GARNS 8b0e2ce97be49dd0d8ea03aa5b2b53a8d1661339, GWZ ac82224aaa1501cfe66b0dddfde22432c5abc2af. Both HEADs verified unchanged before and after.  
**Date:** 2026-12-19  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2 regression. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read `Phase4-RemPlan-2.md`, `git diff 8b0e2ce HEAD -- native tests`, selected queue and depth checks. Rebuilt extension passed 17 selected and 21 library tests. Ran in-memory counterexamples, controls and depth probes.

## Problem, requirement provenance, and scope

Owner requested native selected analysis. `Selected.session` exposes `max_depth`. The Rust queue explicitly enforces selected closure depth. Preserving this existing limit requires local scheduling changes only. No new infrastructure or external edits.

## 1. Findings

### [P2-1] Relation scheduling resets selected depth

`analysis.rs:225–232,531,660–671`. Direct queries previously scheduled external owners and relations at `depth + 1`. The shared helper now assigns depth 1 unconditionally, bypassing the selected closure guard.

Create file-level `m0` with public record `R {id:Text}` and public source `V of R {key(id)}`. Create `m1` through `m17`, each with its own identical R and public view `V of R {key(id) select {from mPREVIOUS.V as r show id=r.id}}`. Query `m17.V` from the selected world. At `max_depth=3`, analysis returns exit 0, complete true and 18 inventory entries.

Propagate traversal depth through relation scheduling. Require blocked completion at 3 and success at 128.

## 2. Invariant analysis

| Previous Code finding | Closure |
|---|---|
| P2-1 | Missing external removal row failed with E_NAME. Text yielded accessed d.Rows. |
| P2-2 | Self and mutual cycles rejected. Acyclic chain passed. External view owner errors blocked completion. |

## 3. Risks and next action

Correct depth propagation and rerun focused checks.
