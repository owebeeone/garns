# ImplementationV2 — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/implementationv2.gyld.py`, GARNS 5358045f19f225929de9fc48d13e5a1b800c4d68, GWZ f5b81a5aa6c22a1dea8cb2cbb6d7fd9de1b206e8  
**Baseline:** GARNS 44babad, GWZ 4190995. `git diff`, committed README via `git show`. Both heads verified unchanged before and after.  
**Date:** 2026-12-22  
**Axis:** Code and Surface. Independent, adversarial, read-only. No reliance on the parallel review. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings. I pre-commit to GO on a revision resolving both as specified.

## 0. Evidence base

Read workspace instructions, architecture index, review-loop, reportv2 and verdict, implementation draft, FRONTEND_REPORT_V2, `_reports.py` 29–160, `analysis/report.rs` 1–256, producer and harness diffs, test_report_v2. Inspected supplied logs (1,171 unit and 191 installed passes, Rust results, corpus comparisons and 26 reader failures). Ran installed isolated snapshot probes.

## Problem, requirement provenance, and scope

Owner-approved v2 replaces unversioned snapshots and retired logs with actual selections and checked dependencies. Receiver retention addresses lost choices after reduction. Rust reporting, Python readers, tests and documentation are authorized. Neither fix needs parser, dependency, SQL or scheduler changes.

## 1. Findings

### [P2-1] Nested receiver arguments lose specialization

`analysis/report.rs` 179–202 restricts nested projection to components. Check and analyze this source:

```
module M[type T=Text] {public type Item=T}
specialize module M[Text] {public type Item=Integer}
module X[module A]{public type Item=A.Item}
world App {type B=X[M[Text]].Item}
create App as app build mainBuild {world app}
```

B resolves to Integer, yet only App and X appear. Results.common requires the actual M winner. Traverse published receiver arguments too. Assert M’s distinct selected ID, Text binding and enclosing site in both modes.

### [P2-2] Incomplete targets pass validation

`garns/_reports.py` 110–116 accepts the above successful analysis after deleting `analysis_targets[0]["configuration"]`. Results.boundary requires required-field rejection before use. Validate resolved target configuration and regression-test missing and mistyped values before writing.

## 2. Invariant analysis

Explicit M[Text].Item retained its receiver. Valid V→Rows closure preserved order.

### Surface

Installed root, check, analyze and parse help expose placement, defaults and proposal removal. JSON needs no installation action or undo beyond package setup.

## 3. Risks and next action

Re-review both corrections. Existing corpus failures independently block Switch.
