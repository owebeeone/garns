# Required73 — CODE-AXIS REVIEW

**Review object:** DRAFT `phase5/relationships/required73.gyld.py`, GARNS `090c66c3fe789b068285028998d1ea3e06c0d58a`, GWZ `8773f3038530b7dd3f9b3d2e9c048e66d8c13e93`  
**Baseline:** GARNS `60a822d`, GWZ `900ee22`, committed diffs. Tuple verified before and after.  
**Date:** 2026-12-22  
**Axis:** Code. Independent, adversarial, read-only, peer-blind. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Read workspace instructions, architecture index, parity948, delta73, required73, `test_runtime_repairs.py`, `query.rs` 269–390, `runtime.rs` 168–275 and 1220–1285, `navigation.rs` 22–47. Focused log showed six passes. Ran installed release probes.

## Problem, requirement provenance, and scope

Owner-authorized G1/D1 continuation addresses required shorthand failing query equality. Local Rust operand normalization fits scope. Tests, records and managed metadata accompany it. No external prerequisite or parser change needed.

## 1. Findings

### [P2-1] Policy identifier mistaken for optional modifier

`query.rs:357` searches every descendant token. In the new test replace `deletion cascade` with `deletion policy.optional`. Both check and analyze return `E_TYPE` for `edge.parent==owner`. Changing only `parent:Rows` to `parent:identity[Rows]` succeeds and roundtrips. Grammar lines 100–110 distinguish deletion paths from modifiers. Inspect the owning field block’s direct optional modifier. Regress both spellings through import and retain genuine optional rejection.

## 2. Invariant analysis

Separate creations of one provider rejected cross-instance equality and accepted matching bindings. Wrong owners failed.

## 3. Risks and next action

Correct the local modifier check and repeat focused review.
