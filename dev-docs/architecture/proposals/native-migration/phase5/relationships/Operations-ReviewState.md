# Operations — STATE-AXIS REVIEW

**Review object:** GARNS c5a2bbd9c5481825a06c949ab2913acd3623f686, GWZ cea5b4d3a2ccc0ce6887e670e05c0a7beb5ee4ba, DRAFT `phase5/relationships/operations.gyld.py`  
**Baseline:** GARNS 266e84c, GWZ 5b6b588, committed `git diff` and `git show HEAD:`  
**Date:** 2026-12-23 AEDT  
**Axis:** State, identity, failure and publication. Independent, adversarial, read-only. The other axis runs in parallel. Nothing here relies on it. Filed verbatim by the lane owner.

**Verdict: NO-GO** — one local P2. I pre-commit to GO on a revision resolving P2-1 as specified.

## 0. Evidence base

Verified both HEADs before and after. Read workspace rules, architecture index, draft, `tests/test_operation_effects.py` 1–162, native diff, `import.rs` 2308–2405 and parameter navigation. Comparing `three/final` against `operations37/latest/final` removed exactly 14 CAPE, two Open edX and 21 T2 diagnostics without additions. Ran installed isolated synthetic probes.

## Problem, requirement provenance, and scope

The owner authorized correcting these operation diagnostics while preserving strict checks and supported graph identity. Shared runtime checking addresses misclassified locals within authorized Rust, publication, test and record boundaries. No external, parser, application, SQL, Python product or infrastructure changes required.

## 1. Findings

### [P2-1] One operation parameter acquires contradictory receivers

`native/resolver/src/resolved_graph/import.rs` 825–842 and 2366–2392 validate projections independently. Add `resource Peers of R {identity(id) supplied}` to the test helper and publish `set r.title=r.title`. Redirect only one projection’s `resource.ref` and `receiver.ref` together to Peers. `from_graph_json` accepted and serialized both receivers for the same `r`, violating selected identity consistency. Require one receiver per operation parameter declaration during import. Test this corruption yields `E_GRAPH_FORMAT`, intact roundtrip succeeds and distinct parameters may differ.

## 2. Invariant analysis

Repeated library and selected checks rejected self-calls, source identities and invalid parameter calls. Valid projected constructors remained stable. No filesystem transitions introduced.

## 3. Risks and next action

Parameter types are absent from this wire view. Limit remediation to observable contradictions and rerun focused review.
