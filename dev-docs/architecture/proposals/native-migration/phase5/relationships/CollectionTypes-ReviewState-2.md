# CollectionTypes — STATE-AXIS REVIEW

**Review object:** `phase5/relationships/collectiontypes.gyld.py` DRAFT, remediation 1  
**Baseline:** GWZ `011da8a..4a03186858cdba12cb7d120c76968fb4de4a49fc`, GARNS `724ea75..456d308684ad7c509ca882e85e3bbfda34bfb58c`. Verified both HEADs before and after inspection.  
**Date:** 2026-12-22  
**Axis:** Fail-closed graph import and session integrity. Independent, adversarial, read-only. The parallel review did not inform this verdict. Filed verbatim by the lane owner.

**Verdict: GO** — one local P2 closed. No open State findings.

---

## 0. Evidence base

Read `CollectionTypes-RemPlan.md` and committed changes since `bb919db`, including `import.rs` lines 1950–1979 and `test_recursive_union.py` lines 76–106. Ran all six recursive union tests through isolated installed Python and `runpy`. All passed.

## Problem, requirement provenance, and scope

Owner-authorized collection recursion requires finite checked graph links. The DRAFT requires residual cycle validation. Malformed builtin arguments previously hid edges from that validation. Local importer checks and regression tests preserve legitimate family records without wire, dependency, parser or SQL changes. No additional prerequisites.

## 1. Closure table

| Finding | Replay and disposition |
| --- | --- |
| State P2-1 | Closed. Published `type J = null \| list[J]`, replaced null with J, duplicated the union pack and set sequence length to `"2"`. Import now reports `E_GRAPH_FORMAT` for the malformed alternatives pack. The single-pack control rejects unguarded recursion. |

## 2. Invariant analysis

Pack-plus-declaration and optional-with-pack mutations also failed closed. The intact graph imported successfully. Both alternative orders and shared list slots passed regression tests. Analyze/check/analyze preserved independent `E_NAME` and inner `E_ALIAS_CYCLE` failures. Nested optional/list and null/list graphs round-tripped. Two generic bindings checked successfully.

## 3. Risks and next action

Generic publication still reports the documented `E_GRAPH_UNSUPPORTED`. Amended aggregate logs were unavailable during inspection. Reconcile those gates separately before any phase decision.
