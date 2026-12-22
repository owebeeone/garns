# Operations — STATE-AXIS REVIEW

**Review object:** GARNS 1f67c174ca9f47d10d47e23dd2d500922b4132b5, GWZ 496d9bbdee417a30af866c60e31f5e3559d8c166, DRAFT `phase5/relationships/operations.gyld.py`  
**Baseline:** GARNS 266e84c, GWZ 5b6b588. Reviewed committed remediation from c5a2bbd using `git diff` and `git show`.  
**Date:** 2026-12-23 AEDT  
**Axis:** State, identity and publication. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: GO** — one local P2 closed. No open findings.

## 0. Evidence base

Verified both HEADs before and after. Read `Operations-RemPlan.md`, `publication.rs` 576–585, `import.rs` 740–871 and `test_operation_effects.py` 119–144. Ran isolated synthetic probes against `latest/clean`.

## Problem, requirement provenance, and scope

The owner authorized correction of 37 operation diagnostics while preserving graph identity. The prior importer accepted contradictory receivers for one parameter. Existing expression result types and per-operation consistency checks address this within authorized Rust publication, validation, tests and review records. No new schema or external prerequisite.

## 1. Prior finding closure

| Finding | Reproduction | Result |
|---|---|---|
| State P2-1 | Redirect one `set r.title=r.title` projection’s resource and receiver from Rows to Peers sharing R | Closed. `E_GRAPH_FORMAT` also rejected missing identity and coordinated substitution of the other parameter’s identity type. |

## 2. Invariant analysis

Intact repeated projections and distinct `r` and `p` receivers round-tripped byte-identically. Failed imports left subsequent live publication unchanged. Receiver tracking is scoped to the operation body.

## 3. Risks and next action

This verifies structural consistency only. Merge the focused verdicts.
