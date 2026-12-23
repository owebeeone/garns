# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitrepair3.gyld.py`  
**Baseline:** GWZ f75e1f3..44a734f343ebf7239b37cdca7c16a542c3115ff2, GARNS c1e0141..777e4272f992749cf957d44b79b6ed30f243fc86. Both HEADs verified unchanged before and after. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy consumers. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — six local P2 findings block.

---

## 0. Evidence base

Reviewed workspace rules, architecture index, review-loop, Switch/Review, result Authority, checkpoint, report/read/performance rulings, SwitchExit records and remediation maps. Inspected 6b97b58 delta, `trait_use_and_open_fields.rs` 1–153, `test_switch_fields.py` 138–190, `routes3/exit.py`, blocked routes (458 passed), earlier six installation traps and recorded 102 work pairs/1224 order checks. Compared installed `-IB` with Phase 4 legacy `-B` in memory.

## Problem, requirement provenance, and scope

Owner authorized one additional native checker/publication/import repair, tests and evidence. Switch ownership and exit require structural rejection and preserved public graph access. Performance and report amendments grant no graph waiver. Further corrections require owner disposition. Dependencies, parser, Python product, SQL and Phase 6 remain outside scope.

## 1. Findings

Paths relative to `native/resolver/src/resolved_graph`. Use `parse_document` then `from_documents` on `/virtual/a.garns`:

```text
world App {record R {id:Text} resource Rows of R {identity(id) supplied}} create App as app build mainBuild {world app}
```

Phase 4 returned Rows.id for P2-1–5. Require live/imported id and exact round trips after correction.

### [P2-1] Resource defaults validated as predicates

`import.rs:1939,2056`. Append `use Text as x {default "ok"}` inside Rows. Analysis completes but publication rejects it. Validate default expressions separately. Include Integer 0 and incompatible-default controls.

### [P2-2] Identity arguments exclude grouped and negative operands

`import.rs:1965–1980`. Replace identity with `identity list[(Text)]`, or prefix R with `alias Id[value n:Integer]=Text` and use `identity Id[-1]`. Both complete analysis then fail publication. Preserve these structured operands and reject malformed grouping.

### [P2-3] Conformed record extent rejected

`build/application.rs:812–843`. Substitute `trait T {id:Text} record R conforms T {id:Text}`. Check and analysis complete. Publication rejects the extent. Traverse the checked conformed body.

### [P2-4] Generic trait observations missing

`build/library/analysis.rs:498–508`, `build/application.rs:925–931`. Prefix R with `trait T[type A] {id:A}`. Analysis completes but publication lacks retained field type. Retain symbolic trait fields and verify A identity.

### [P2-5] Trait use fields excluded

`build/library.rs:703–710`. Prefix R with `trait T {use Text as id}`. Check and analysis reject the declaration body. Check collected use members and test missing types.

### [P2-6] Separator kind ignored

`import.rs:2048`. Append `use Text as x {optional; immutable}` inside Rows. Change serialized SEMICOLON kind to COLON, retaining `;`. Import exposes id. Require matching token kind and text before linking and assert `E_GRAPH_FORMAT`.

## 2. Invariant analysis

| Prior State | Replay |
|---|---|
| R1 P2-1–4 | Original modifiers, generic, providers and Text identity pass. |
| R2 P2-1–3 | Applied identities, Float64 arms and both source owners pass. |
| R3 P2-1 | Union, literal 1 and defaulted arguments pass. |
| R3 P2-2 | 1 passes, 10 rejected. |
| R3 P2-3 | All original suffixes pass. |
| R3 P2-4 | Resource relationship passes. |
| R3 P2-5 | Plain resource use passes, Missing rejected. |
| R3 P2-6 | Plain trait passes, Missing rejected. |

Malformed brackets, swapped bindings and unresolved obligations rejected. Self-inverse cascade survived.

## 3. Risks and next action

Return remaining blockers for owner disposition. Broader gates remain independently verifiable.
