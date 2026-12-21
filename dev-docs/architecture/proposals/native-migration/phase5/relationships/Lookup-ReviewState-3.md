# Lookup — STATE-AXIS REVIEW 3

**Review object:** GARNS 9bbce3d64776d15a3cd5766da51953dc30271072, `phase5/relationships/lookup.gyld.py` draft  
**Baseline:** GARNS eeded967335f91e5c75cd8f698896b5fc6f69930, GWZ 5ad3566c050a47fb6347292ffc97c945b8df5de6. Both heads verified twice.  
**Date:** 2026-12-21  
**Axis:** Selection and restoration. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one new local P2.

## Prior-finding closure table

| ID | Disposition claimed | Verified on corrected tree | Status |
|---|---|---|---|
| State P2-1 | Explicit projection | Stripped Rows.id and Rows.kids rejected | Closed |
| Code P2-1 | Continue without row | Both spellings passed cardinality and dependency checks | Closed |
| State P2-2 | Preserve aliases | Rows/F round-tripped, stripped xyz rejected | Closed |
| Code P2-2 | Remove inference | Source-name and sibling-alias corruptions rejected | Closed |

## Changed-range analysis

Since 7b0d2e6 projection transport, bindings, validation, tests and evidence replaced suffix inference. Navigation remained unchanged.

## 0. Evidence base

Read both remediation plans, four reports, investigation, prior verdict, `git diff`, navigation.rs 1–391 and import.rs 659–829,1637–1724. Six assigned modules passed 90 tests. Four-file replay identified both sites.

## Problem, requirement provenance, and scope

Owner and FRONTEND_STRUCTURE.md 76–85 require counting exact visible providers. Existing Rust scheduling suffices. No dependency or ordering change needed.

## 1. Findings

### [P2-3] Unnamed shared inheritance hides providers

`navigation.rs:49–138` walks names and base specifications. `library.rs:392–398` confirms unnamed shared inheritance creates no declaration. Using `test_inverse_lookup` constants:

```python
f=D.replace("create D","export create D")+P+"create P as p module X {public shared inherit p} export create X as x"
main='import "f.garns" as F '+EXTERNAL.replace("d.Rows","F.d.Rows")
```

Both checks return E_MEMBER despite accessible F.x.Children. Append ` export create P as second` to f. Both silently select second instead of E_INVERSE_AMBIGUOUS.

## 2. Invariant analysis

The incorrect dependency survives restoration. Naming the shared base succeeds. Private stays hidden.

## 3. Risks and next action

Traverse accessible shared clauses in their owning environment. Regress both cases and controls. Ordering remains separately blocked.
