# Declarations — CODE-AXIS REVIEW, ROUND 2

**Review object:** GWZ `563d786908f2008e6b5aadb5a4c31f371b6540c6`, garns `6ad51889c66146b22792a6385b3d0c162789fcd7`, Phase 6 checkpoint
**Baseline:** Round 1 GWZ `1a080a478022befa516994f0374d598c835fef2e`, garns `518600e53c27fe03e132453263b51f999685e52a`
**Date:** 2026-12-23
**Axis:** Code. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by the lane owner.

**Verdict: GO** — both P2 findings closed. No new findings.

---

## 0. Evidence base

Verified original, first-round and revised tuples and GWZ pin at start and end. Read `Declarations-RemPlan.md`, `declarationsrepair.gyld.py` and `git diff` for `library.rs:447–455,1622–1637` and `simple_templates.rs:54–136`. Replayed both counterexamples in memory with `b/clean/bin/python -IB`.

## Problem, requirement provenance, and scope

The owner authorized checking 61 declaration differences, regression testing and review. Local resolver corrections restore the intended boundary. Tests, evidence and pin remain authorized. Dependencies remain reference-only. No additional prerequisites.

## 1. Prior-finding closure

| ID | Result |
|---|---|
| P2-1 | Closed. Both modes reject `key optional`, individual keywords, repeated `optional`, triple modifiers and `default 42`. Bare `Text` and `list[Text]` pass. |
| P2-2 | Closed. Unused `trait F[value N:Integer] requires evaluate(N>0) {}` returns 3 in both modes, retains guard `N` per selected owner and blocks publication with `E_INCOMPLETE`. |

## 2. Invariant analysis

Two owners selected the correct specialization with distinct reference IDs. Valid defaults preserved open trait obligations. All four families rejected zero against `N>0`. Applied trait publication remained unsupported.

## 3. Risks and next action

Merge with independent review and wider rerun evidence. This verdict covers the declaration checkpoint only.
