# Conditions — CODE-AXIS REVIEW 2

**Review object:** GARNS `6e882b5a54c3d8983d01672af9ff7e10cfc08d62`, GWZ `6dffd6579488dee52329d076a5a87062467f622a`, DRAFT `phase5/relationships/conditions.gyld.py`  
**Baseline:** GARNS `d482cf6`, GWZ `641f9f4`, focused committed diff since `959d2c8`  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: GO** — No open Code findings.

## 0. Evidence base

Verified both HEADs before and after. Read `Conditions-RemPlan.md`, `runtime.rs` changes at 312–317, 390–427, 641–646 and 677, and `test_condition_parity.py` lines 43–58. Ran all six condition tests via isolated installed Python and `runpy`. All passed. Replayed synthetic snapshots independently.

## Problem, requirement provenance, and scope

The owner's shared compiler parity request covers transparent grouping and declared field compatibility in newly checked record conditions. Local resolver changes preserve existing expression and diagnostic interfaces. Tests and evidence are authorized. No parser, SQL, dependency or infrastructure changes required.

## 1. Closure

| Finding | Replay and disposition |
|---|---|
| Code P2-1, local | Closed. `record R {x:optional Integer rule {(x==null or x>0)}}` passed check and analysis. Double grouping passed. Wrong-field and sibling accesses failed. |
| Remediation membership cross-check | Different Text intents failed membership in both modes. Identical intents passed. |

## 2. Invariant analysis

Grouped generic guarded membership retained its record-rule obligation at column 49 and strict exit 3. Integer binding passed ordinary checking. Text binding failed. Grouped optional predicate graph JSON round-tripped exactly. The unguarded sibling diagnostic remained at column 67.

## 3. Risks and next action

Record-rule publication and previously identified direct intent parameter import remain separate. Merge the independent focused verdicts without implying Phase 5 exit.
