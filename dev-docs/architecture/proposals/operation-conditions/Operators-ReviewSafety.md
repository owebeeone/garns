# Operators — SAFETY-AXIS REVIEW

**Review object:** `operators.gyld.py`, isolated draft at `641637114ed822b6543d5f5c57d5805836d3c5d2`  
**Baseline:** GARNS `021de70` plus local guard edits, reference only  
**Date:** 2026-12-19  
**Axis:** Arithmetic safety and failure boundaries. Independent, adversarial, read-only. Filed verbatim by the lane owner.

**Verdict: NO-GO** — One P2 blocks. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

`git rev-parse HEAD` matched the stated SHA before and after review. Read `git show HEAD:operators.gyld.py` lines 1–40, root workspace instructions, architecture README authority and operation conditions sections, and `guards.gyld.py` lines 1–14. No execution tests.

## Problem, requirement provenance, and scope

The owner accepted instant plus duration and requested an overload design review. Shared integer storage cannot select units. Explicit signatures address this gap while named functions remain viable for special arithmetic. Only GARNS design and review evidence may change. Compiler, grammar, application and dependencies remain reference-only. No infrastructure prerequisite arose.

## 1. Findings

### [P2-1] T1 contradicts preserved same-intent guard addition

`Cases.time` line 22 rejects two instants in a guard. `Contract.selection` line 16, `Gates.tests` line 32 and `GuardEvidence.arithmetic` line 9 preserve matching integer-intent guard sums. With three `EpochSeconds` parameters, `now >= start + otherInstant` must consequently both pass and fail. Following T1 would regress accepted guards. The selector needs one outcome per context. Restrict the rejection to checked writes lacking acknowledgement. Test that the comparison passes unchanged, assignment fails without acknowledgement, and instant plus duration succeeds with the proposed signature.

## 2. Invariant analysis

Ordered nominal matching prevents reversal and carrier fallback. Per-edge checks reject negative headroom and overflow before consumption. Graph reconstruction rejects omitted checks. At 80%, `8000 < 8080 ≤ 8100` confirms the threshold boundary. Post-commit failure cannot reverse a commit.

## 3. Risks and next action

Snapshot timing remains unresolved. Correct T1 before accepting the recommendation.
