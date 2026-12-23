# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `597bfa2a634d52164d96c87295ce3915c403d457`, GWZ `4bc0a916f754125edb0b9fccfe2492cf3719ff0e`, DRAFT `phase5/relationships/switchexitcollections.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via git show/diff. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two P2 findings block acceptance.

---

## 0. Evidence base

Carried forward unchanged authority, architecture index, Switch/Review, checkpoint, performance disposition, Python routing and committed README from round 8. Read round 8 report and remediation map, full delta since `b6d6d5d`, `defaults.rs:666–863`, installed help at every level and blocked-import harness (`routes8/routes`, 479 passes). Compared `routes8/isolated/bin/python -IB` against Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner authorized both repairs. Switch fidelity requires preserving checked graph observations and symbolic inputs. Both failures below admit local native checker corrections and regression tests. No dependency, infrastructure, Python, backend or Phase 6 prerequisite. Accepted timing disposition stands.

## 1. Findings

Use `/virtual/a.garns` as filename, mapping key and entry for `parse_document`, snapshot check/analyze and `from_documents`.

```garns
world App {
 record R[type T] {id:T X}
 resource Rows of R[Integer] {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

Phase 4 exposes both fields throughout. Installed selected analysis completes with exit 0. Locations relative to `native/resolver/src/resolved_graph/build/library/analysis/`.

### [P2-1] Nested object traversal bypasses symbolic optional unwrapping

`defaults.rs:821–837` calls `entry_type` before reaching `runtime/policy.rs:351–359`. X `x:object[Text,optional[list[T]]] default {a=[id]}` yields `E_CONSTRAINT` during library check and publication. Same with `assigned {a=[id]} on insert`, or `x:object[Text,optional[object[Text,T]]] default {a={b=id}}`. Concrete Text control passes. Apply matching optional payload handling at nested entries. Test complete reports and live/imported fields, retaining wrong-element rejection.

### [P2-2] Declaration proof drops conditional sibling evidence

`runtime/policy.rs:194–205` rejects conditional nodes despite field traversal checking both branches at 336–345. X `x:list[T] default [true?id:id]`, `x:list[T] default true?[id]:[id]` or `x:object[Text,T] default {a=true?id:id}` leaves library obligations and publication raises `E_INCOMPLETE`. Assignment control passes. Prove both arms against their inherited destination while retaining guard checks. Test live/imported fields and reject Missing or incompatible second arms.

## 2. Invariant analysis

| Prior IDs | Installed replay, respectively |
|---|---|
| R1 P2-1/2/3 | Modifiers, documentation, generic row passed |
| R2 P2-1/2/3/4 | Both headers, use, guards passed |
| R3 P2-1/2/3 | Suffixes, relationships, unary families passed |
| R4 P2-1/2/3/4 | Missing assignments rejected, suffixes, compound types, union passed |
| R5 P2-1/2/3/4/5/6 | Missing policies rejected, concatenation, trait, Box, comparison, conditional passed |
| R6 P2-1/2/3/4/5/6 | Callback edges, embedded/direct calls, list, Box, assignment passed |
| R7 P2-1/2 | Dynamic object and symbolic promotion passed |
| R8 Code P2-1 | All three defaults complete, open/concrete identities preserved through import |
| R8 State P2-1 | Three applied operands across three slots passed, corrupt brackets rejected |

Help retained defaults and proposal undo.

## 3. Risks and next action

Return both blockers and outstanding regression/application gates to owner. No Phase 6 advancement.
