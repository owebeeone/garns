# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitproofs.gyld.py`  
**Baseline:** GWZ f75e1f3..0faadfabfadf31b44cdc6b2ae140b2f2abf0cc5c, GARNS c1e0141..d1f42a63c289df8ef991397234a5874cad2d928b. Both HEADs verified unchanged at start and end. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy reads. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2 finding blocks.

---

## 0. Evidence base

Read workspace instructions, architecture index, review-loop, Mandate/Switch/Review, result Authority, checkpoint, report/read/performance rulings, routes G/B/J, committed README, SwitchExit records, seven previous State reports and seventh repair map. Inspected b3c96f4 delta, `test_switch_fields.py`, `test_switch_goldens.py` 43–90, `grammar.lark` 195–235, `build/application.rs` 575–605 and `import.rs` 1859–2262. Reviewed corrected blocked-route run `routes7/recheck` (477 passed), both 13-application scans, installation traps, recorded 102 growth pairs and 1224 order checks. Ran installed `-IB` and Phase 4 legacy `-B` in-memory probes.

## Problem, requirement provenance, and scope

Owner authorized five native resolver and graph repairs, tests, evidence and lock. Switch fidelity and route G require preserving checked resource constraints. Public graph acquisition still fails. Existing structural argument validation offers a localized remedy. Parser, dependencies, Python product, SQL and Phase 6 remain outside repair scope. No new prerequisite.

## 1. Findings

### [P2-1] Supports operands exclude applied paths

`native/resolver/src/resolved_graph/import.rs:1874–1880,1897–1935,1943–1945,2144`. The new supports branch reaches `operand`, admitting dotted paths and calls while excluding bracket applications. `build/application.rs:590–594` consequently blocks all graph access.

Use `/virtual/a.garns`, `parse_document`, then `from_documents`:

```text
world App {alias Id[value n:Boolean]=Text record R {id:Text} resource Rows of R {identity Id[supports(list[Integer])]}} create App as app build mainBuild {world app}
```

Also replace the identity with `identity(id) supplied use Boolean as x {default supports(list[Integer])}` or `identity(id) supplied use Text as x requires supports(list[Integer])`. Repeat with `supports(Id[1==1])`. Phase 4 exposes Rows.id throughout. Native check exits zero, analysis passes without diagnostics (coverage incomplete as in control), publication raises `E_GRAPH_UNSUPPORTED`. Validate applied operands recursively. Require live/imported id, constraints, exact round trips and `E_GRAPH_FORMAT` for damaged brackets.

## 2. Invariant analysis

Fresh installed replay, including in-memory snapshot equivalents of file fixtures.

| Previous P2 IDs | Closure |
|---|---|
| State R1 1–4 | Modifiers, generic, provider and typed identity pass |
| R2 1–3 | Applications, Float64 arms and source owners pass |
| R3 1–6 | Identity variants, fallback, suffixes, relationship, use and trait pass |
| R4 1–6 | Defaults, grouping/sign, conformance and traits pass. Bad separator rejected |
| R5 1–5 | Arithmetic, calls, traits, conditional/set pass. Invalid NAME rejected |
| R6 1–3 | Boolean/list, prefix optional and object pass. Corruptions rejected |
| R7 1 | Chained comparisons pass all slots. Corrupted tail rejected |
| R7 2 | Original supports equality passes all slots. Keyword/delimiter damage rejected. Applied operands remain open above |
| R7 3 | Malformed product rejected. Grouping preserved |
| Code R7 1–2 | Dynamic objects and symbolic sibling promotion pass including negative controls |

Provider identities and inverse/cascade round trips held.

## 3. Risks and next action

Return P2-1 for owner disposition under the review cap. Broader regression gate completion remains for owner verification.
