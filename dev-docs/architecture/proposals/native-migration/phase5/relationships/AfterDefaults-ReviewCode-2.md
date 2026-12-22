# AfterDefaults — CODE-AXIS REVIEW 2

**Review object:** DRAFT afterdefaults.gyld.py, GARNS af4e3cda53e45f32a05e3dce911179c53a683bc7, GWZ dd405d9b9a609f0d2bd7bd32a0d61c7aaa532575  
**Baseline:** 70a2312 / b53250c, focused committed diffs from 0518a1e / e606f34  
**Date:** 2026-12-23 AEDT  
**Axis:** Code. Independent, adversarial, read-only. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: GO** — no open Code findings.

## 0. Evidence base

Verified both SHAs at entry and exit. Read `AfterDefaults-RemPlan.md`, DRAFT, keyless amendment, `runtime/query.rs:111–224`, `runtime.rs:1460–1475`, changed regression tests and focused log `t` (nine passed). Replayed synthetic installed-candidate probes in both modes.

## Problem, requirement provenance, and scope

Owner-authorized source queries require distinct outputs under queries9.gyld.py. Local resolver corrections preserve the existing single-resource boundary and builtin diagnostics. Keyless syntax remains proposed. No dependency, parser, SQL or Python product changes.

## 1. Closure

| Finding | Result | Evidence |
|---|---|---|
| Code P2-1 | Closed, local | Original `from Rs as r show label=r.id,label=r.name` now reports `E_COLLECTION_PROJECTION` in both modes. Distinct labels pass. |

## 2. Invariant analysis

Repeated identical expressions with duplicate labels also fail. Declared pure calls pass while builtin `length` retains `E_NATIVE_REPORT_UNSUPPORTED`. Resource ordering rejects distinct integer intents, including grouped operands, and admits same-intent and literal comparisons.

## 3. Risks and next action

Existing graph limitations remain documented. Merge verdicts and verify broader gates before recording acceptance.
