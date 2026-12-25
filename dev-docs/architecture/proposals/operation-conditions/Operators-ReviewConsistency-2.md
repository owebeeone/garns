# Operators — Consistency-axis re-review

**Review object:** `operators.gyld.py`, draft `684aaf0d77a832c6bc6f454a97101c936627d237`  
**Baseline:** `6416371`, GARNS `021de70` plus local guard edits  
**Date:** 2026-12-25  
**Axis:** Consistency and Surface. Independent, peer-blind, read-only.

**Verdict: GO** — one prior finding closed, none open.

## 0. Evidence base

Both `git rev-parse HEAD` checks matched. `git diff HEAD^ HEAD` changed only T1, line 22. Checked `git show` lines 14–17, 22 and 32 against `GuardEvidence.arithmetic` and `remediation.txt`.

## Problem, requirement provenance, and scope

The owner accepted instant plus duration and requested overload design review. Correcting T1 reconciles guard compatibility with checked writes. Only GARNS design evidence changed. Software, examples and dependencies remain reference-only.

## 1. Prior findings

| Finding | Disposition | Evidence |
|---|---|---|
| P2-1 | Closed | T1 now distinguishes guard and write contexts. |

## 2. Invariant analysis

With only the ordered mixed signature declared:

- `now >= start + otherInstant` passes unchanged.
- Writing `start + otherInstant` fails after binding without acknowledgement.
- Writing `start + delay` passes subject to result and destination checks.

## 3. Risks and next action

Current `E_NAME` cannot establish overload rejection. Accept the revised draft for design discussion only.
