# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `2bb26f040786d3c2c2f271a0f65d18690d501cef`, GWZ `e096cca39343571908822f6b7d7237689159f2b1`, DRAFT `phase5/relationships/switchexitpolicies.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via git show/diff and direct inspection. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block acceptance.

---

## 0. Evidence base

Read workspace rules, architecture index, Switch/Review, result Authority, checkpoint, report/read/performance dispositions, SwitchExit records, Code reviews 1–6, remediation map, committed README and installed help at every level. Inspected Python routing, Rust delta since `7285d63`, blocked-import harness and recheck log (473 passes). Compared `routes6/isolated/bin/python -IB` against Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

The owner authorized all nine repairs beginning with symbolic assignment. Switch fidelity requires preserved graph observations and selected/library outcomes. Installed failures below require native GARNS checker changes and tests. No dependency, infrastructure, Python semantics, backend or Phase 6 prerequisite. Accepted timing disposition stands.

## 1. Findings

Use `/virtual/a.garns` as filename, mapping key and entry for `parse_document`, snapshots check/analyze and `from_documents`.

```garns
world App {
 record R {id:Text X}
 resource Rows of R {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Phase 4 exposes both fields throughout. Locations relative to `native/resolver/src/resolved_graph/build/library/analysis/`.

### [P2-1] Runtime object entries checked as constants

`runtime/policy.rs:250–283`, `defaults.rs:820–828,861–865`. X `x:object[Text,Text] assigned {a=id} on insert` yields `E_ARGUMENT_KIND` throughout. Literal `"ok"` passes. Local correction: check dynamic binding values in the sibling frame. Require successful reports and imported fields, retaining rejection of Missing and wrong types.

### [P2-2] Symbolic sibling compatibility restricted to exact assignments

`runtime/policy.rs:232–249,329–340`. Use `record R[type T]{id:T X}` and `Rows of R[Integer]`. X `x:T default id` or `x:optional[T] assigned id on insert` passes both reports, exits zero, then publication raises `E_ARGUMENT_KIND`. Local correction: preserve provable sibling compatibility during open-family publication across defaults and optional promotion. Assert open and imported concrete fields, rejecting missing and incompatible inputs.

## 2. Invariant analysis

| Earlier Code IDs | Installed closure, respectively |
|---|---|
| R1 P2-1/2/3 | Five modifiers, documentation, mixed generic rows passed |
| R2 P2-1/2/3/4 | Record headers, resource headers, use, true/false guards passed |
| R3 P2-1/2/3 | Three suffixes, relationship modifiers, unary and unused families passed |
| R4 P2-1/2/3/4 | Missing assignments rejected, resource suffixes, compound applications, union passed |
| R5 P2-1/2/3/4/5/6 | Missing policies rejected, concatenation, guarded trait, Box, comparison, conditional arms passed |
| R6 P2-1 | Assignment and conditional callback edges retained |
| R6 P2-2 | Embedded callback passed |
| R6 P2-3 | Direct sibling callback passed |
| R6 P2-4 | Runtime list passed, Missing rejected |
| R6 P2-5 | Explicit Box binding preserved live/imported |
| R6 P2-6 | Identical symbolic assignment passed, Missing rejected |

Successful graphs reimported exactly. Wrong version rejected. Help exposed defaults and proposal undo. README covered installation/removal.

## 3. Risks and next action

Return blockers and outstanding gate verification to owner. No Phase 6 advancement.
