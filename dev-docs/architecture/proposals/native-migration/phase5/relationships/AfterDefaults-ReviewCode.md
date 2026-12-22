# AfterDefaults — CODE-AXIS REVIEW

**Review object:** DRAFT afterdefaults.gyld.py and companions, GARNS 0518a1e66340488c931bc72ebcd5793845610a22, GWZ e606f34c2a86d3eaecc73d9c7afb2027ad81ad71  
**Baseline:** 70a2312 / b53250c, committed diffs and `git show HEAD:`  
**Date:** 2026-12-23 AEDT  
**Axis:** Code. Independent, adversarial, read-only. Parallel axis unseen. Filed verbatim by lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both SHAs at entry and exit. Read workspace rules, architecture index, six Gyld subjects, changed tests, resolver diffs, committed README and T2 translation. Focused `t` passed. `final` retained CAPE identity errors. Ran installed synthetic check/analyze probes.

## Problem, requirement provenance, and scope

Owner authorized native validation fixes, deterministic same-row uniqueness and explicit T2 existence. The baseline rejected declared sources. Admitting them requires preserving distinct output labels under queries9.gyld.py line 7. No dependency or parser change needed. Keyless remains design-only.

## 1. Findings

### [P2-1] Duplicate outputs pass newly admitted source queries

`build/library/analysis/runtime/query.rs:153–169` gates label validation on multiple rows. Both modes accepted `record R {id:Integer name:Text} source Rs of R {key(id)} query Q() {from Rs as r show label=r.id,label=r.name}`. One label ambiguously denotes incompatible values. Enforce distinct labels for newly admitted single-source queries. Test both modes with duplicate and distinct labels. Single-resource behavior predates this change.

## 2. Invariant analysis

Unknown existential fields and wrong nominal predicate arguments failed both modes. Join proof requires unconditional keys. Calculated identity remains excluded.

## 3. Risks and next action

Graph publication exclusions remain documented. Correct P2-1 and rerun focused checks.
