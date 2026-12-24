# Consumers — CODE-AXIS REVIEW

**Review object:** Phase 6 `consumers.gyld.py` candidate, GWZ `500c1cdac346145effeefb5f5a4faffb17b7525d`, garns `48960e265d464016e659f09403caab37c548d460`  
**Baseline:** GWZ `ab86473fa7536c73fae5b1f439fc2716e021a074`, garns `3e3afffaafe64576cb22eab63daec556abbd39a7`, via git diff/show  
**Date:** 2026-12-24 AEDT  
**Axis:** Code and assertion parity. Independent, adversarial, read-only. No reliance on parallel review. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings. I pre-commit to GO on a revision resolving both as specified.

---

## 0. Evidence base

Verified both tuples and lock transition twice. Read workspace rules, architecture index, review-loop, all 40 changed files, Entry, PrivateAudit, Permanent and verdict, Acceptance18, DiagnosticsVerdict, historical frontend cases 888–889. Logs show 194 migrated, 1453 unit, 539 installed and 1429 historical passes. Probed native diagnostics in isolated wheel. Direct legacy probe lacked `yidl_dataclass`.

## Problem, requirement provenance, and scope

Owner requests assertion migration before retirement. Migration.scope retains undispositioned reference observations. Test, audit, evidence and pin changes are authorized. Compiler, fixtures and dependencies remain reference-only. Local test corrections suffice.

## 1. Findings

### [P2-1] Lost offending-name checks

`tests/test_frontend.py:160–166` replaces both `typo` message checks with columns. Wheel returns “invalid runtime predicate expression” twice. Historical cases check codes only. A regression dropping the offending identifier now passes. Preserve original message assertions in legacy inspection pending disposition, alongside native columns. Verify stripping `typo` fails each reference test.

### [P2-2] Provenance detached from diagnostic code

`tests/test_legacy_inspection.py:53–63` unions all related sites. Changing `E_MEMBER` to `E_NAME` while retaining `bad`, or moving `second` to an unrelated diagnostic, passes despite failing original assertions. Restore original code-filtered helper checks for both fixtures and verify those mutations fail.

## 2. Invariant analysis

Alias identity, nested type round-trips, swapped inherited constraints and named storage retain substantive checks. Approved acceptance changes have permanent controls.

## 3. Risks and next action

Correct both observations and re-review. Retirement separately remains blocked by 33 dry-run errors, private selection evidence and outstanding consumers.
