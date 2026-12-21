# ImplementationV2 — STATE-AXIS REVIEW 2

**Review object:** DRAFT `phase5/relationships/implementationv2.gyld.py`, GARNS `e8bc9be405493575c88b74e9007ad72b5b83675e`, GWZ `ad0da263a285ec9949af5c708cfa547fde4f18de`.
**Baseline:** GARNS `44babad`, GWZ `4190995`. Reviewed committed remediation since `5358045` and `f5b81a5`. Both current revisions verified unchanged at start and end.
**Date:** 2026-12-22
**Axis:** State and failure safety. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: GO** — both local findings closed. No new findings.

## 0. Evidence base

Read `ImplementationV2-RemPlan.md`, committed changes to `analysis.rs:109–181`, `analysis/report.rs:174–202`, `_reports.py:112–153` and regression tests. Replayed original cases through the replacement installed wheel with isolated Python. Installed tests passed 194, unit tests 1,174. Harness recorded 39 calls across 13 applications. `before` and `check2` hashes matched. Rust release tests were still running without observed failures.

## Problem, requirement provenance, and scope

The owner-approved v2 contract requires actual winners and coherent incomplete coverage. Local traversal of retained applications and reader validation address the observed losses without additional resolution, external dependencies or changes to language semantics. The added consumer projections satisfy the same obligation.

## 1. Prior finding closure

| Finding | Reproduction and result | Status |
|---|---|---|
| P2-1 | Replayed `X[M[Text]].Item` with and without a declared default. Both modes reported M family 38, winner 48, Text and line 4. Fresh and repeated results matched. | Closed |
| P2-2 | Deleted configuration, emptied inventory selection and changed incomplete coverage to checked/complete independently. Validation rejected each before output. Regression tests also verify no writer invocation. | Closed |

## 2. Invariant analysis

The generic consumer fixture produced exactly one matching application per target. ApplicationBuild and ApplicationDeployment both retained Text and distinct world identities across repeated and fresh snapshots. Coverage now derives from final semantic completion. Post-analysis file errors preserve previously checked coverage.

## 3. Risks and next action

Confirm the final Rust test receipt before recording acceptance. The unchanged corpus semantic failures remain separate Phase 5 blockers.
