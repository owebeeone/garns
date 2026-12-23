# Completion — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/completion.gyld.py` and companion subjects.
**Baseline:** GWZ 67a7bca..53b270e84058639fa561b66183e015aada409597, GARNS f538b42..061348ea4f36650484ae4bdf76f80c496438a668. Tuple verified twice.
**Date:** 2026-12-23
**Axis:** Graph integrity and recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2 remains. I pre-commit to GO after P2-4 closes as specified.

## 0. Evidence base

Read `Completion-RemPlan.md`, committed changes since 6de0266, changed tests and grammar lines 195–202. Replayed installed release snapshots and malformed JSON. Focused log `t` showed 56 passes.

## Problem, requirement provenance, and scope

Owner-authorized faithful graph publication requires consistent supplied Boolean results. The remaining correction lies within native import and tests. Dependencies, SQL, applications and Python semantics remain reference-only.

## 1. Findings

| Prior finding | Closure |
|---|---|
| P2-1 | Closed. Text element shadows Integer context. Forged context rejected. |
| P2-2 | Closed. Existential alias colliding with enclosing element rejected. |
| P2-3 | Closed. Transferred constant rule and reversed clauses rejected. |
| P2-4 | Partial. Integer comparisons and sequences rejected. Negation remains unchecked. |

### [P2-4] Boolean result validation omits negation

`import/rules.rs:42–53`. Publish `record R {x:Integer b:Boolean rule:not b}`. Set `not_expr.result_type` to Integer. Reimport accepts the contradictory result. Include `not_expr` in Boolean validation and regress this mutation.

## 2. Invariant analysis

Unmodified record rules and context host arguments round-tripped.

## 3. Risks and next action

Retest the remaining local correction. No architectural change required.
