# Literals948 — STATE-AXIS REVIEW 2

**Review object:** DRAFT `relationships/literals948.gyld.py`, GARNS 072d6107fecb93dbd7effc198937060397bf0b43, GWZ 922a740d07c2ebf0019c767e57908765c1fa952b  
**Baseline:** GARNS cd81cf1, GWZ 2d10bf4, committed diffs including remediation from aeb4adf  
**Date:** 2026-12-22  
**Axis:** Checked state and graph integrity. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: GO** — one local P2 closed. No open findings.

## 0. Evidence base

Verified both HEADs before and after. Read `Literals948-RemPlan.md`, revised `tests/test_literal_repairs.py`, publication and defaults diffs, `import.rs` lines 2450–2518 and conditional validation. Focused logs show four and six passing tests. Ran isolated installed release probes.

## Problem, requirement provenance, and scope

Owner-approved parity948 requires supported H2 conditionals to survive graph transport. Exact identity checks previously rejected transparent carriers. Existing Rust carrier comparison and bounded Boolean traversal suffice. A3/C3/H2 edits stay within resolver, tests, evidence and managed lock scope. Parser, dependencies, application and SQL remain reference-only.

## 1. Prior finding closure

| ID | Independent replay | Disposition |
|---|---|---|
| State P2-1 | Boolean alias guard `x ? 1 : 2` and Text alias `true ? x : "a"` both checked, analyzed and roundtripped byte-identically | Closed |

## 2. Invariant analysis

Reversed branches and chained aliases roundtripped. Repeated same-session graph imports rejected a forged Boolean result on Integer branches with E_GRAPH_FORMAT. Invalid guards and incompatible branches failed E_TYPE. Wrong enum owners, missing variants, nested missing values and duplicate keys failed closed. Nested heterogeneous JSON passed.

## 3. Risks and next action

Merge focused verdicts after suite and corpus reconciliation. No Phase 5 exit inferred.
