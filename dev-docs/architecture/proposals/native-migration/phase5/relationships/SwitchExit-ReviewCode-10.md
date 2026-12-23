# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `04ac16e1b50b2d763df6a3f53677213b9d21b5cf`, GWZ `3050584b195086d28264c6ffe419a6c143c1b817`, DRAFT `phase5/relationships/switchexitnested.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via git show/diff. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three additional P2 findings block acceptance.

---

## 0. Evidence base

Carried forward unchanged Switch/Review authority, checkpoint, performance disposition, Python routing and committed README. Read round 9 report, remediation map, delta since `77ed476`, `defaults.rs:310–419,821–900`, `runtime/policy.rs:202–424`, nullable and empty-list tests, installed help and blocked-import harness. Compared `routes9/isolated/bin/python -IB` against Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner authorized surrounding combinations. Switch fidelity requires preserving concrete selected graph access. All additional failures below admit local native resolver corrections and tests. No evidence they originated in this delta. No dependency, Python, backend or Phase 6 prerequisite. Accepted timing disposition stands.

## 1. Findings

Use `/virtual/a.garns` for `parse_document`, snapshot check/analyze and `from_documents`.

```garns
world App {
 record R[type T] {id:T X}
 resource Rows of R[Integer] {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Phase 4 exposes both fields throughout. Native selected analysis completes with exit 0. Locations relative to `native/resolver/src/resolved_graph/build/library/analysis/`.

### [P2-1] Symbolic sibling promotion stops after one optional

`runtime/policy.rs:281–282`. X `x:optional[optional[T]] default id` or `x:list[optional[optional[T]]] default [id]` raises `E_ARGUMENT_KIND` during publication. Direct assignment also fails. Traverse successive optional destinations until exact equality. Assert both public routes and imported fields, rejecting reverse conversion.

### [P2-2] Conditional absence loses optional proof

`runtime/policy.rs:206–219`. X `x:list[optional[T]] default [true?id:null]` raises `E_INCOMPLETE`. Assignment publishes. Preserve absence compatibility for known optional destinations during publication while retaining genuine library obligations. Test both arm orders and nonnullable rejection.

### [P2-3] Empty collection checks reject symbolic publication

`defaults.rs:345–379,399–416,888–889`. X `x:list[T] assigned [] on insert` passes both reports complete then raises `E_INCOMPLETE`. `x:object[Text,T] assigned {} on insert` raises `E_CONSTRAINT`. Preserve established collection shape when publishing open families alongside checked applications. Test empty and nonempty arms, wrong carriers and imported fields.

## 2. Invariant analysis

| Prior P2 IDs | Installed replay |
|---|---|
| R1 1–3 | Modifiers, documentation, generic row passed |
| R2 1–4 | Both headers, use, guards passed |
| R3 1–3 | Suffixes, relationships, unary families passed |
| R4 1–4 | Missing assignments rejected, suffixes, compound types, union passed |
| R5 1–6 | Missing policies rejected, concatenation, trait, Box, comparison, conditional passed |
| R6 1–6 | Callback edges, embedded/direct calls, list, Box, assignment passed |
| R7 1–2 | Dynamic object and promotion passed |
| R8 1 | Three collection defaults passed |
| A. R9 Code 1 / State 1 | Nested optional defaults and assignment passed |
| B. R9 Code 2 | Conditional cases passed, invalid guards/arms rejected |
| C. R9 State 2 | Nine external forms round-tripped, corrupted keywords rejected |

D. Combination logs improved from 82/153 to 153/153. Blocked routes passed 482 tests. `appsout` records 13 complete graphs. Help retained defaults and undo.

## 3. Risks and next action

E remains blocked. Return additional findings and outstanding gate verification to owner. No Phase 6 advancement.
