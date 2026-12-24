# Inspection round 2 — CODE-AXIS REVIEW

**Review object:** Phase 6 `inspectionrepair.gyld.py`, GWZ `aa1da62f1e596167ebcc82b2ff89deed9b37adc3`, garns `336684ce919cad26b015771487353ef5b6a56453`  
**Baseline:** GWZ `c9f6ece4416494abc6454578044c165c0188f56c`, garns `0df24f2baf0538bbf541ce03315c213ece357626`, git show/diff  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only replacement reviewer. Filed verbatim by lane owner.

**Verdict: NO-GO** — one new P2 blocks scoped landing. I pre-commit to GO on resolving P2-3 as specified.

## 0. Evidence base

Verified immutable tuples and pin twice. Read Phase 6 records, prior Code report, remediation plan, probe, audit and discovery changes. Compared archived test ASTs. Logs passed 1,510 combined, 315 isolated, seven public and 1,156 dry. Retained and dry IDs matched exactly. Combined IDs include 354 legacy without duplicates.

## Problem, requirement provenance, and scope

Owner authorized test-only migration and separate active legacy discovery. PrivateAudit requires exact selected-path evidence. The existing resolver supports the following case. Compiler, applications and dependencies remain reference-only.

## 1. Findings

### [P2-3] Exact resource aliases disappear

`inspect_selection.rs:417–426` requires a dot after every root. Append to `SelectionInspectionTests.prefix`:

```garns
alias left.Rows as selected
world App { public shared inherit left as L }
create App as app
```

Baseline `check_selections` with in-memory parsed input accepts `selected` and `left.Rows` for Rows in app. Release probe reports complete but returns null for `selected`, causing `E_SELECTED_RESOURCE`. Include exact resource roots without member traversal. Assert identical evidence and successful audits for both paths, rejecting an alias to right.Rows.

## 2. Invariant analysis

| Prior Code finding | Independent release-binary stdin replay |
|---|---|
| P2-1 closed | Build and deployment expose `mainBuild.app`. Left matches owner 0, right differs as owner 1. Regression tests passed. |
| P2-2 closed | Qualified contacts/accounts retain owners 2/3 in app. Ambiguous Rows returns null. Regression passed. |

## 3. Risks and next action

Repair direct aliases. Retirement separately awaits mixed-suite behavior coverage and diagnostic fidelity decisions.
