# OperationWrites — STATE-AXIS REVIEW 2

**Review object:** 3bf8dd4a5025aefbcbe91bf1bf25c38cdec15e76, `proposals/operation-conditions/writes.gyld.py` draft  
**Baseline:** GARNS cfa8170, SRE aba4fdf, first snapshot 08702b3811ae332dceacd0982ccf052fdfccbde5  
**Date:** 2026-12-25  
**Axis:** Retained graph replay. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — all three P2 findings closed. No new findings in the scoped diff.

## 0. Evidence base

Snapshot HEAD matched before and after. Read `OperationWrites-RemPlan.gyld.py`, `git diff HEAD^ HEAD`, `import/insertions.rs` 1–198 and Python regression additions. Repeated the original synthetic mutations using Python `-B` against the rebuilt release.

## Problem, requirement provenance, and scope

The owner requested three static write fixes, both examples and independent review. GARNS replay accepted conflicting ownership, invalid patch fields and duplicate declarations. Local importer and test changes address these failures within authorized scope. No dependency or infrastructure changes required. SRE unchanged this round.

## 1. Closure table

| Finding | Importer lines | Observed `E_GRAPH_FORMAT` rejection | Status |
|---|---|---|---|
| P2-1 | 146–154 | `Entries` redirected to same-row `MoreEntries` | Closed |
| P2-2 | 128–140 | Patch field `n` changed to absent `z` | Closed |
| P2-3 | 83–89 | Both `fresh` tokens renamed `Others` | Closed |

## 2. Invariant analysis

All three unmodified controls imported successfully. Direct, branch-local and nested destination examples round-tripped byte-for-byte.

## 3. Risks and next action

Runtime behavior remains outside scope. Accept the replay corrections.
