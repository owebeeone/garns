# GraphClose — CODE-AXIS RE-REVIEW

**Review object:** GWZ `d109b896ab10d2823cad6c44ed33a51526ab11e3`, garns `2cf3636643cf4724474b9267267ed6995c766889`, Phase 6 candidate  
**Baseline:** GWZ `d68697d9c1dddf6ce11fb48fb7ddfcd0b1e39553`, garns `dc75bdbe854a501931911f8d970fd6d6e84ba32c`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, peer-blind, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — one localized P2 remains.

## 0. Evidence base

Verified tuples and pins before and after. Read `GraphClose-RemPlan-3.md`, `graphpositions.gyld.py`, importer and regression diffs. Ran `graphs-f/clean/bin/python -IB` probes.

| Prior finding | Result |
|---|---|
| P2-1 | Direct substitution, omission and formal permutation rejected. Captured component substitution succeeds. |
| P2-2 | Closed. Detached nested round-trip and sibling rejection pass. |

## Problem, requirement provenance, and scope

Owner requires preserving graph redirection rejection. Local importer and regression changes remain sufficient.

## 1. Findings

### [P2-1] Captured component bypasses owning creation

`native/resolver/src/resolved_graph/import.rs:2938–2985` excludes captures from local positions without checking their declaring creation. Use the existing `Data` fixture with:

```garns
module Outer[component D:Data] {
  public module Reads[type T] {query find(){from D.Rows as r show r}}
  public create Reads[Text] as inner}
world App {public create Data as first public create Data as D
  public create Outer[first] as reader public create Outer[D] as other}
```

Redirect `first.Data/Rows` expression links to `D.Data/Rows`. Import rejects. Copy `other.inner`’s `Reads` and `find` bindings onto `reader.inner`’s corresponding declarations. Import succeeds despite unchanged `reader.Outer[first]`. Validate captured component bindings against their declaring enclosing creation. Require rejection and retain the unmodified round-trip. This is a localized ownership defect.

## 2. Invariant analysis

All 13 logged applications passed. Both valid capture controls round-tripped.

## 3. Risks and next action

Close captured-provider substitution before acceptance.
