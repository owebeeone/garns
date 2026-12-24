# Consumers — CODE-AXIS RE-REVIEW

**Review object:** Phase 6 `consumersrepair.gyld.py` candidate, GWZ `0d3450ab8ddd2cdfdf748ddd149ca078fb4af5e4`, garns `77f6d8b0466b40c9d4de88d6a040b729c068cf87`  
**Baseline:** GWZ `ab86473fa7536c73fae5b1f439fc2716e021a074`, garns `3e3afffaafe64576cb22eab63daec556abbd39a7`, via git show/diff. Focused correction from garns `48960e265d464016e659f09403caab37c548d460`.  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and assertion parity. Independent, adversarial, read-only. No reliance on parallel review. Filed verbatim by lane owner.

**Verdict: GO** — both prior Code findings closed. No new findings.

---

## 0. Evidence base

Verified both tuples and GWZ pin at start and end. Read prior reports, remediation plan, repair record and complete seven-file correction. Examined `checkmut`, `mutations`, `legacy_resolution.py:10–33` and `test_legacy_inspection.py:51–73`. Independently exercised corrected assertion methods against synthetic diagnostic reports in memory. Logs show 1,457 unit and 194 migrated tests passed.

## Problem, requirement provenance, and scope

The owner requested consumer audit and assertion migration before retirement. Migration.scope preserves outstanding reference observations. Local test corrections restore missing evidence. Audit traversal errors now propagate through `os.walk` and produce an explicit failure. Compiler, applications and dependencies remain unchanged and reference-only. No expanded prerequisites.

## 1. Closure table

| Finding | Result | Independent counterexample |
|---|---|---|
| P2-1 | Closed | Both original messages passed. Replacing either with generic text failed its matching assertion. Native column checks remain. |
| P2-2 | Closed | Both original provenance reports passed. Changing `E_MEMBER` to `E_NAME` or moving `second` to unrelated `E_MEMBER` failed. |

## 2. Invariant analysis

The restored helper filters by code before checking locations, messages and related declarations. Mutation receipts agree with independent probes. Root and nested directory denial controls cover the traversal correction.

## 3. Risks and next action

Accept this scoped migration subject to the parallel verdict. Retirement remains blocked by 33 dry-removal errors, private selection evidence and outstanding consumers.
