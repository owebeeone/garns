# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitcollections.gyld.py`  
**Baseline:** GWZ f75e1f3..4bc0a916f754125edb0b9fccfe2492cf3719ff0e, GARNS c1e0141..597bfa2a634d52164d96c87295ce3915c403d457. Verified unchanged at start and end. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy reads. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two local P2 findings block.

---

## 0. Evidence base

Carried forward workspace instructions, architecture index, review-loop, Mandate/Switch/Review, result Authority, checkpoint, report/read/performance rulings, routes G/B/J and committed README. Read SwitchExit records, eighth State report and remediation map. Inspected b6d6d5d delta, `test_switch_fields.py` 394–444, `test_external_types.py`, `defaults.rs` 709–841, `runtime/policy.rs` 154–378 and `import.rs` 1897–2174. Reviewed 479 passing blocked-route tests, thirteen application confirmations, earlier extension traps, 22 goldens, 102 growth pairs and 1224 order checks. Compared installed `-IB` and legacy `-B` in memory.

## Problem, requirement provenance, and scope

Owner authorized native checker and graph corrections, tests, evidence and workspace lock. Switch fidelity requires checked graph access and consistency across symbolic and concrete observations. Phase 4 comparisons establish actual losses. Local corrections suffice. Parser, Python product, application models, SQL, dependencies and Phase 6 remain outside scope.

## 1. Findings

Use `/virtual/a.garns`, `parse_document`, then `from_documents` on `world App {BODY} create App as app build mainBuild {world app}`. Paths relative to `native/resolver/src/resolved_graph`.

### [P2-1] Object traversal skips nested optional collection promotion

`build/library/analysis/defaults.rs:821–841` descends before the policy worklist can unwrap optional payloads as `runtime/policy.rs:207,352–359` does.

```text
record R[type T] {id:T x:object[Text,optional[list[T]]] default {a=[id]}}
resource Rows of R[Integer] {identity(id) supplied unique(id)}
query q(){select {Rows}}
```

Also replace `optional[list[T]]` with `optional[object[Text,T]]` and `[id]` with `{b=id}`. Phase 4 exposes x. Native selected analysis exits zero, check and graph acquisition fail `E_CONSTRAINT`. Removing optional restores publication. Apply matching payload traversal recursively. Require open/concrete imported fields and incompatible-element rejection.

### [P2-2] Resource use types omit external resource syntax

`import.rs:1982–2010,2165–2168`, `build/application.rs:590–594`.

```text
record R {id:Text} resource Rows of R {identity(id) supplied use external resource as x}
```

Also try `optional[external resource]` and `optional external resource`. Phase 4 exposes id. Check exits zero and analysis passes without diagnostics, like Text. Publication fails `E_GRAPH_UNSUPPORTED`. Validate `external_resource_type` and both keywords per grammar 226. Require exact round trips, retained constraints and malformed-token rejection.

## 2. Invariant analysis

| Prior P2 IDs | Installed replay |
|---|---|
| State R1 1–4 | Modifiers, generic, provider and typed identity pass |
| R2 1–3 | Applications, Float64 arms and source owners pass |
| R3 1–6 | Identity variants, fallback, suffixes, relationship, use and trait pass |
| R4 1–6 | Defaults, grouping/sign, conformance and traits pass. Bad separator rejected |
| R5 1–5 | Arithmetic, calls, traits and conditional/set pass. Invalid NAME rejected |
| R6 1–3 | Boolean/list, prefix optional and object pass. Corruptions rejected |
| R7 1–3 | Comparisons, supports equality and precedence pass including malformed controls |
| R8 1 | Both applied operands pass all three slots. Damaged brackets rejected |
| Code R8 1 | Original list/set/object defaults retain T and Integer through import |

## 3. Risks and next action

Return both findings for owner disposition under the review cap. Remaining broad gates require owner verification.
