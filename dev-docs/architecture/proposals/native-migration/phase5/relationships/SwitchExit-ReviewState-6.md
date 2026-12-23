# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitcoverage.gyld.py`  
**Baseline:** GWZ f75e1f3..ed6a843b17a0813b8e8137b76493a9727bb16bf2, GARNS c1e0141..1bb8357bf38106a42b51d94d3352ed4527aea574. Verified both HEADs unchanged at start and end. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy reads. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three local P2 findings block.

---

## 0. Evidence base

Read workspace rules, architecture index, review-loop, Mandate/Switch/Review, result Authority, checkpoint, report/read/performance rulings, routes G/B/J, committed README, SwitchExit records, all five prior State reports and fifth remediation map. Inspected 9c2d665 delta, `build/publication.rs` 150–218, `runtime/policy.rs` 1–215, `import.rs` 1558–1596 and 1864–2213, switch fields, runtime and golden tests. Reviewed 470 passing blocked-route tests and recorded 102 work pairs/1224 order checks. Compared installed `-IB` and Phase 4 legacy `-B` in memory.

## Problem, requirement provenance, and scope

Owner authorized native checker and graph repairs, tests, evidence and GWZ lock. Switch fidelity and route G require preserving checked graph traversal. Performance/report amendments grant no graph exclusion. Existing public routes demonstrate failure. Local validation corrections suffice. Parser, dependencies, Python product, SQL and Phase 6 remain outside repair scope.

## 1. Findings

Use `/virtual/a.garns`, `parse_document`, then `from_documents`:

```text
world App {record R {id:Text} resource Rows of R {identity(id) supplied}} create App as app build mainBuild {world app}
```

Phase 4 exposes Rows.id throughout. Native check succeeds and analysis reports complete and passed with no diagnostics or obligations (coverage incomplete, exit 1 as in control). Publication fails `E_GRAPH_UNSUPPORTED` at `native/resolver/src/resolved_graph/build/application.rs:592–594`. For each fix require live/imported id, retained constraints, exact round trips and malformed-token rejection.

### [P2-1] Identity argument whitelist excludes checked values

`import.rs:1968–2005`. Prefix R with `alias Id[value n:Boolean]=Text`, replace identity with `identity Id[1==1]`. Also fails with `not false`, `true and true`, or `n:list[Text]` and `Id[["a"]]`. Validate admitted Boolean sequences and collection operands recursively. Mutate operators and brackets.

### [P2-2] Prefix optional syntax excluded

`import.rs:1968–1987,2115–2119`. Append `use optional Text as x` inside Rows. Validate grammar `prefix_optional` recursively alongside bracketed optional. Mutate keyword kind.

### [P2-3] Object initializer requires empty body

`import.rs:2095`. Append `use object[Text,Integer] as x {default {a=1}}` inside Rows. Empty object passes. Validate binding heads, separators and nested expressions. Mutate equals token.

## 2. Invariant analysis

Fresh installed replay of inherited findings, in ID order.

| State P2 IDs | Closure |
|---|---|
| R1 1–4 | Modifiers, generic orders, providers and Text identity pass |
| R2 1–3 | Applied identities, Float64 arms and source owners pass |
| R3 1–6 | Union/value/default arguments, exact fallback, suffixes, relationships, use and trait pass |
| R4 1–6 | Defaults, grouped/signed arguments, conformance, symbolic A/origin, trait use pass. COLON rejected |
| R5 1 | Arithmetic and grouping pass |
| R5 2 | Grouped and concatenated calls pass |
| R5 3 | Derived and relationship traits pass. Missing rejected |
| R5 4 | Conditional assignment and set default pass |
| R5 5 | Invalid NAME rejected |

Swapped symbolic/concrete arguments, broken operators and delimiters rejected. Nested generic combinations and self-inverse cascade survived.

## 3. Risks and next action

Return blockers for owner disposition. Broader running gates remain for owner verification.
