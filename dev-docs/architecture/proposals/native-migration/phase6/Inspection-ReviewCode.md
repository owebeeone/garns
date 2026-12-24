# Inspection — CODE-AXIS REVIEW

**Review object:** Phase 6 `inspection.gyld.py` candidate, GWZ `3ec1582e67bfed82158eff538f3101cbea4ebae4`, garns `66b2ab5bafedc3ab1a8974dc826c233b43bb09e5`  
**Baseline:** GWZ `c9f6ece4416494abc6454578044c165c0188f56c`, garns `0df24f2baf0538bbf541ce03315c213ece357626`, git diff/show  
**Date:** 2026-12-24 AEDT  
**Axis:** Code. Independent, adversarial, read-only. Filed verbatim by lane owner.

**Verdict: NO-GO** — two P2 findings.

## 0. Evidence base

Verified tuples and pin twice. Examined Phase 6 records, Rust probe, inventory changes, migration tests and logs. Ran isolated synthetic probes through the release binary using pipes. Unit 1,504, migrated 312, public seven passed.

## Problem, requirement provenance, and scope

Owner authorized test-only inspection and migration. PrivateAudit requires all authored worlds and selected instance evidence. Corrections belong in the probe and tests. Compiler and dependencies remain reference-only.

## 1. Findings

### [P2-1] Nested worlds disappear

`inspect_selection.rs:280–332` indexes file-scope creations only. With fixture prefix from `test_selection_inspection.py`, add `world App {public shared inherit left as L} build mainBuild {create App as app world app}`. Complete check returns empty worlds. A separate top-level world selecting a record referencing `right.Rows` then escapes `check_public_inventory.py:616` entirely. Enumerate nested authored worlds. Verify stray references fail and canonical references pass for build/deployment-local creation.

### [P2-2] Qualified bases collapse into ambiguous lookup

`inspect_selection.rs:74–112,157–159` flattens inherited names. Use `test_named_inheritance.py` BASE with `Both inherits Base[Text] as contacts, Base[Integer] as accounts`, created under a world. Probe aborts `Both.Rows: InheritedAmbiguity`. Traverse qualified bound origins. Assert both qualified Rows selections succeed with distinct identities.

## 2. Invariant analysis

Direct private aliases and unnamed shares retained identity.

## 3. Risks and next action

Repair both fixtures. Retirement separately remains blocked by 31 discovery failures.
