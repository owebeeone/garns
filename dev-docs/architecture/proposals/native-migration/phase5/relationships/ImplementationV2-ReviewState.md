# ImplementationV2 — STATE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/implementationv2.gyld.py`, GARNS `5358045f19f225929de9fc48d13e5a1b800c4d68`, GWZ `f5b81a5aa6c22a1dea8cb2cbb6d7fd9de1b206e8`.
**Baseline:** GARNS `44babad`, GWZ `4190995`, committed diffs. Tuple verified unchanged at both ends.
**Date:** 2026-12-22
**Axis:** State and failure safety. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Read workspace rules, architecture index, review-loop, implementation and report v2 records including verdict, `FRONTEND_REPORT_V2.md`, `analysis/report.rs` 1–256, `_reports.py` 29–160, `_commands.py` 52–86, writer and report tests. Inspected installed, unit, rust2, reader logs and identical before/after checksums. Ran installed isolated snapshot probes.

## Problem, requirement provenance, and scope

Owner approved replacing unversioned/incomplete reports with v2 and retiring v1. Results requires actual winners and blocked incomplete coverage. Receiver retention addresses erased selections within authorized reporting work. Neither issue requires dependency, parser, SQL or language changes.

## 1. Findings

### [P2-1] Nested receiver winners disappear

`analysis/report.rs:179–202` restricts argument traversal to components. Check and analyze this source:

```
module M[type T] {public type Item=T}
specialize module M[Text] {public type Item=Integer}
module X[module A] {public type Item=A.Item}
world App {type B=X[M[Text]].Item}
create App as app build mainBuild {world app}
```

Both resolve B to Integer without diagnostics yet list only App and X. Consumers lose the actual specialization. Traverse published receiver arguments too. Assert M’s primary Text binding and distinct selected declaration in both modes, fresh and repeated.

### [P2-2] Reader accepts impossible coverage and missing selections

`_reports.py:110–129` accepts `test_report_v2.APP + BUILD` with resolved target configuration deleted or inventory selection replaced by `{}`. Changing `select {V}` to `select {Missing}` then setting coverage to checked and complete also passes validation. Invalid reports reach output. Require resolved configuration, selection links and blocked coverage whenever native analysis is incomplete. Test all mutations before writer invocation.

## 2. Invariant analysis

Valid V→Rows closure survived both modes. Validation precedes atomic no-clobber publication. No new durable transition.

## 3. Risks and next action

Re-review one bounded patch. Existing 26 corpus failures remain separate Switch blockers.
