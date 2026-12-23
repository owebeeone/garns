# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitrepair4.gyld.py`  
**Baseline:** GWZ f75e1f3..ac583f9e9459ce7062886b311f07d1172867facd, GARNS c1e0141..50b4bee3aa15080e77818ed8598b17ed00034afa. Both HEADs verified unchanged before and after. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy consumers. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — five local P2 findings block.

---

## 0. Evidence base

Read workspace rules, architecture index, review-loop, Switch/Review, result Authority, checkpoint, report/read/performance rulings, routes, committed README, SwitchExit records, four State reports and fourth remediation map. Inspected 0ea6e1f delta, `test_switch_fields.py`, `trait_use_and_open_fields.rs` 154–269, `test_switch_goldens.py` 42–85, blocked routes (464 passed), installation traps and recorded 102 work pairs/1224 order checks. Compared installed `-IB` and Phase 4 legacy `-B` in memory.

## Problem, requirement provenance, and scope

Owner authorized native checking, publication, import, tests and evidence. Switch ownership requires structural rejection before access. Fidelity and route G preserve checked traversal. Performance and report amendments grant no graph exclusions. Existing public routes demonstrate these gaps. Local corrections suffice without dependency, parser, Python product, SQL or Phase 6 changes.

## 1. Findings

Paths relative to `native/resolver/src/resolved_graph`. Use `/virtual/a.garns`, `parse_document`, then `from_documents`:

```text
world App {record R {id:Text} resource Rows of R {identity(id) supplied}} create App as app build mainBuild {world app}
```

Phase 4 exposed Rows.id for P2-1–4. Require live/imported id, retained constraints and exact round trips after correction. P2-1/2 pass check and analysis then fail `build/application.rs:590–595` with `E_GRAPH_UNSUPPORTED`.

### [P2-1] Computed identity operands excluded

`import.rs:1979–2016`. Prefix R with `alias Id[value n:Integer]=Text`. Replace identity with `identity Id[1+1]`. Validate admitted arithmetic operands including grouped forms and reject malformed operators.

### [P2-2] Assignment call arguments use predicate grammar

`import.rs:1923–1928,1957–1964`. Prefix R with `signature Clock {function next(id:Text):Text} requires context clock:Clock`. Append inside Rows:

```text
use Text as x {assigned clock.next(("ok")) on insert}
```

Also fails with `"a" ++ "b"`. Validate value arguments recursively and reject broken grouping.

### [P2-3] Trait member whitelist incomplete

`build/library.rs:708–715,759–765`. Prefix R with `trait T {id:Text derived x:Text=id}` or `trait T {identity parent:Rows}`. Both reports return `E_NATIVE_REPORT_UNSUPPORTED`. Check these members, including unresolved controls.

### [P2-4] Field policies forced through constant resolution

`build/library.rs:774–830`. Append either inside Rows:

```text
use Integer as x {assigned true?1:2 on insert}
use set[Text] as x {default {"a","b"}}
```

Both reports return `E_CONSTANT_UNSUPPORTED`. Support admitted policy expressions through publication and test invalid operands.

### [P2-5] Invalid path token exposed after import

`import.rs:1865–1875,1897–1899`. Prefix R with `enum E {a}`. Append `use E as x {default E.a}` inside Rows. Change serialized NAME text `a` to `!`. `from_graph_json` exposes `!` through `constraints()`. Enforce identifier spelling throughout paths and assert `E_GRAPH_FORMAT`.

## 2. Invariant analysis

| Prior State | Installed replay |
|---|---|
| R1 P2-1–4 | Modifiers, generic orders, providers and Text identity pass. |
| R2 P2-1–3 | Applied identities, Float64 arms and source owners pass. |
| R3 P2-1–6 | Union/literal/default arguments, exact fallback, suffixes, relationships, use and trait pass. |
| R4 P2-1 | Text/Integer defaults pass. Wrong default rejected. |
| R4 P2-2 | Grouped and signed operands pass. |
| R4 P2-3 | Conformed id passes. |
| R4 P2-4 | Symbolic A and origin survive. |
| R4 P2-5 | Trait use passes. Missing rejected. |
| R4 P2-6 | COLON substitution rejected. |

Self-inverse cascade survived. Malformed brackets rejected.

## 3. Risks and next action

Return remaining blockers for owner disposition. Outstanding broader gates require independent verification.
