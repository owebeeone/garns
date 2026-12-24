# Consumers — STATE-AXIS REVIEW

**Review object:** Phase 6 `consumers.gyld.py`, candidate GWZ `500c1cdac346145effeefb5f5a4faffb17b7525d`, garns `48960e265d464016e659f09403caab37c548d460`  
**Baseline:** GWZ `ab86473fa7536c73fae5b1f439fc2716e021a074`, garns `3e3afffaafe64576cb22eab63daec556abbd39a7`, via `git show` and `git diff`  
**Date:** 2026-12-24 AEDT  
**Axis:** State, discovery and evidence preservation. Independent, adversarial, read-only. The other axis runs in parallel. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block. I pre-commit to GO on a revision resolving both as specified.

---

## 0. Evidence base

Verified both tuples and pins at start and end. Read repository rules, architecture index, Phase 6 entry, PrivateAudit, permanent and diagnostics verdicts, acceptance18, consumers, 40-file diff and static inventories. Inspected migrated, unit, routeslog, traceout and dry results. Used isolated in-memory probes. Legacy wheel replay lacked `yidl_dataclass`.

## Problem, requirement provenance, and scope

The owner requested audit and assertion migration before removal. Entry and Migration.scope require preserving unresolved observations. Both corrections fit tests and tooling. Compiler and dependencies remain reference-only.

## 1. Findings

### [P2-1] Directory errors silently certify zero consumers

`tools/audit_compiler_consumers.py:16–23,88–96` uses `os.walk` without `onerror`. With the checkout marker readable, patching `os.scandir` to raise `PermissionError` returned **0** from strict `main()` despite known consumers. Propagate traversal failures and regression-test denied root and nested directories for nonzero status.

### [P2-2] Offending-name evidence disappeared

Baseline `tests/test_frontend.py:157–160` required `typo` in both matching diagnostic messages. Candidate lines 161–166 substitute columns. Both wheel messages read `invalid runtime predicate expression`. Historical cases 888–889 check codes only. Preserve both original message checks in `test_legacy_inspection.py` pending disposition. Verify replacing either message with generic text fails that control.

### [P3-1] Provenance can come from unrelated errors

`tests/test_legacy_inspection.py:53–63` unions all diagnostics. Moving creation links to an unrelated error still passes. Restore `E_MEMBER` and `E_NAME` filtering respectively and test misattributed links.

## 2. Invariant analysis

194 migrated and 1,453 unit tests passed. Dry removal exposed 31 discovery failures and two inventory errors, consistent with static reachability.

## 3. Risks and next action

Correct the scoped findings. Retirement remains blocked independently by private selections, legacy assertions and tooling.
