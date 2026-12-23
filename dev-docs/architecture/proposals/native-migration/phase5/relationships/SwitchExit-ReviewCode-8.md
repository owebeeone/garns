# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `d1f42a63c289df8ef991397234a5874cad2d928b`, GWZ `0faadfabfadf31b44cdc6b2ae140b2f2abf0cc5c`, DRAFT `phase5/relationships/switchexitproofs.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via git show/diff. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one P2 blocks acceptance.

---

## 0. Evidence base

Read workspace rules, architecture index, Switch/Review, result Authority, checkpoint, report/read/performance dispositions, SwitchExit records, Code reviews 1–7, remediation map, committed README and installed help at every level. Inspected Python dispatch and snapshots, Rust changes since `b3c96f4`, grammar, `import.rs:1892–2215`, `test_switch_fields.py:1–393`. Reviewed blocked-import harness, corrected `routes7/recheck` (477 passes), `cleanout` (13 complete). Compared `routes7/isolated/bin/python -IB` with Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner authorized five repairs. Switch fidelity requires preserving symbolic and applied graph observations. The installed regression below requires a local native resolver proof correction and tests. No dependency, infrastructure, Python, backend or Phase 6 prerequisite. Accepted timing disposition stands.

## 1. Findings

### [P2-1] Declaration proof loses symbolic sibling evidence inside collection defaults

`native/resolver/src/resolved_graph/build/library/proofs.rs:30–36,84–88,171–183` tests the whole default as a sibling path. The collection’s formal payload consequently remains pending despite successful leaf checks in `analysis/runtime/policy.rs:282–312`.

```garns
world App {
 record R[type T] {id:T X}
 resource Rows of R[Integer] {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Substitute `x:list[T] default [id]`, `x:set[T] default {id}` or `x:object[Text,T] default {a=id}`. Use `/virtual/a.garns` for `parse_document`, mapping key and entry. Snapshot check reports pending type bindings. Selected analysis completes with exit 0. `from_documents` raises `E_INCOMPLETE: pending selected obligations`. Phase 4 exposes both fields throughout. List and object assignment controls publish.

Propagate proved element compatibility through matching constructors. Require both public routes and imported views to expose open and concrete fields, retaining missing-name and incompatible-element rejection.

## 2. Invariant analysis

| Prior IDs | Fresh installed replay, respectively |
|---|---|
| Code R1 P2-1/2/3 | Modifiers, documentation, generic row passed |
| R2 P2-1/2/3/4 | Both headers, use, true/false guards passed |
| R3 P2-1/2/3 | Suffixes, relationship modifiers, unary families passed |
| R4 P2-1/2/3/4 | Missing assignments rejected, suffixes, compound types, union passed |
| R5 P2-1/2/3/4/5/6 | Missing policies rejected, concatenation, trait, Box, comparison, conditional passed |
| R6 P2-1/2/3/4/5/6 | Callback edges, embedded/direct calls, list, Box binding, assignment passed |
| R7 Code P2-1/2 | Dynamic object, symbolic default and optional promotion passed |
| R7 State 1/2/3 | Comparison and supports passed in three slots. Corrupt operators, keyword and precedence rejected |

Successful graphs reimported exactly. Help exposed defaults and proposal undo. README covered installation/removal.

## 3. Risks and next action

Return P2-1 and remaining gate verification to the owner. No Phase 6 advancement.
