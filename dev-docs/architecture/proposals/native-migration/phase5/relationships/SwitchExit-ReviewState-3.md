# Phase 5 SwitchExit — STATE-AXIS REVIEW

**Review object:** DRAFT `dev-docs/architecture/proposals/native-migration/phase5/relationships/switchexitrepair2.gyld.py`  
**Baseline:** GWZ f75e1f3..af32d0c8816844adae1459c337684139cac8e8c6, GARNS c1e0141..662de58c86a3eb20412f0c3d14044106cdc0f2c8. Both HEADs verified unchanged before and after. Committed sources via `git show` and `git diff`.  
**Date:** 2026-12-23 AEDT  
**Axis:** Publication, import, identity and lazy consumers. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — six local P2 findings block.

---

## 0. Evidence base

Reviewed workspace instructions, architecture index, review-loop, Switch/Review, result Authority, checkpoint, report/read/performance rulings, SwitchExit records and both remediation maps. Inspected 08626c6 delta, `test_switch_fields.py` 89–137, `test_composed.py` 25–31, `selected_record_publication.rs` 264–279, `routes2/exit.py`, blocked routes (454 passed), earlier six installation traps and recorded 102 work pairs/1224 order checks. Compared installed `-IB` and Phase 4 legacy `-B` in memory.

## Problem, requirement provenance, and scope

Owner requests whole-switch fidelity. Switch ownership, route G and result Authority preserve existing checked traversal. Report V2 and performance rulings grant no graph waiver. Native publication/import and tests are authorized. P2-5/6 require separately scoped checker work. Dependencies, Python product, SQL and Phase 6 remain outside repair.

## 1. Findings

Paths relative to `native/resolver/src/resolved_graph`. Use `parse_document` then `from_documents` on `/virtual/a.garns`:

```text
world App {record R {id:Text} resource Rows of R {identity(id) supplied}} create App as app build mainBuild {world app}
```

Phase 4 returned Rows.id throughout. P2-1–4 completed native analysis then failed `E_GRAPH_UNSUPPORTED`. Require live/imported field parity and exact round trips for each correction.

### [P2-1] Identity arguments restricted to paths

`import.rs:1966–2011`, `build/application.rs:590–593`. Replace identity with `identity list[Text|Integer]`. Also reproduce with `alias Id[value n:Integer]=Text` and `identity Id[1]`, or `alias Id[type T=Text]=Text` and `identity Id[]`. Preserve admitted argument syntax and reject malformed delimiters.

### [P2-2] Exact-union arms special-case zero

`build/library/analysis/runtime/composed.rs:282–290`, `import.rs:3157`. Retain proven nonzero literals. Test 1 succeeds and 10 fails.

```text
enum E {a} type U=ExactNumber|E intent Price:U requires $==E.a or ($<10)
record R {id:Text x:optional[Price] derived d=present(x)?x:1}
```

### [P2-3] Use-field modifiers rejected

`build/application.rs:913–932`. Append `use Text as x {optional}` to R. Even `{}` or `requires true` fails. Publish checked fields and verify ordered id/x.

### [P2-4] Resource relationships rejected

`build/application.rs:565–569`. Append `identity parent:Rows` inside Rows. Preserve checked resource relationships and verify id remains accessible.

### [P2-5] Resource use members unchecked

`build/library/analysis.rs:591–596`. Append `use Text as x` inside Rows. `E_NATIVE_REPORT_UNSUPPORTED` blocks access. Check member semantics and test valid and unknown types.

### [P2-6] Nonempty trait inventory blocked

`build/library.rs:727–749`. Prefix R with `trait T {id:Text}`. Same unsupported diagnostic. Restore checked declaration handling and test unused valid traits beside Rows.

## 2. Invariant analysis

Replacement reviewer replayed original cases through snapshots and `resolve_garns` with in-memory loader substitution.

| Prior State | Result |
|---|---|
| Round 1 P2-1–4 | Original modifiers, generic, both provider cases and Text identity pass. |
| Round 2 P2-1 | Original list/optional cases pass. Broader gap above. |
| Round 2 P2-2 | Closed. Both Float64 orders pass. Inexact integer rejected. |
| Round 2 P2-3 | Closed. Both source owners and unrelated Rows survive. |

Malformed brackets, names, swapped bindings and false guards rejected. Self-inverse cascade survived.

## 3. Risks and next action

Return unresolved parity gaps to the owner for disposition under the remediation cap. Broader gates remain independently verifiable.
