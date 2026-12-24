# Consumers — STATE-AXIS REVIEW 2

**Review object:** Phase 6 `consumersrepair.gyld.py`, GWZ `0d3450ab8ddd2cdfdf748ddd149ca078fb4af5e4`, garns `77f6d8b0466b40c9d4de88d6a040b729c068cf87`  
**Baseline:** GWZ `ab86473fa7536c73fae5b1f439fc2716e021a074`, garns `3e3afffaafe64576cb22eab63daec556abbd39a7`. Focused `git diff` from garns `48960e265d464016e659f09403caab37c548d460`.  
**Date:** 2026-12-24 AEDT  
**Axis:** State, discovery and evidence preservation. Independent, adversarial, read-only. No reliance on parallel review. Filed verbatim by lane owner.

**Verdict: GO** — all three prior findings closed. No new findings. Migration checkpoint only.

---

## 0. Evidence base

Verified both tuples and GWZ pins at start and end. Read both prior reports, remediation plan, repair record, seven-file correction diff, `checkmut`, `mutations`, unit, migrated and dry logs. Independently injected traversal errors and synthetic diagnostic mutations using isolated Python.

## Problem, requirement provenance, and scope

The owner requested consumer audit and assertion migration before retirement. Migration.scope requires preserving unresolved observations. Corrections restore evidence and prevent incomplete scans from returning success. Changes remain within tests, tooling and review records. Compiler, applications and dependencies remain unchanged.

## 1. Prior-finding closure

| ID | Result | Independent evidence |
|---|---|---|
| P2-1 | Closed | Denying `os.scandir` at root or `tests` produced exit 2 with the denied path. |
| P2-2 | Closed | Both generic-message substitutions failed the restored `typo` assertions. Native column assertions remain. |
| P3-1 | Closed | Changing `E_MEMBER` to `E_NAME` and moving `second` to an unrelated `E_MEMBER` each failed the corresponding provenance control. |

## 2. Invariant analysis

The scanner aborts before emitting partial witnesses. Reference controls filter diagnostics by code. Logs confirm 1,457 unit and 194 migrated tests passed. Dry removal still produces 33 errors across 1,080 discovered tests.

## 3. Risks and next action

Accept the scoped correction. Keep retirement blocked pending remaining consumers, private selection evidence and assertion-level disposition.
