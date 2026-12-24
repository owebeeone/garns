# Inspection — STATE-AXIS REVIEW

**Review object:** `inspection.gyld.py`, candidate GWZ `3ec1582e67bfed82158eff538f3101cbea4ebae4`, garns `66b2ab5bafedc3ab1a8974dc826c233b43bb09e5`  
**Baseline:** GWZ `c9f6ece4416494abc6454578044c165c0188f56c`, garns `0df24f2baf0538bbf541ce03315c213ece357626`, git diff  
**Date:** 2026-12-24 AEDT  
**Axis:** State. Independent, adversarial, read-only. No reliance on parallel review. Filed verbatim by lane owner.

**Verdict: NO-GO** — three P2 findings.

## 0. Evidence base

Verified tuples and pins twice. Read Phase 6 mandate, PrivateAudit, prior verdicts, probe, audit diff, tests and logs. Ran release probe against in-memory sources.

## Problem, requirement provenance, and scope

Owner requires reliable private inspection before retirement. Correct probe and tests locally. Compiler and dependencies remain reference-only.

## 1. Findings

### [P2-1] Required relationships disappear

`inspect_selection.rs:182–220` misses `identity owner: right.Rows` without `optional`. Remove `optional` in selection-inspection modifier fixture. Only nested reference survives. Removing nested field too permits the stray owner. Resolve relationship declarations explicitly per `application.rs:150`; test both spellings and recompute corpus counts.

### [P2-2] Nested worlds disappear

Lines 280–328 enumerate file roots only. Move `create App as app` inside `deployment Main {create App as app world app store main=backend("postgresql","18")}`. Check passes with empty worlds. Traverse nested world creations and verify shared `left.Rows` remains reachable.

### [P2-3] Qualified bases collapse

Lines 103–109,157–159 flatten inherited names. `Both inherits Base[Text] as contacts, Base[Integer] as accounts` from `test_named_inheritance.py` yields `Both.Rows: InheritedAmbiguity`. Traverse qualified bases and verify both distinct resources.

## 2. Invariant analysis

1,504 unit and 312 isolated passes coexist with 31 removal errors.

## 3. Risks and next action

Repair and re-review. Retirement remains separately blocked.
