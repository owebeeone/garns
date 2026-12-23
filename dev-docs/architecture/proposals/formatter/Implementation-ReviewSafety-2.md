# Formatter implementation — SAFETY-AXIS REVIEW

**Review object:** `garns/dev-docs/architecture/proposals/formatter/implementation.gyld.py`, proposal, 2026-12-23  
**Baseline:** Root `3806f008f27f5b951d0f4dabbd1a8bc65da4fabe`, garns `119a2920d9f781ededf3736d3eb9e74335ad771b`.  
**Date:** 2026-12-23  
**Axis:** Independent adversarial read-only preservation and write review. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — One P2. I pre-commit to GO upon resolving P2-2.

## 0. Evidence base

`git rev-parse` verified both commits twice. `git show` covered rules, architecture index, prior plan, verdict, remediation, implementation 1–220 and grammar 394–396. No builds.

## Problem, requirement provenance, and scope

Owner requests spaces, 100 columns, ≥60-character word splits and unconditional operator replacement. Formatter, bindings, CLI, tests and documentation suffice. Grammar, migration and dependencies remain reference-only.

## 1. Findings

### [P2-2] EOF comment payload becomes terminator

Local contract conflict, implementation 74–77, plan 36–38. In `// a\n// b\r`, grammar retains final CR. Appending mandatory LF makes the oracle discard that payload CR, rejecting valid input. Specify located refusal before writes for this collision. Test unchanged batch files.

## 2. Invariant analysis

| d3617a3 case | Remediation replay |
|---|---|
| P2-1 mixed DOC CRLF | Closed. Raw reconstruction precedes terminator classification. Uniform CRLF stabilizes. |

## 3. Risks and next action

Rename races remain documented. Amend EOF handling.
