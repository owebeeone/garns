# Operators — Consistency-axis review

**Review object:** `operators.gyld.py`, draft at `641637114ed822b6543d5f5c57d5805836d3c5d2`  
**Baseline:** GARNS `021de70` plus local guard edits, reference only  
**Date:** 2026-12-19  
**Axis:** Consistency and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

`git rev-parse HEAD` matched the tuple at both boundaries. Read `git show HEAD:operators.gyld.py` lines 1–40, spelling first. Checked root instructions, architecture README, `guards.gyld.py` arithmetic, `grammar.lark` 136–138 and 202–206, resolver `runtime.rs` 1858–1895 and `operation_preconditions.rs` 7–65 and 133–142. No builds.

## Problem, requirement provenance, and scope

The owner accepted instant plus duration and requested design review of eight arithmetic cases. Existing guards preserve matching units but reject unrelated ones. Named calls remain an alternative for special semantics. Only GARNS design and review evidence are editable. No dependency or implementation prerequisite is needed.

## 1. Findings

### [P2-1] T1 rejects a preserved guard

Lines 16, 22 and 32 require incompatible results. Declare only `public operator +(EpochSeconds, Seconds): EpochSeconds`. In an operation guard, `now >= start + otherInstant` has matching integer intents. `GuardEvidence.arithmetic` and `runtime.rs` 1881–1888 preserve that comparison. T1 demands rejection. The resolver cannot satisfy both acceptance criteria. Scope the two-instant rejection to a checked write lacking acknowledgement. Regression-check that the guard passes and the write fails.

## 2. Invariant analysis

**Surface.** The declaration admits `now >= start + delay` and rejects reversed operands. Public ownership, ordered signatures and existing product precedence agree. Q1–Q2 separate checked subtraction from binding. M1–M3 preserve write authority. P1–P2 correctly reject bare scale literals and flag snapshot uncertainty.

## 3. Risks and next action

Clarify T1 and repeat the paired walkthrough. Execution feasibility remains deferred.
