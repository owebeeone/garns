# Triad — STATE-AXIS REVIEW

**Review object:** Phase 6 `triad.gyld.py`, candidate GWZ `770f4251c210ed05afa25cf7cfd4a091b4c8d773`, garns `cf821cf146c07de7be1908e0106f74164ef394ba`  
**Baseline:** GWZ `0c8ddc305e9c91f9b2376213ca29c1bd282272f6`, garns `cd9d40b79b8651c537e9198f1906b6deda158362`  
**Date:** 2026-12-24 AEDT  
**Axis:** Ownership and graph recovery. Independent, adversarial, read-only. Parallel review unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — three P2 findings.

## 0. Evidence base

Verified both tuples and pins twice. Read `git show/diff`, naming, collection and representation tests, `triad.gyld.py` and sources below. Ran candidate `clean/bin/python -IB` in-memory probes using `named_storage.rs` DATA and world harness.

## Problem, requirement provenance, and scope

Owner authorized historical parity for 38 comparisons. Native resolution, necessary graph handling, tests, Gyld and pin suffice. Grammar, Python, applications and dependencies remain reference-only. No infrastructure prerequisite.

## 1. Findings

### [P2-1] Target aliases escape storage propagation

`library/completion.rs:133–148` tracks components only. Historical `frontend/inheritance.py:45–48` counts targets too. Append to DATA

```garns
create Base[Text] as globalData
module Holder {public alias globalData.Rows as provided}
module Both inherits Holder {}
world W {public create Both as data}
create W as app build mainBuild {world app}
```

Strict and selected checks pass incorrectly. Mark target aliases stateful. Require `E_INHERITANCE_NAME` on both routes and success with `as storage`.

### [P2-2] Base label captures nested header argument

`engine/src/reference.rs:293–303` exempts only the outer reference. Add `module Types {public type Label=Text}` and inherit `Base[Types.Label] as Types`. Both routes report `E_INSTANCE_CYCLE`. Renaming the label succeeds. Exclude body labels throughout header arguments and test both spellings.

### [P2-3] Query order chooses diamond storage address

`engine/src/db/lineage.rs:65–69`, `build/application.rs:438–452` retain the first requested path. Inherit `Base[Text] as first` in L and `Base[Text] as second` in R. Both inherits `L as x, R as y`. Accept the deployment renamer proposal with `select {data.x.first.Rows}`. Switch only to `data.y.second.Rows`. Analysis remains complete with accepted `x.first`, but serialized Rows moves to `y.second`. Canonicalize by inheritance traversal and assert identical resource paths across queries and reimport.

## 2. Invariant analysis

Both graphs reimported identically. Private qualified access failed and distinct bindings remained ambiguous.

## 3. Risks and next action

Repair and rerun these controls before acceptance. Phase 6 remains open.
