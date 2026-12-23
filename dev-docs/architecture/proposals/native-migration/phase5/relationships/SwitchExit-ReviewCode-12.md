# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `81ef4d9792942d130b1421cafdd79ce4da54c630`, GWZ `e2421f01c871b5e65cdb0ae9d514684172ac9df2`, DRAFT `phase5/relationships/switchexitaliasitems.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via git show/diff. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — four additional P2 findings block acceptance.

---

## 0. Evidence base

Carried forward unchanged Switch/Review authority, checkpoint, performance disposition, Python routing and committed README. Read replay maps, round 11 reports, delta since `a7ce7a5`, installed help, blocked-import harness and graph validation. Compared `routes10/isolated/bin/python -IB` against Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`.

## Problem, requirement provenance, and scope

Owner authorized alias and contextual-item repairs. Switch fidelity requires actual arguments, declared identities and exact round trips. Findings concern native graph representation and validation. No dependency, Python, backend or Phase 6 prerequisite. No attribution of every failure to this delta.

## 1. Findings

Use `/virtual/a.garns` for `parse_document`, `from_documents` and `from_graph_json(g.to_json())`. All examples pass strict library and selected reports. Phase 4 exposes the fields. Locations relative to `native/resolver/src/resolved_graph/`.

```garns
world App {
 P
 record R[type T] {id:T x:X}
 resource Rows of R[Integer] {identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

### [P2-1] Import rejects valid alias-to-formal fields

P `alias Same[type U]=U`, X `Same[T]`. Live publication succeeds. `import.rs:1557–1562` rejects its own export with `E_GRAPH_FORMAT`. Locally admit valid type-formal alias targets. Assert open T, applied Integer and exact reimport, retaining malformed-target rejection.

### [P2-2] Unused actual arguments lack symbolic publication

P `alias Const[type U]=Text`, X `Const[list[T]]`. `build/publication.rs:191–221,243–246` prepares only the target’s dependency tree. The unused argument reaches `build.rs:763`, raising `E_GRAPH_UNSUPPORTED`. Publish actuals independently. Verify imported list arguments containing T and Integer respectively.

### [P2-3] First-token alias detection misidentifies field types

P `alias L[type U]=list[U]`. `build/publication.rs:225–258` loses L for `(L[T])` and incorrectly reports L with a tuple argument for `L[Integer]|Text`. Reversing arms restores the union. Use resolved outer declaration identity. Assert grouped alias and both union orders live/imported.

### [P2-4] Alias expansion skips union packs

Same P, X `L[T]|Text` or `Text|L[T]`. `build/library/aliases.rs:13–38` leaves nonpending pack nodes untouched. Publication raises `E_GRAPH_UNSUPPORTED`. Traverse packed symbolic arms and assert both orders through import. P2-2/4 concern representation design.

## 2. Invariant analysis

| Prior P2 IDs | Installed replay |
|---|---|
| R1–3, all | Modifiers, documentation, headers, guards, use, relationships, generic rows passed |
| R4–6, all | Missing policies rejected, compound types, unions, traits, callbacks and Box passed |
| R7–8, all | Dynamic object, optional promotion and collection defaults passed |
| A–C R9, all | Nested policies, branches and external syntax passed |
| R10 1–3 | Repeated promotion, absence and empty collections passed |
| R11 Code 1 | Original aliases passed, Flip actual order preserved |
| R11 State 1 | Nullable lists and empty descendants passed, invalid siblings rejected |

D recorded 488 blocked-route passes and 13 complete graphs. Help retained defaults and undo.

## 3. Risks and next action

E remains blocked. Return findings and outstanding regression verification to owner. No Phase 6 advancement.
