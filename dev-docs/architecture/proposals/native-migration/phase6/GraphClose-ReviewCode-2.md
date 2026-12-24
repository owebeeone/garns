# GraphClose — CODE-AXIS RE-REVIEW

**Review object:** GWZ `133311a5997a5934af31d05eb1835db1ba2225eb`, garns `75d26eb429e2caef5a7f07404eb47ea17269e2c4`, Phase 6 candidate  
**Baseline:** GWZ `d68697d9c1dddf6ce11fb48fb7ddfcd0b1e39553`, garns `dc75bdbe854a501931911f8d970fd6d6e84ba32c`  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, peer-blind, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — one P2 remains open.

## 0. Evidence base

Verified tuples and pins before and after. Read `GraphClose-RemPlan.md`, `graphrepair.gyld.py`, importer and test diffs. Ran `graphs-c/clean/bin/python -IB` probes.

| Prior finding | Result |
|---|---|
| P2-1 | Original substitution rejected. Missing-binding variant still accepted. |
| P2-2 | Closed. Detached nested graph round-trips identically and sibling redirection fails. |

## Problem, requirement provenance, and scope

Owner-directed graph repair requires preserving redirection rejection. Local importer and test changes suffice. No dependency or interface expansion required.

## 1. Findings

### [P2-1] Missing query binding bypasses creation validation

`native/resolver/src/resolved_graph/import.rs:3018–3056,3083–3097` checks creation ownership only when query bindings supply a module. In the direct `context_graphs.rs` fixture rename `second` to `D`. Redirect expression references from `app.first.Data/Rows` to `app.D.Data/Rows`. Import rejects. Set `app.read.find.bindings` to its empty `arguments` sequence. Import now succeeds despite `Reads[first]`. Derive required component formals from the owning creation before lexical fallback. Reject missing or mismatched bindings and retain both controls.

## 2. Invariant analysis

Both mixed type/component parameter orders and forwarded components round-tripped. All 13 logged applications passed.

## 3. Risks and next action

Repair the remaining bypass and rerun ownership probes.
