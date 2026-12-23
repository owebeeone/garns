# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitpolicies.gyld.py`  
**Baseline:** GWZ f75e1f3..e096cca39343571908822f6b7d7237689159f2b1, GARNS c1e0141..2bb26f040786d3c2c2f271a0f65d18690d501cef. Both HEADs verified unchanged at start and end. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy reads. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three local P2 findings block.

---

## 0. Evidence base

Read workspace rules, architecture index, review-loop, Mandate/Switch/Review, result Authority, checkpoint, report/read/performance rulings, routes G/B/J, committed README, SwitchExit records, six prior State reports and sixth repair map. Inspected 7285d63 delta, `tests/test_switch_fields.py`, runtime policy, `grammar.lark` 197–228, `build/application.rs` 571–600 and `import.rs` 1859–2230. Reviewed `routes6/recheck` (473 passed), recorded 22 goldens, installation traps, 102 growth pairs and 1224 order checks. Ran installed `-IB` and legacy `-B` in-memory probes.

## Problem, requirement provenance, and scope

Owner authorized native checker and graph repair, tests, evidence and workspace lock. Switch fidelity and route G require checked graph access. Switch ownership requires structural validation before linking. Public routes demonstrate failures. Local grammar-aware corrections suffice. Parser, dependencies, Python product, SQL and Phase 6 remain outside scope.

## 1. Findings

Use `/virtual/a.garns`, `parse_document`, then `from_documents`:

```text
world App {alias Id[value n:Boolean]=Text record R {id:Text} resource Rows of R {identity Id[V]}} create App as app build mainBuild {world app}
```

For P2-1/2 also replace identity with `identity(id) supplied use Boolean as x {default V}` or `identity(id) supplied use Text as x requires V`. All six expose Rows.id in Phase 4. Native check exits zero, analysis passes without diagnostics or obligations, publication fails `E_GRAPH_UNSUPPORTED` at `build/application.rs:590–594`. Require live/imported id, constraints and exact round trips.

### [P2-1] Comparison assumes exactly two operands

`import.rs:1943–1952`. V = `1<2<3`. Validate repeated operand/operator pairs per grammar 202. Reject corrupted second operators.

### [P2-2] Supports expression absent

`import.rs:1936–1954,2092`. V = `supports(1==1)`. Validate `supports_expr` recursively per grammar 228. Reject broken keyword and delimiters.

### [P2-3] Arithmetic import ignores operand position

`import.rs:2077–2090`. Change Boolean to Integer and V to `1+2*3`. In JSON swap `sum`/`product` kinds and `PLUS,+`/`STAR,*` pairs simultaneously. Import exposes a product containing an ungrouped sum through `constraints()`, impossible under grammar 204–208. Enforce operand categories. Require `E_GRAPH_FORMAT` and retain `1*(2+3)`.

## 2. Invariant analysis

Fresh installed replay of inherited State counterexamples.

| P2 IDs | Closure |
|---|---|
| R1 1–4 | Modifiers, generic, provider and typed identity pass |
| R2 1–3 | Applications, Float64 arms and source owners pass |
| R3 1–6 | Identity variants, fallback, suffixes, relationship, use and trait pass |
| R4 1–6 | Defaults, grouping/sign, conformance and traits pass |
| R5 1–5 | Arithmetic, calls, traits, conditional/set pass. Invalid NAME rejected |
| R6 1 | Equality, negation, conjunction and list pass. Corruptions rejected |
| R6 2 | Prefix optional passes. Wrong keyword kind rejected |
| R6 3 | Nonempty object passes. Wrong equals kind rejected |

Checkpoint inverse/cascade and symbolic sibling/provider controls round-tripped.

## 3. Risks and next action

Return blockers for owner disposition under the review cap. Current broader gates remain for owner verification.
