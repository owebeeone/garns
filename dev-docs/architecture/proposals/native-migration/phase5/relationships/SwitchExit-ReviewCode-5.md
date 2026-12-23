# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `50b4bee3aa15080e77818ed8598b17ed00034afa`, GWZ `ac583f9e9459ce7062886b311f07d1172867facd`, DRAFT `phase5/relationships/switchexitrepair4.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via `git show`, `git diff` and inspection. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — six P2 findings block acceptance.

---

## 0. Evidence base

Read workspace rules, architecture index, Switch/Review, application requirements, controlling dispositions, prior Code reviews, remediation maps, committed README and installed help. Inspected Python routes, native checker/publication/import, delta from `0ea6e1f` and tests. Compared `routes4b/isolated/bin/python -IB` against Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner authorized native checker and graph fidelity repairs. Switch, OutputAndPending and CompleteVsPassed require preserved observations and diagnostics. Existing installations demonstrate regressions. Remedies belong in GARNS native code and tests. No Python, dependency, infrastructure, backend or Phase 6 prerequisite. Timing disposition stands.

## 1. Findings

Use `/virtual/a.garns` as filename, key and entry for `parse_document`, snapshots check/analyze and `from_documents`. Omit unused placeholders.

```garns
world App {
 P
 record R {id:Text X}
 resource Rows of R {identity(id) supplied unique(id) Y}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Locations relative to `native/resolver/src/resolved_graph/`. Phase 4 exposes Rows except finding 1, where it rejects `E_NAME`.

### [P2-1] Relationship blocks escape checking

`build/library.rs:584–599` descends only into use blocks. X `identity parent:identity[Rows] {assigned Missing on insert}` or Y `identity parent:Rows {assigned Missing on insert}` passes both reports complete, exits zero and publishes. Same for X with `{default Missing}`. Locally check relationship modifiers and require `E_NAME` throughout.

### [P2-2] Runtime assignments treated as constants

`build/library.rs:775–777,829`, `build/library/analysis/calls.rs:18–35`. X `x:Text assigned id ++ "x" on insert` yields `E_CONSTANT_RUNTIME` throughout. Locally resolve compound runtime expressions. Test sibling concatenation and missing operand rejection.

### [P2-3] Trait body whitelist rejects guarded families

`build/library.rs:708–717`. P `trait A[type T] requires evaluate(true) {x:T}` yields `E_NATIVE_REPORT_UNSUPPORTED` throughout. Locally check guarded traits and retain guard and formal through import.

### [P2-4] Symbolic fields exclude user families

`build/library.rs:1749–1762`. P `record Box[type U]{v:U}`, replace R with `record R[type T]{id:T x:Box[T]}`, Rows of `R[Integer]`. Analysis complete, publication `E_INCOMPLETE`. Architectural representation gap. Preserve open and applied Box bindings through import.

### [P2-5] Resource predicates reject literal comparisons

`import.rs:1943–1947,2149–2150`. Y `use Text as x requires 1==1` passes both reports complete then raises `E_GRAPH_UNSUPPORTED`. Locally admit checked comparisons and round-trip constraints while rejecting malformed operators.

### [P2-6] Conditional defaults rejected

`build/library.rs:337–366,822`. X `x:Text default true?"a":"b"` yields `E_CONSTANT_UNSUPPORTED` throughout. Locally handle conditional defaults. Verify both selections, invalid operands and imported field access.

## 2. Invariant analysis

| Prior Code | Installed closure |
|---|---|
| R1 P2-1 | Modifiers/defaults passed, invalid controls rejected |
| R1 P2-2 | Documentation retained |
| R1 P2-3 | Both orders and sharing passed |
| R2 P2-1 | Record headers passed |
| R2 P2-2 | Resource headers passed |
| R2 P2-3 | Bare use retained origin |
| R2 P2-4 | True/false guards correct |
| R3 P2-1 | Use suffixes passed |
| R3 P2-2 | Relationship targets preserved |
| R3 P2-3 | Unary bindings passed |
| R4 P2-1 | Both missing assignments rejected |
| R4 P2-2 | Three resource suffixes passed |
| R4 P2-3 | Object/list arguments preserved |
| R4 P2-4 | Union arms preserved |

Wrong version rejected. Blocked routes logged 464 passes. Thirteen application entries showed complete. Help exposed defaults and proposal undo. README covered installation/removal.

## 3. Risks and next action

Return blockers and outstanding gate verification to owner. No Phase 6 advancement.
