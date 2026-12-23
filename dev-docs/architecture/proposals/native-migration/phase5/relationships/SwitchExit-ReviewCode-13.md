# Phase 5 Switch — CODE-AXIS REVIEW

**Review object:** GARNS `c38af122726a3834119d9529b24b09b77415d33d`, GWZ `66b672a320865dd065777009b1115c463438b1e7`, DRAFT `phase5/relationships/switchexitaliasidentity.gyld.py`  
**Baseline:** GARNS `c1e0141`, GWZ `f75e1f3`. Committed sources via git show/diff. Both HEADs verified unchanged before and after.  
**Date:** 23 December 2026  
**Axis:** Code and Surface. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three additional P2 findings block acceptance.

---

## 0. Evidence base

Read Switch/Review, checkpoint, authority, report and performance rulings, route inventory, alias design and controls, replay maps, R12 Code, delta since `0d016f5`, native publication and import, Python routing, committed README and installed help. Compared `routes10/isolated/bin/python -IB` against Phase 4 `release/unit-env/bin/python -B` in `exit/legacy`. Replayed 48 switch-field tests with temporary files replaced by in-memory snapshots. The separate blocked-route log records 496 passes including source acquisition.

## Problem, requirement provenance, and scope

Owner authorized native alias redesign and historical transparent actual sharing. Switch fidelity and `garns/resolved_graph/api.py:49–77` require declared identity and bindings. Local native publication and checked dependency corrections suffice in scope. No dependency, backend, Python or Phase 6 prerequisite. No claim all failures originated in this delta.

## 1. Findings

Use `/virtual/a.garns` for `parse_document`, snapshot strict check/analyze, `from_documents` and JSON reimport. Both reports exit 0. Inspect open R and Rows.row_type. Locations relative to `native/resolver/src/resolved_graph/build/`.

```garns
world App {
 P
 record R[type T]{id:T x:X}
 resource Rows of R[Integer]{identity(id) supplied unique(id)}
 query q(){select {Rows}}
}
create App as app build mainBuild {world app}
```

### [P2-1] Applied aliases discard formal bindings

P `alias Same[type U]=U`, X `Same[T]`. `publication/field_types.rs:139–146` defaults bindings to empty. Phase 4 exposes U→T and U→Integer. Consumers lose substitution provenance through import too. Populate resolved formal pairs and assert both views, including ordered `Flip[T,Text]`.

### [P2-2] Unused record actual lacks checked fields

P `record Box[type V]{v:V} alias Const[type U]=Text`, X `Const[Box[T]]`. `library.rs:1287–1305` retains observed types after unaliasing traversal. `application.rs:941–947` raises `E_GRAPH_UNSUPPORTED: missing retained field type`. Adding `y:Box[T]` restores publication. Retain record dependencies independently. Assert Phase 4’s Box[T]/Box[Integer] arguments without sibling assistance.

### [P2-3] Nonparameterized alias loses declared identity

P `alias A=Text`, X `A` or `A|Integer`. `publication/field_types.rs:89–106` returns the transparent target for nonapplication references. Phase 4 retains A. Publish its declaration handle and assert direct, grouped and union occurrences through import.

## 2. Invariant analysis

| Prior P2 IDs | Replacement reviewer replay |
|---|---|
| R1–3 all | Modifiers, documentation, headers, guards, use, relationships, generic rows passed |
| R4–8 all | Policies, compound types, unions, traits, callbacks and Box passed |
| R9 A–C, R10 1–3 | Nested choices, external syntax, promotion, absence, empty assignments passed |
| R11 1 | Symbolic aliases and defaults passed |
| R12 1–4 | Same import, unused list, grouping and both union orders passed |
| C5 and addenda | Sharing, provider separation, transparent actuals and cycle rejection passed |

Help retained defaults and undo. Thirteen application graphs recorded complete.

## 3. Risks and next action

D awaits owner regression reconciliation. E remains blocked. Return all three findings for disposition.
