# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** GARNS c1e0141..1b8c331, DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexit.gyld.py`  
**Baseline:** GWZ f75e1f3..8885fd2155e2d644852a3498ec9372a6f46a4e36, GARNS c1e0141..1b8c331886a9f1efcc69a89668baf5ff8f561d57. Committed sources via `git show`, both HEADs verified unchanged before and after.  
**Date:** 2026-12-23 AEDT  
**Axis:** Graph publication, import and consumer state. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — four P2 findings block.

---

## 0. Evidence base

Read workspace instructions, architecture index, migration plan Switch/Review, result Authority, switch checkpoint, report, read and performance rulings, Phase 1 routes, committed README, `test_switch_goldens.py` 1–100, `test_graph_publication.py` 1–135 and `native/resolver/src/resolved_graph/build/application.rs` 580–920. Inspected `exit.py`, `routes3` (442 passed), `realtraps` and old/new/edge outputs. Ran in-memory comparisons using the isolated release and Phase 4 legacy environment.

## Problem, requirement provenance, and scope

Owner authorized GARNS native migration, integration, tests, evidence and GWZ metadata. Switch fidelity and route G require preserving checked `from_documents` traversal. Owner superseded parser customization and accepted measured performance. Neither ruling waives graph parity. Existing public routes suffice for reproduction. Corrections belong in GARNS publication and tests. Dependencies, drivers and database execution remain reference-only. No Phase 6 authority.

## 1. Findings

All locations below refer to `application.rs`. Each independent case completed native analysis without diagnostics, then failed publication with `E_GRAPH_UNSUPPORTED`. Phase 4 returned the specified fields. For each correction assert those fields through live and imported `world("App").resources()[0].fields()`.

Use `parse_document` and `from_documents` on `/virtual/a.garns` with

```text
world App {record R {id:Text} resource Rows of R {identity(id) supplied unique(id)} query q(){select {Rows}}} create App as app build mainBuild {world app}
```

### [P2-1] Ordinary field modifiers rejected

Lines 808–830, local. Append `value:Integer default 0`, `name:Text default "ok"` or `x:Text optional` inside R. Each loses access to both id and the added field. Publish checked ordinary modifiers independently of relationship handling.

### [P2-2] Concrete generic records rejected

Lines 724–742, local. Substitute `record R[type T] {id:T}` and `of R[Text]`. Preserve the instantiated environment and publish id with Text type. Test distinct instantiations for identity separation.

### [P2-3] Cross-scope record ownership unsupported

Lines 598–617 and 884–896, local. Prefix `module Data {public record R {id:Text}} create Data as d `, remove local R and use `of d.R`. Alternatively retain local R and append `other:d.R`. Publish the provider-owned record and verify id or id/other respectively, including provider identity.

### [P2-4] Typed identity requires path syntax

Lines 638–644, local. Replace the resource body with `{identity Text}` and omit q. Publish checked typed identity without manufacturing field paths. Verify id remains accessible.

## 2. Invariant analysis

Self-relationship with inverse and cascade preserved target identity, inverse identity and exact serialization. Import rejected stale version, wrong target, zero line, dangling source, missing identity field, Boolean inverse order and mismatched field list.

## 3. Risks and next action

Owner should verify outstanding order replay and return the four publication cases for merged remediation and independent re-review. Passing growth and fixture checks cannot close these counterexamples.
