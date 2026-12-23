# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitaliasitems.gyld.py`  
**Baseline:** GWZ f75e1f3..e2421f01c871b5e65cdb0ae9d514684172ac9df2, GARNS c1e0141..81ef4d9792942d130b1421cafdd79ce4da54c630. Both HEADs verified unchanged at start and end. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy reads. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — two additional local P2 findings block.

---

## 0. Evidence base

Carried forward workspace rules, architecture index, review-loop, Switch/Review, result Authority, checkpoint, report/read/performance rulings, routes G/B/J and committed README. Read SwitchExit records, eleventh reports and acceptance maps 9–10. Inspected a7ce7a5 delta, `aliases.rs` 1–151, `publication.rs` 182–260, `import.rs` 1498–1564, policy dispatch and changed tests. Compared installed `-IB` and Phase 4 `-B` probes.

## Problem, requirement provenance, and scope

Owner authorized contextual item admission and applied alias preservation. Switch fidelity explicitly covers identity, sharing and round trips. Both findings arise on newly supported alias observations. The importer restriction and unconditional publication allocation predate this repair. Local native graph corrections suffice. Tests, evidence and lock authorized. Parser, applications, Python product, SQL, dependencies and Phase 6 remain outside scope.

## 1. Findings

Use `/virtual/a.garns`, `parse_document`, then `from_documents`:

```text
world App {ALIAS record R[type T]{id:T FIELDS}
resource Rows of R[Integer] {identity(id) supplied unique(id)}
query q(){select {Rows}}} create App as app build mainBuild {world app}
```

Both cases pass strict library check and analysis with zero obligations.

### [P2-1] Import excludes alias targets that are type parameters

`native/resolver/src/resolved_graph/import.rs:1526,1557–1562`. ALIAS `alias I[type U]=U`, FIELDS `x:I[T]`. Live alias targets T and Integer correctly. `from_graph_json(g.to_json())` raises `E_GRAPH_FORMAT`. Admit structurally valid parameter targets consistently with direct parameter fields. Require identical open/concrete argument and target identities after import, rejecting invalid target categories.

### [P2-2] Repeated alias applications receive distinct live identities

`build/publication.rs:225–258` appends an alias per field. ALIAS `alias L[type U]=list[U]`, FIELDS `x:L[T] y:L[T]`. Compare `x.declared_type.identity == y.declared_type.identity` on open R and Rows.row_type. Both live comparisons return false, both imported comparisons true. Phase 4 returns true. Targets already share identity. Intern applications by declaration, owning context and supplied arguments. Test sharing through both routes and import, retaining separation across distinct applications.

## 2. Invariant analysis

| Prior State P2 IDs | Installed replay |
|---|---|
| R1 1–4 | Modifiers, generic, provider and typed identity pass |
| R2 1–3 | Applications, numeric arms and source owners pass |
| R3 1–6 | Union/value/default arguments, exact fallback, suffixes, relationship, use and trait pass |
| R4 1–6 | Defaults, grouped/signed arguments, conformance, symbolic A and origin, trait use, separator corruption pass |
| R5 1–5 | Arithmetic, calls, traits, conditional/set pass. Invalid NAME rejected |
| R6 1–3 | Boolean/list, prefix optional and object pass including corruptions |
| R7 1–3 | Comparisons, supports equality and precedence controls pass |
| R8 1 | Applied operands pass. Damaged brackets rejected |
| R9 1–2 | A–C matrix and keyword corruptions pass |
| R10 1–2 | Empty defaults and external supports pass |
| R11 1 | Null and nested set/list controls pass for defaults and assignments |
| Code R11 1 | Original alias cases and reordered dictionary arguments pass |

## 3. Risks and next action

D recorded 488 blocked-route passes and thirteen application confirmations. Broader gates remain for owner verification. E remains unsatisfied. Return both findings for disposition.
