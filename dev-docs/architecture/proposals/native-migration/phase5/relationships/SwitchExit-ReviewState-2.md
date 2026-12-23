# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitrepair.gyld.py`  
**Baseline:** GWZ f75e1f3..e7aa2756d7e5ccdd134d8a401b4f57f979f3949f, GARNS c1e0141..08626c6f1432369cc47b3a97daf9bd48969e89b2. Both HEADs verified unchanged before and after. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy consumers. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — three local P2 findings block.

---

## 0. Evidence base

Read workspace rules, architecture index, review-loop, plan Switch/Review, result Authority, checkpoint, report/read/performance rulings, route G, committed README, SwitchExit records, prior State review and remediation map. Inspected d81e445 delta, `test_switch_fields.py` 1–88, `selected_record_publication.rs` 1–262, `test_switch_goldens.py` 45–102, `rerun/exit.py`, `routes` (448 passed), `exit/realtraps` and recorded 102 work pairs/1224 order checks. Compared installed `-IB` and Phase 4 legacy `-B` in memory.

## Problem, requirement provenance, and scope

Owner authorized native graph publication, binding, import, tests and evidence. Switch ownership/fidelity and route G preserve checked traversal. Parser customization and performance rulings grant no graph exclusions. Draft limitations below break existing public calls. Localized native corrections suffice. Dependencies, Python product, parser, SQL and Phase 6 remain outside repair.

## 1. Findings

Paths relative to `native/resolver/src/resolved_graph`. For each body below use `/virtual/a.garns`, `parse_document`, then `from_documents` with

```text
world App { BODY } create App as app build mainBuild {world app}
```

Native analysis returned complete without diagnostics. Publication raised `E_GRAPH_UNSUPPORTED`. Phase 4 exposed Rows fields. Require live/imported field parity and exact JSON round trips for each.

### [P2-1] Typed identity restricted to static paths

`build/application.rs:590–594`, `import.rs:1954–1967`. Preserve and validate applied identity syntax without fabricating paths. Test both `list` and `optional`, rejecting malformed arguments.

```text
record R {id:Text} resource Rows of R {identity list[Text]}
```

### [P2-2] Contextual numeric publication special-cases zero

`build/library/analysis/runtime/composed.rs:265–271`. Retain checked binary64 literal observations for admitted nonzero arms. Test 0, 1 and 2, preserving rejection of inexact conversions.

```text
record R {x:Float64 derived d:Float64=x>0?x:1} resource Rows of R {identity(x) supplied}
```

### [P2-3] Relation rows discard bound provider and application

`build/publication.rs:263–275`, `import.rs:1356–1359`. Resolve source rows through checked record environments and validate provider edges on import. Assert `input` and unrelated Rows remain accessible. Also replace generic declaration with external `module Data {public record R {id:Text}} create Data as d` before world and use `d.R`.

```text
record R[type T] {id:T} source input of R[Text] {key(id)}
record S {id:Text} resource Rows of S {identity(id) supplied}
```

## 2. Invariant analysis

Replacement reviewer replayed original cases through snapshots and `resolve_garns` with in-memory loader substitution.

| Prior State | Result |
|---|---|
| P2-1 | Closed. Both defaults and optional round-trip. |
| P2-2 | Closed. Both orders separate Text/Integer and share repeated applications. |
| P2-3 | Closed. Direct and nested d.R retain provider, distinct from e.R. |
| P2-4 | Original Text case passes without paths. Broader gap P2-1 above. |

Self-inverse cascade survived. Import rejected all seven prior malformed variants, swapped field lists and inconsistent application arguments/bindings.

## 3. Risks and next action

Return the three cases for combined correction and independent replay. Owner should verify outstanding application and regression gates before disposition.
